//! `android.os.OutcomeReceiver<R, E extends Throwable>`, how newer asynchronous calls answer, and
//! `rust.android.os.OutcomeReceiver$Rust`, through which Rust implements it.

use core::marker::PhantomData;
use core::ops::Deref;
use std::sync::{Arc, Mutex};

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jobject};
use oxidroid_jni::sig::Erased;
use oxidroid_jni::{
    Answerer, Class, ClassCell, Env, Error, Global, Is, Local, Method, Object, Throwable,
};

/// `public interface android.os.OutcomeReceiver<R, E extends Throwable>`. Java erases `R` to
/// `Object` and `E` to `Throwable`; here they are types, and what Java hands Rust as one is
/// checked.
#[repr(transparent)]
pub struct OutcomeReceiver<R: Class, E: Is<Throwable>>(Object, PhantomData<fn() -> (R, E)>);

// SAFETY: generated from `android/os/OutcomeReceiver.class`: `#[repr(transparent)]` over `Object`
// (the marker is zero-sized); one cell for every `R` and `E`, as Java has one class.
unsafe impl<R: Class, E: Is<Throwable>> Class for OutcomeReceiver<R, E> {
    const NAME: &'static str = "android/os/OutcomeReceiver";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new("android/os/OutcomeReceiver");
        &CELL
    }
}

// SAFETY: itself (Java has no type arguments at run time).
unsafe impl<R: Class, E: Is<Throwable>> Is<OutcomeReceiver<R, E>> for OutcomeReceiver<R, E> {}

impl<R: Class, E: Is<Throwable>> Deref for OutcomeReceiver<R, E> {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl<R: Class, E: Is<Throwable>> OutcomeReceiver<R, E> {
    /// `void onResult(R result)`.
    pub fn on_result<'l>(&self, env: &mut Env<'l>, result: Option<&R>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onResult");
        env.call::<Self, _, _>(self, &M, (Erased::<Object>::new(result),))
    }

    /// `default void onError(@NonNull E error)`.
    pub fn on_error<'l>(&self, env: &mut Env<'l>, error: Option<&E>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onError");
        env.call::<Self, _, _>(self, &M, (Erased::<Throwable>::new(error),))
    }
}

/// `rust.android.os.OutcomeReceiver$Rust`, which the generator writes: a raw `OutcomeReceiver`
/// whose methods forward to Rust ([`OutcomeReceiverImpl`]), after checking that what Java passes is
/// of Rust's types.
#[repr(transparent)]
pub struct OutcomeReceiverRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for OutcomeReceiverRust {
    const NAME: &'static str = "rust/android/os/OutcomeReceiver$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(OutcomeReceiverRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<OutcomeReceiverRust> for OutcomeReceiverRust {}
// SAFETY: it implements `OutcomeReceiver`, which has no type arguments at run time: to JNI it is a
// `OutcomeReceiver<R, E>` for every `R` and `E`, and its natives check what they are given.
unsafe impl<R: Class, E: Is<Throwable>> Is<OutcomeReceiver<R, E>> for OutcomeReceiverRust {}

impl Deref for OutcomeReceiverRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

/// What the natives call: the methods with Java's erased types.
#[doc(hidden)]
pub trait OutcomeReceiverErased: Send + Sync + 'static {
    fn on_result<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OutcomeReceiverRust,
        result: Option<&Object>,
    ) -> Result<(), Error<'l>>;
    fn on_error<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OutcomeReceiverRust,
        error: Option<&Throwable>,
    ) -> Result<(), Error<'l>>;
}

impl Forwarder for OutcomeReceiverRust {
    type State = Arc<dyn OutcomeReceiverErased>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn OutcomeReceiverErased>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `OutcomeReceiver<R, E>`.
pub trait OutcomeReceiverImpl<R: Class, E: Is<Throwable>>: Send + Sync + 'static {
    /// `void onResult(R result)`.
    fn on_result<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OutcomeReceiverRust,
        result: Option<&R>,
    ) -> Result<(), Error<'l>>;

    /// `default void onError(@NonNull E error)`: `OutcomeReceiver`'s unless given.
    fn on_error<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OutcomeReceiverRust,
        error: Option<&E>,
    ) -> Result<(), Error<'l>> {
        this.super_on_error(env, error.map(oxidroid_jni::up::<Throwable, E>))
    }
}

/// An implementation for given `R` and `E`, as the natives call it: what Java erased, checked.
struct Typed<R, E, I>(I, PhantomData<fn() -> (R, E)>);

/// `obj` as a `T`, or an error in words saying what was wanted.
fn checked<'a, 'l, T: Class>(
    env: &mut Env<'l>,
    obj: Option<&'a Object>,
    method: &str,
) -> Result<Option<&'a T>, Error<'l>> {
    let Some(obj) = obj else { return Ok(None) };
    match env.cast::<T, Object>(obj)? {
        Some(t) => Ok(Some(t)),
        None => Err(Error::WrongType(format!(
            "android.os.OutcomeReceiver.{method} was given an object that is not a {}",
            T::NAME.replace('/', ".")
        ))),
    }
}

impl<R: Class, E: Is<Throwable>, I: OutcomeReceiverImpl<R, E>> OutcomeReceiverErased
    for Typed<R, E, I>
{
    fn on_result<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OutcomeReceiverRust,
        result: Option<&Object>,
    ) -> Result<(), Error<'l>> {
        let result = checked::<R>(env, result, "onResult")?;
        self.0.on_result(env, this, result)
    }
    fn on_error<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OutcomeReceiverRust,
        error: Option<&Throwable>,
    ) -> Result<(), Error<'l>> {
        let error = checked::<E>(env, error.map(|e| &**e), "onError")?;
        self.0.on_error(env, this, error)
    }
}

impl OutcomeReceiverRust {
    /// A new `OutcomeReceiver$Rust` whose methods are `state`'s, as an `OutcomeReceiver<R, E>`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l, R: Class, E: Is<Throwable>>(
        env: &mut Env<'l>,
        state: impl OutcomeReceiverImpl<R, E>,
    ) -> Result<Local<'l, OutcomeReceiver<R, E>>, Error<'l>> {
        let made = oxidroid_jni::handle::make::<OutcomeReceiverRust>(
            env,
            Arc::new(Typed(state, PhantomData)),
        )?;
        Ok(Local::up(made))
    }

    /// A new `OutcomeReceiver$Rust` whose one abstract method, `onResult`, is `f`, and whose
    /// `onError` is the interface's default.
    pub fn from_fn<'l, R: Class, E: Is<Throwable>, F>(
        env: &mut Env<'l>,
        f: F,
    ) -> Result<Local<'l, OutcomeReceiver<R, E>>, Error<'l>>
    where
        F: for<'i> Fn(&mut Env<'i>, Option<&R>) -> Result<(), Error<'i>> + Send + Sync + 'static,
    {
        Self::new(env, OnResult(f))
    }

    /// `OutcomeReceiver.super.onError(error)`: the interface's default.
    pub fn super_on_error<'l>(
        &self,
        env: &mut Env<'l>,
        error: Option<&Throwable>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onError");
        let this: &OutcomeReceiver<Object, Throwable> = oxidroid_jni::up(self);
        env.call_nonvirtual::<OutcomeReceiver<Object, Throwable>, _, _>(
            this,
            &M,
            (Erased::<Throwable>::new(error),),
        )
    }
}

/// What an answer by `OutcomeReceiver` is: the result, or the error, each as Java gave it (null is
/// `None`).
pub type Outcome<R, E> = Result<Option<Global<R>>, Option<Global<E>>>;

/// An `OutcomeReceiver` that gives its first answer to a future, then closes itself: what `_async`
/// methods pass.
pub(crate) struct Once<R: Class, E: Is<Throwable>>(Mutex<Option<Answerer<Outcome<R, E>>>>);

impl<R: Class, E: Is<Throwable>> Once<R, E> {
    pub(crate) fn new(answerer: Answerer<Outcome<R, E>>) -> Self {
        Self(Mutex::new(Some(answerer)))
    }

    fn give<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OutcomeReceiverRust,
        outcome: Outcome<R, E>,
    ) -> Result<(), Error<'l>> {
        let answerer = self.0.lock().unwrap_or_else(|p| p.into_inner()).take();
        if let Some(a) = answerer {
            a.give(outcome);
        }
        oxidroid_jni::handle::close(env, this)?;
        Ok(())
    }
}

impl<R: Class, E: Is<Throwable>> OutcomeReceiverImpl<R, E> for Once<R, E> {
    fn on_result<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OutcomeReceiverRust,
        result: Option<&R>,
    ) -> Result<(), Error<'l>> {
        let result = result.map(|r| Global::new(env, r)).transpose()?;
        self.give(env, this, Ok(result))
    }
    fn on_error<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OutcomeReceiverRust,
        error: Option<&E>,
    ) -> Result<(), Error<'l>> {
        let error = error.map(|e| Global::new(env, e)).transpose()?;
        self.give(env, this, Err(error))
    }
}

// The natives of `rust.android.os.OutcomeReceiver$Rust`: each finds the state and calls it; once it
// is closed, an abstract one is refused in words and every other runs the one it overrides.

/// `public native void onResult(Object)`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.android.os.OutcomeReceiver$Rust`; `result`
/// is an object or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_os_OutcomeReceiver_00024Rust_onResult(
    env: *mut JNIEnv,
    this: jobject,
    result: jobject,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.os.OutcomeReceiver$Rust`; `result` is an object or null.
    unsafe {
        let this = oxidroid_jni::native::this::<OutcomeReceiverRust>(&this);
        let result = oxidroid_jni::native::arg::<Object>(&result);
        oxidroid_jni::native::callback(env, "android.os.OutcomeReceiver.onResult", |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_result(env, this, result),
                None => Err(Error::Closed(
                    "rust.android.os.OutcomeReceiver$Rust.onResult",
                )),
            }
        })
    }
}

/// `public native void onError(Throwable)`.
///
/// # Safety
/// As above; `error` is a `Throwable` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_os_OutcomeReceiver_00024Rust_onError(
    env: *mut JNIEnv,
    this: jobject,
    error: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<OutcomeReceiverRust>(&this);
        let error = oxidroid_jni::native::arg::<Throwable>(&error);
        oxidroid_jni::native::callback(env, "android.os.OutcomeReceiver.onError", |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_error(env, this, error),
                None => this.super_on_error(env, error),
            }
        })
    }
}

/// A closure as the one abstract method of `OutcomeReceiver`: what [`OutcomeReceiverRust::from_fn`]
/// makes.
struct OnResult<F>(F);

impl<R: Class, E: Is<Throwable>, F> OutcomeReceiverImpl<R, E> for OnResult<F>
where
    F: for<'i> Fn(&mut Env<'i>, Option<&R>) -> Result<(), Error<'i>> + Send + Sync + 'static,
{
    fn on_result<'l>(
        &self,
        env: &mut Env<'l>,
        _this: &OutcomeReceiverRust,
        result: Option<&R>,
    ) -> Result<(), Error<'l>> {
        (self.0)(env, result)
    }
}
