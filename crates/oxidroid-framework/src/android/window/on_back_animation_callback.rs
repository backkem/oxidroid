//! `android.window.OnBackAnimationCallback`: how a window hears the system's way back while a
//! finger makes it, on the main thread: that it began, how far it is, and that it was given up or
//! gone, and `rust.android.window.OnBackAnimationCallback$Rust`, through which Rust implements it.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::window::{BackEvent, OnBackInvokedCallback};

/// `public interface android.window.OnBackAnimationCallback`.
#[repr(transparent)]
pub struct OnBackAnimationCallback(Object);

// SAFETY: generated from `android/window/OnBackAnimationCallback.class`: `#[repr(transparent)]`
// over `Object`, its superclass; its own cell.
unsafe impl Class for OnBackAnimationCallback {
    const NAME: &'static str = "android/window/OnBackAnimationCallback";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(OnBackAnimationCallback::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `OnBackInvokedCallback`.
unsafe impl Is<OnBackAnimationCallback> for OnBackAnimationCallback {}
// SAFETY: as above.
unsafe impl Is<OnBackInvokedCallback> for OnBackAnimationCallback {}

impl Deref for OnBackAnimationCallback {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl OnBackAnimationCallback {
    /// This `OnBackAnimationCallback` as the interface `android.window.OnBackInvokedCallback` it
    /// implements.
    pub fn as_on_back_invoked_callback(&self) -> &OnBackInvokedCallback {
        oxidroid_jni::up(self)
    }

    /// `default void onBackStarted(@NonNull android.window.BackEvent backEvent)`.
    pub fn on_back_started<'l>(
        &self,
        env: &mut Env<'l>,
        back_event: &BackEvent,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onBackStarted");
        env.call::<OnBackAnimationCallback, _, _>(self, &M, (back_event,))
    }

    /// `default void onBackProgressed(@NonNull android.window.BackEvent backEvent)`.
    pub fn on_back_progressed<'l>(
        &self,
        env: &mut Env<'l>,
        back_event: &BackEvent,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onBackProgressed");
        env.call::<OnBackAnimationCallback, _, _>(self, &M, (back_event,))
    }

    /// `default void onBackCancelled()`.
    pub fn on_back_cancelled<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onBackCancelled");
        env.call::<OnBackAnimationCallback, _, _>(self, &M, ())
    }
}

/// `rust.android.window.OnBackAnimationCallback$Rust`, which the generator writes: a raw
/// `OnBackAnimationCallback` whose methods forward to Rust ([`OnBackAnimationCallbackImpl`]).
#[repr(transparent)]
pub struct OnBackAnimationCallbackRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for OnBackAnimationCallbackRust {
    const NAME: &'static str = "rust/android/window/OnBackAnimationCallback$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(OnBackAnimationCallbackRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<OnBackAnimationCallbackRust> for OnBackAnimationCallbackRust {}
// SAFETY: it implements `OnBackAnimationCallback`.
unsafe impl Is<OnBackAnimationCallback> for OnBackAnimationCallbackRust {}

impl Deref for OnBackAnimationCallbackRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Forwarder for OnBackAnimationCallbackRust {
    type State = Arc<dyn OnBackAnimationCallbackImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn OnBackAnimationCallbackImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `OnBackAnimationCallback`.
pub trait OnBackAnimationCallbackImpl: Send + Sync + 'static {
    /// `default void onBackStarted(@NonNull android.window.BackEvent backEvent)`.
    fn on_back_started<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OnBackAnimationCallbackRust,
        back_event: Option<&BackEvent>,
    ) -> Result<(), Error<'l>>;

    /// `default void onBackProgressed(@NonNull android.window.BackEvent backEvent)`.
    fn on_back_progressed<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OnBackAnimationCallbackRust,
        back_event: Option<&BackEvent>,
    ) -> Result<(), Error<'l>>;

    /// `default void onBackCancelled()`.
    fn on_back_cancelled<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OnBackAnimationCallbackRust,
    ) -> Result<(), Error<'l>>;

    /// `void onBackInvoked()`.
    fn on_back_invoked<'l>(
        &self,
        env: &mut Env<'l>,
        this: &OnBackAnimationCallbackRust,
    ) -> Result<(), Error<'l>>;
}

impl OnBackAnimationCallbackRust {
    /// A new `OnBackAnimationCallback$Rust` whose methods are `state`'s, as a
    /// `OnBackAnimationCallback`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl OnBackAnimationCallbackImpl,
    ) -> Result<Local<'l, OnBackAnimationCallback>, Error<'l>> {
        let made = oxidroid_jni::handle::make::<OnBackAnimationCallbackRust>(env, Arc::new(state))?;
        Ok(Local::up(made))
    }
}

// The natives of `rust.android.window.OnBackAnimationCallback$Rust`: each finds the state and calls
// it; once it is closed, each is refused in words.

/// `public native void onBackStarted(BackEvent)`.
///
/// # Safety
/// Called by Java only, as that native method of
/// `rust.android.window.OnBackAnimationCallback$Rust`; `back_event` a `BackEvent` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_window_OnBackAnimationCallback_00024Rust_onBackStarted(
    env: *mut JNIEnv,
    this: jobject,
    back_event: jobject,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.window.OnBackAnimationCallback$Rust`; `back_event` a `BackEvent` or null.
    unsafe {
        let this = oxidroid_jni::native::this::<OnBackAnimationCallbackRust>(&this);
        let back_event = oxidroid_jni::native::arg::<BackEvent>(&back_event);
        oxidroid_jni::native::callback(
            env,
            "android.window.OnBackAnimationCallback.onBackStarted",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_back_started(env, this, back_event),
                None => Err(Error::Closed(
                    "rust.android.window.OnBackAnimationCallback$Rust.onBackStarted",
                )),
            },
        )
    }
}

/// `public native void onBackProgressed(BackEvent)`.
///
/// # Safety
/// As above; `back_event` a `BackEvent` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_window_OnBackAnimationCallback_00024Rust_onBackProgressed(
    env: *mut JNIEnv,
    this: jobject,
    back_event: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<OnBackAnimationCallbackRust>(&this);
        let back_event = oxidroid_jni::native::arg::<BackEvent>(&back_event);
        oxidroid_jni::native::callback(
            env,
            "android.window.OnBackAnimationCallback.onBackProgressed",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_back_progressed(env, this, back_event),
                None => Err(Error::Closed(
                    "rust.android.window.OnBackAnimationCallback$Rust.onBackProgressed",
                )),
            },
        )
    }
}

/// `public native void onBackCancelled()`.
///
/// # Safety
/// As above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_window_OnBackAnimationCallback_00024Rust_onBackCancelled(
    env: *mut JNIEnv,
    this: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<OnBackAnimationCallbackRust>(&this);
        oxidroid_jni::native::callback(
            env,
            "android.window.OnBackAnimationCallback.onBackCancelled",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_back_cancelled(env, this),
                None => Err(Error::Closed(
                    "rust.android.window.OnBackAnimationCallback$Rust.onBackCancelled",
                )),
            },
        )
    }
}

/// `public native void onBackInvoked()`.
///
/// # Safety
/// As above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_window_OnBackAnimationCallback_00024Rust_onBackInvoked(
    env: *mut JNIEnv,
    this: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<OnBackAnimationCallbackRust>(&this);
        oxidroid_jni::native::callback(
            env,
            "android.window.OnBackAnimationCallback.onBackInvoked",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_back_invoked(env, this),
                None => Err(Error::Closed(
                    "rust.android.window.OnBackAnimationCallback$Rust.onBackInvoked",
                )),
            },
        )
    }
}
