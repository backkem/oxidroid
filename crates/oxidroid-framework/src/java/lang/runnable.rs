//! `java.lang.Runnable`: something to run, given to whoever runs it on a thread of its own:
//! `Activity.runOnUiThread`, and `rust.java.lang.Runnable$Rust`, through which Rust implements it.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

/// `public interface java.lang.Runnable`.
#[repr(transparent)]
pub struct Runnable(Object);

// SAFETY: generated from `java/lang/Runnable.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Runnable {
    const NAME: &'static str = "java/lang/Runnable";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Runnable::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Runnable> for Runnable {}

impl Deref for Runnable {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Runnable {
    /// `void run()`.
    pub fn run<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("run");
        env.call::<Runnable, _, _>(self, &M, ())
    }
}

/// `rust.java.lang.Runnable$Rust`, which the generator writes: a raw `Runnable` whose methods
/// forward to Rust ([`RunnableImpl`]).
#[repr(transparent)]
pub struct RunnableRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for RunnableRust {
    const NAME: &'static str = "rust/java/lang/Runnable$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(RunnableRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<RunnableRust> for RunnableRust {}
// SAFETY: it implements `Runnable`.
unsafe impl Is<Runnable> for RunnableRust {}

impl Deref for RunnableRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Forwarder for RunnableRust {
    type State = Arc<dyn RunnableImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn RunnableImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `Runnable`.
pub trait RunnableImpl: Send + Sync + 'static {
    /// `void run()`.
    fn run<'l>(&self, env: &mut Env<'l>, this: &RunnableRust) -> Result<(), Error<'l>>;
}

impl RunnableRust {
    /// A new `Runnable$Rust` whose methods are `state`'s, as a `Runnable`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl RunnableImpl,
    ) -> Result<Local<'l, Runnable>, Error<'l>> {
        let made = oxidroid_jni::handle::make::<RunnableRust>(env, Arc::new(state))?;
        Ok(Local::up(made))
    }

    /// A new `Runnable$Rust` whose one method, `run`, is `f`.
    pub fn from_fn<'l, F>(env: &mut Env<'l>, f: F) -> Result<Local<'l, Runnable>, Error<'l>>
    where
        F: for<'i> Fn(&mut Env<'i>) -> Result<(), Error<'i>> + Send + Sync + 'static,
    {
        Self::new(env, Run(f))
    }
}

// The natives of `rust.java.lang.Runnable$Rust`: each finds the state and calls it; once it is
// closed, each is refused in words.

/// `public native void run()`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.java.lang.Runnable$Rust`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_java_lang_Runnable_00024Rust_run(
    env: *mut JNIEnv,
    this: jobject,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.java.lang.Runnable$Rust`.
    unsafe {
        let this = oxidroid_jni::native::this::<RunnableRust>(&this);
        oxidroid_jni::native::callback(env, "java.lang.Runnable.run", |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.run(env, this),
                None => Err(Error::Closed("rust.java.lang.Runnable$Rust.run")),
            }
        })
    }
}

/// A closure as the one method of `Runnable`: what [`RunnableRust::from_fn`] makes.
struct Run<F>(F);

impl<F> RunnableImpl for Run<F>
where
    F: for<'i> Fn(&mut Env<'i>) -> Result<(), Error<'i>> + Send + Sync + 'static,
{
    fn run<'l>(&self, env: &mut Env<'l>, _this: &RunnableRust) -> Result<(), Error<'l>> {
        (self.0)(env)
    }
}
