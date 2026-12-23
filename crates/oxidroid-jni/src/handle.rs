//! Rust state behind a Java object: what a class that only forwards to Rust (a *forwarder*: a
//! Rust closure or trait answering a Java interface, or Rust extending a class) holds.
//!
//! The Java object keeps a number, never a pointer: `long rust$handle`, a key into one table
//! here. A call from Java looks the number up and holds the state (an `Arc`) for as long as it
//! runs; closing takes the number out of the table. So a call after closing finds nothing and
//! is refused in words, closing twice does nothing, the state is dropped exactly once (by
//! whoever holds it last: the closer, or the last call still running), and a race between a call
//! and a close needs no more than the table's lock. When the Java object becomes unreachable,
//! its `Cleaner` (the runtime's Java class `oxidroid.Handle`) closes it too.
//!
//! A forwarder's Java class, as the generator writes it: a field `long rust$handle`; a
//! constructor `(J)V` that stores it *before* calling its superclass's constructor (allowed for
//! a field of the class's own), so a superclass constructor that calls an overridden method
//! already reaches the state, then registers the object with `oxidroid.Handle.watch(this, handle)`;
//! and, for a class Java may make by name, a constructor `()V` that is `this(rust$made())`.

use std::any::Any;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::class::{Class, Constructor, Field};
use crate::raw::{JNIEnv, jlong, jobject};
use crate::{Env, Error, Local};

/// The table: a number for each state that is open.
static TABLE: Mutex<BTreeMap<i64, Box<dyn Any + Send + Sync>>> = Mutex::new(BTreeMap::new());
/// The next number; numbers are never used twice, so a stale one finds nothing.
static NEXT: AtomicI64 = AtomicI64::new(1);

fn table() -> std::sync::MutexGuard<'static, BTreeMap<i64, Box<dyn Any + Send + Sync>>> {
    // A state's own code never runs under the lock, so a poisoned lock holds a sound table.
    TABLE.lock().unwrap_or_else(|p| p.into_inner())
}

fn insert<S: Send + Sync + 'static>(state: S) -> i64 {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    table().insert(id, Box::new(state));
    id
}

fn get<S: Clone + 'static>(id: i64) -> Option<S> {
    table()
        .get(&id)
        .and_then(|s| s.downcast_ref::<S>())
        .cloned()
}

/// Takes the state `id` out; it is dropped here, after the lock is let go, or later by the last
/// call that holds it. Whether it was open.
fn release(id: i64) -> bool {
    let state = table().remove(&id);
    state.is_some()
}

/// How many states are open: a measure of what has not been closed.
pub fn open_handles() -> usize {
    table().len()
}

/// A Java class that forwards to Rust, and the state it forwards to.
///
/// Nothing here is trusted: a class without the field or the constructor is refused in words
/// when it is first used.
pub trait Forwarder: Class {
    /// The state a call is given: cheap to clone, an `Arc` of a trait object.
    type State: Clone + Send + Sync + 'static;
    /// The class's identities and its factory: one per forwarder, in a `static`.
    fn forwarding() -> &'static Forwarding<Self::State>;
}

/// What the runtime keeps for one forwarder class: its constructor, its field, and the factory
/// that makes its state when Java makes an instance by name.
pub struct Forwarding<S> {
    init: Constructor,
    handle: Field,
    factory: OnceLock<Box<dyn Fn() -> S + Send + Sync>>,
    /// The factories of the forwarder's named subclasses, by name (`rust$madeAs`).
    named: Mutex<Vec<(&'static str, Named<S>)>>,
}

/// A factory of a named subclass, shared so that it runs outside the lock.
type Named<S> = std::sync::Arc<dyn Fn() -> S + Send + Sync>;

impl<S> Forwarding<S> {
    /// An empty one.
    pub const fn new() -> Self {
        Self {
            init: Constructor::new(),
            handle: Field::new("rust$handle"),
            factory: OnceLock::new(),
            named: Mutex::new(Vec::new()),
        }
    }
}

impl<S> Default for Forwarding<S> {
    fn default() -> Self {
        Self::new()
    }
}

/// A new instance of the forwarder `F`, forwarding to `state`.
pub fn make<'l, F: Forwarder>(
    env: &mut Env<'l>,
    state: F::State,
) -> Result<Local<'l, F>, Error<'l>> {
    let id = insert(state);
    let made = env.new_object::<F, (i64,)>(&F::forwarding().init, (id,));
    if made.is_err() {
        release(id);
    }
    made
}

/// The state `this` forwards to, or `None` once it is closed.
pub fn state<'l, F: Forwarder>(env: &mut Env<'l>, this: &F) -> Result<Option<F::State>, Error<'l>> {
    let id: i64 = env.get_field(this, &F::forwarding().handle)?;
    Ok(get::<F::State>(id))
}

/// Closes `this`: its state is dropped once no call holds it. Whether it was open.
pub fn close<'l, F: Forwarder>(env: &mut Env<'l>, this: &F) -> Result<bool, Error<'l>> {
    let id: i64 = env.get_field(this, &F::forwarding().handle)?;
    Ok(release(id))
}

/// Sets the factory that makes `F`'s state when Java makes an `F` by name, with no state given
/// (as Android makes an `Application` or an `Activity`). Only the first is kept: whether this
/// was it.
pub fn set_factory<F: Forwarder>(factory: impl Fn() -> F::State + Send + Sync + 'static) -> bool {
    F::forwarding().factory.set(Box::new(factory)).is_ok()
}

/// What `rust$made()` returns: the number of a new state from `F`'s factory, or an error in
/// words when none is set, which Java's constructor throws.
pub fn made<'l, F: Forwarder>() -> Result<i64, Error<'l>> {
    let factory = F::forwarding()
        .factory
        .get()
        .ok_or(Error::NoFactory(F::NAME))?;
    Ok(insert(factory()))
}

/// Sets the factory of `F`'s subclass named `name`: a class the DEX adds that extends `F` and has
/// nothing but a constructor `()V` that is `super(rust$madeAs(name))`, so that one forwarder serves
/// two components of a manifest (two services: one exported, one not), each with a state of its
/// own. Only the first for a name is kept: whether this was it.
pub fn set_factory_as<F: Forwarder>(
    name: &'static str,
    factory: impl Fn() -> F::State + Send + Sync + 'static,
) -> bool {
    let mut named = F::forwarding()
        .named
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    if named.iter().any(|(n, _)| *n == name) {
        return false;
    }
    named.push((name, std::sync::Arc::new(factory)));
    true
}

/// What `rust$madeAs(name)` returns: the number of a new state from the factory of `F`'s
/// subclass `name`, or an error in words when none is set, which Java's constructor throws.
pub fn made_as<'l, F: Forwarder>(name: &str) -> Result<i64, Error<'l>> {
    let factory = F::forwarding()
        .named
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, f)| f.clone())
        .ok_or(Error::NoFactory(F::NAME))?;
    Ok(insert(factory()))
}

/// `oxidroid.Handle.release(long)`: the `Cleaner`'s action when a forwarder became unreachable.
///
/// # Safety
/// Called by Java only, as that native method, with its environment.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_oxidroid_Handle_release(
    env: *mut JNIEnv,
    _class: jobject,
    id: jlong,
) {
    // SAFETY: Java calls this native method with its own environment, on this thread.
    unsafe {
        crate::native::call(env, |_| {
            release(id);
            Ok(())
        })
    }
}
