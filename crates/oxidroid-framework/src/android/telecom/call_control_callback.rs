//! `android.telecom.CallControlCallback`: how Telecom asks the app to change a call (the user
//! pressed a system surface, or another call needs the line): each request is answered through its
//! `Consumer<Boolean>`, yes or no, and `rust.android.telecom.CallControlCallback$Rust`, through
//! which Rust implements it.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::telecom::DisconnectCause;
use crate::java::lang::Boolean;
use crate::java::util::function::Consumer;

/// `public interface android.telecom.CallControlCallback`.
#[repr(transparent)]
pub struct CallControlCallback(Object);

// SAFETY: generated from `android/telecom/CallControlCallback.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for CallControlCallback {
    const NAME: &'static str = "android/telecom/CallControlCallback";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(CallControlCallback::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<CallControlCallback> for CallControlCallback {}

impl Deref for CallControlCallback {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl CallControlCallback {
    /// `void onSetActive(@NonNull java.util.function.Consumer<Boolean> wasCompleted)`.
    pub fn on_set_active<'l>(
        &self,
        env: &mut Env<'l>,
        was_completed: &Consumer<Boolean>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onSetActive");
        env.call::<CallControlCallback, _, _>(self, &M, (was_completed,))
    }

    /// `void onSetInactive(@NonNull java.util.function.Consumer<Boolean> wasCompleted)`.
    pub fn on_set_inactive<'l>(
        &self,
        env: &mut Env<'l>,
        was_completed: &Consumer<Boolean>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onSetInactive");
        env.call::<CallControlCallback, _, _>(self, &M, (was_completed,))
    }

    /// `void onAnswer(int videoState, @NonNull java.util.function.Consumer<Boolean> wasCompleted)`.
    pub fn on_answer<'l>(
        &self,
        env: &mut Env<'l>,
        video_state: i32,
        was_completed: &Consumer<Boolean>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onAnswer");
        env.call::<CallControlCallback, _, _>(self, &M, (video_state, was_completed))
    }

    /// `void onDisconnect(@NonNull android.telecom.DisconnectCause disconnectCause, @NonNull
    /// java.util.function.Consumer<Boolean> wasCompleted)`.
    pub fn on_disconnect<'l>(
        &self,
        env: &mut Env<'l>,
        disconnect_cause: &DisconnectCause,
        was_completed: &Consumer<Boolean>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onDisconnect");
        env.call::<CallControlCallback, _, _>(self, &M, (disconnect_cause, was_completed))
    }

    /// `void onCallStreamingStarted(@NonNull java.util.function.Consumer<Boolean> wasCompleted)`.
    pub fn on_call_streaming_started<'l>(
        &self,
        env: &mut Env<'l>,
        was_completed: &Consumer<Boolean>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onCallStreamingStarted");
        env.call::<CallControlCallback, _, _>(self, &M, (was_completed,))
    }
}

/// `rust.android.telecom.CallControlCallback$Rust`, which the generator writes: a raw
/// `CallControlCallback` whose methods forward to Rust ([`CallControlCallbackImpl`]).
#[repr(transparent)]
pub struct CallControlCallbackRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for CallControlCallbackRust {
    const NAME: &'static str = "rust/android/telecom/CallControlCallback$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(CallControlCallbackRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<CallControlCallbackRust> for CallControlCallbackRust {}
// SAFETY: it implements `CallControlCallback`.
unsafe impl Is<CallControlCallback> for CallControlCallbackRust {}

impl Deref for CallControlCallbackRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Forwarder for CallControlCallbackRust {
    type State = Arc<dyn CallControlCallbackImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn CallControlCallbackImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `CallControlCallback`.
pub trait CallControlCallbackImpl: Send + Sync + 'static {
    /// `void onSetActive(@NonNull java.util.function.Consumer<Boolean> wasCompleted)`.
    fn on_set_active<'l>(
        &self,
        env: &mut Env<'l>,
        this: &CallControlCallbackRust,
        was_completed: Option<&Consumer<Boolean>>,
    ) -> Result<(), Error<'l>>;

    /// `void onSetInactive(@NonNull java.util.function.Consumer<Boolean> wasCompleted)`.
    fn on_set_inactive<'l>(
        &self,
        env: &mut Env<'l>,
        this: &CallControlCallbackRust,
        was_completed: Option<&Consumer<Boolean>>,
    ) -> Result<(), Error<'l>>;

    /// `void onAnswer(int videoState, @NonNull java.util.function.Consumer<Boolean> wasCompleted)`.
    fn on_answer<'l>(
        &self,
        env: &mut Env<'l>,
        this: &CallControlCallbackRust,
        video_state: i32,
        was_completed: Option<&Consumer<Boolean>>,
    ) -> Result<(), Error<'l>>;

    /// `void onDisconnect(@NonNull android.telecom.DisconnectCause disconnectCause, @NonNull
    /// java.util.function.Consumer<Boolean> wasCompleted)`.
    fn on_disconnect<'l>(
        &self,
        env: &mut Env<'l>,
        this: &CallControlCallbackRust,
        disconnect_cause: Option<&DisconnectCause>,
        was_completed: Option<&Consumer<Boolean>>,
    ) -> Result<(), Error<'l>>;

    /// `void onCallStreamingStarted(@NonNull java.util.function.Consumer<Boolean> wasCompleted)`.
    fn on_call_streaming_started<'l>(
        &self,
        env: &mut Env<'l>,
        this: &CallControlCallbackRust,
        was_completed: Option<&Consumer<Boolean>>,
    ) -> Result<(), Error<'l>>;
}

impl CallControlCallbackRust {
    /// A new `CallControlCallback$Rust` whose methods are `state`'s, as a `CallControlCallback`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl CallControlCallbackImpl,
    ) -> Result<Local<'l, CallControlCallback>, Error<'l>> {
        let made = oxidroid_jni::handle::make::<CallControlCallbackRust>(env, Arc::new(state))?;
        Ok(Local::up(made))
    }
}

// The natives of `rust.android.telecom.CallControlCallback$Rust`: each finds the state and calls
// it; once it is closed, each is refused in words.

/// `public native void onSetActive(Consumer)`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.android.telecom.CallControlCallback$Rust`;
/// `was_completed` a `Consumer` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_telecom_CallControlCallback_00024Rust_onSetActive(
    env: *mut JNIEnv,
    this: jobject,
    was_completed: jobject,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.telecom.CallControlCallback$Rust`; `was_completed` a `Consumer` or null.
    unsafe {
        let this = oxidroid_jni::native::this::<CallControlCallbackRust>(&this);
        let was_completed = oxidroid_jni::native::arg::<Consumer<Boolean>>(&was_completed);
        oxidroid_jni::native::callback(
            env,
            "android.telecom.CallControlCallback.onSetActive",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_set_active(env, this, was_completed),
                None => Err(Error::Closed(
                    "rust.android.telecom.CallControlCallback$Rust.onSetActive",
                )),
            },
        )
    }
}

/// `public native void onSetInactive(Consumer)`.
///
/// # Safety
/// As above; `was_completed` a `Consumer` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_telecom_CallControlCallback_00024Rust_onSetInactive(
    env: *mut JNIEnv,
    this: jobject,
    was_completed: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<CallControlCallbackRust>(&this);
        let was_completed = oxidroid_jni::native::arg::<Consumer<Boolean>>(&was_completed);
        oxidroid_jni::native::callback(
            env,
            "android.telecom.CallControlCallback.onSetInactive",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_set_inactive(env, this, was_completed),
                None => Err(Error::Closed(
                    "rust.android.telecom.CallControlCallback$Rust.onSetInactive",
                )),
            },
        )
    }
}

/// `public native void onAnswer(int, Consumer)`.
///
/// # Safety
/// As above; `was_completed` a `Consumer` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_telecom_CallControlCallback_00024Rust_onAnswer(
    env: *mut JNIEnv,
    this: jobject,
    video_state: i32,
    was_completed: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<CallControlCallbackRust>(&this);
        let was_completed = oxidroid_jni::native::arg::<Consumer<Boolean>>(&was_completed);
        oxidroid_jni::native::callback(env, "android.telecom.CallControlCallback.onAnswer", |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_answer(env, this, video_state, was_completed),
                None => Err(Error::Closed(
                    "rust.android.telecom.CallControlCallback$Rust.onAnswer",
                )),
            }
        })
    }
}

/// `public native void onDisconnect(DisconnectCause, Consumer)`.
///
/// # Safety
/// As above; `disconnect_cause` a `DisconnectCause` or null and `was_completed` a `Consumer` or
/// null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_telecom_CallControlCallback_00024Rust_onDisconnect(
    env: *mut JNIEnv,
    this: jobject,
    disconnect_cause: jobject,
    was_completed: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<CallControlCallbackRust>(&this);
        let disconnect_cause = oxidroid_jni::native::arg::<DisconnectCause>(&disconnect_cause);
        let was_completed = oxidroid_jni::native::arg::<Consumer<Boolean>>(&was_completed);
        oxidroid_jni::native::callback(
            env,
            "android.telecom.CallControlCallback.onDisconnect",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_disconnect(env, this, disconnect_cause, was_completed),
                None => Err(Error::Closed(
                    "rust.android.telecom.CallControlCallback$Rust.onDisconnect",
                )),
            },
        )
    }
}

/// `public native void onCallStreamingStarted(Consumer)`.
///
/// # Safety
/// As above; `was_completed` a `Consumer` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_telecom_CallControlCallback_00024Rust_onCallStreamingStarted(
    env: *mut JNIEnv,
    this: jobject,
    was_completed: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<CallControlCallbackRust>(&this);
        let was_completed = oxidroid_jni::native::arg::<Consumer<Boolean>>(&was_completed);
        oxidroid_jni::native::callback(
            env,
            "android.telecom.CallControlCallback.onCallStreamingStarted",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_call_streaming_started(env, this, was_completed),
                None => Err(Error::Closed(
                    "rust.android.telecom.CallControlCallback$Rust.onCallStreamingStarted",
                )),
            },
        )
    }
}
