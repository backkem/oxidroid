//! `android.telecom.CallEventCallback`: how Telecom tells the app what changed of a call: its
//! audio's endpoint, those available, mute, streaming, events, and
//! `rust.android.telecom.CallEventCallback$Rust`, through which Rust implements it.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jboolean, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method, Object};

use crate::android::os::Bundle;
use crate::android::telecom::CallEndpoint;
use crate::java::util::List;

/// `public interface android.telecom.CallEventCallback`.
#[repr(transparent)]
pub struct CallEventCallback(Object);

// SAFETY: generated from `android/telecom/CallEventCallback.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for CallEventCallback {
    const NAME: &'static str = "android/telecom/CallEventCallback";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(CallEventCallback::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<CallEventCallback> for CallEventCallback {}

impl Deref for CallEventCallback {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl CallEventCallback {
    /// `void onCallEndpointChanged(@NonNull android.telecom.CallEndpoint newCallEndpoint)`.
    pub fn on_call_endpoint_changed<'l>(
        &self,
        env: &mut Env<'l>,
        new_call_endpoint: &CallEndpoint,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onCallEndpointChanged");
        env.call::<CallEventCallback, _, _>(self, &M, (new_call_endpoint,))
    }

    /// `void onAvailableCallEndpointsChanged(@NonNull java.util.List<android.telecom.CallEndpoint>
    /// availableEndpoints)`.
    pub fn on_available_call_endpoints_changed<'l>(
        &self,
        env: &mut Env<'l>,
        available_endpoints: &List<CallEndpoint>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onAvailableCallEndpointsChanged");
        env.call::<CallEventCallback, _, _>(self, &M, (available_endpoints,))
    }

    /// `void onMuteStateChanged(boolean isMuted)`.
    pub fn on_mute_state_changed<'l>(
        &self,
        env: &mut Env<'l>,
        is_muted: bool,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onMuteStateChanged");
        env.call::<CallEventCallback, _, _>(self, &M, (is_muted,))
    }

    /// `void onCallStreamingFailed(int reason)`.
    pub fn on_call_streaming_failed<'l>(
        &self,
        env: &mut Env<'l>,
        reason: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onCallStreamingFailed");
        env.call::<CallEventCallback, _, _>(self, &M, (reason,))
    }

    /// `void onEvent(@NonNull String event, @NonNull android.os.Bundle extras)`.
    pub fn on_event<'l>(
        &self,
        env: &mut Env<'l>,
        event: &JString,
        extras: &Bundle,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onEvent");
        env.call::<CallEventCallback, _, _>(self, &M, (event, extras))
    }
}

/// `rust.android.telecom.CallEventCallback$Rust`, which the generator writes: a raw
/// `CallEventCallback` whose methods forward to Rust ([`CallEventCallbackImpl`]).
#[repr(transparent)]
pub struct CallEventCallbackRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for CallEventCallbackRust {
    const NAME: &'static str = "rust/android/telecom/CallEventCallback$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(CallEventCallbackRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<CallEventCallbackRust> for CallEventCallbackRust {}
// SAFETY: it implements `CallEventCallback`.
unsafe impl Is<CallEventCallback> for CallEventCallbackRust {}

impl Deref for CallEventCallbackRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Forwarder for CallEventCallbackRust {
    type State = Arc<dyn CallEventCallbackImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn CallEventCallbackImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `CallEventCallback`.
pub trait CallEventCallbackImpl: Send + Sync + 'static {
    /// `void onCallEndpointChanged(@NonNull android.telecom.CallEndpoint newCallEndpoint)`.
    fn on_call_endpoint_changed<'l>(
        &self,
        env: &mut Env<'l>,
        this: &CallEventCallbackRust,
        new_call_endpoint: Option<&CallEndpoint>,
    ) -> Result<(), Error<'l>>;

    /// `void onAvailableCallEndpointsChanged(@NonNull java.util.List<android.telecom.CallEndpoint>
    /// availableEndpoints)`.
    fn on_available_call_endpoints_changed<'l>(
        &self,
        env: &mut Env<'l>,
        this: &CallEventCallbackRust,
        available_endpoints: Option<&List<CallEndpoint>>,
    ) -> Result<(), Error<'l>>;

    /// `void onMuteStateChanged(boolean isMuted)`.
    fn on_mute_state_changed<'l>(
        &self,
        env: &mut Env<'l>,
        this: &CallEventCallbackRust,
        is_muted: bool,
    ) -> Result<(), Error<'l>>;

    /// `void onCallStreamingFailed(int reason)`.
    fn on_call_streaming_failed<'l>(
        &self,
        env: &mut Env<'l>,
        this: &CallEventCallbackRust,
        reason: i32,
    ) -> Result<(), Error<'l>>;

    /// `void onEvent(@NonNull String event, @NonNull android.os.Bundle extras)`.
    fn on_event<'l>(
        &self,
        env: &mut Env<'l>,
        this: &CallEventCallbackRust,
        event: Option<&JString>,
        extras: Option<&Bundle>,
    ) -> Result<(), Error<'l>>;
}

impl CallEventCallbackRust {
    /// A new `CallEventCallback$Rust` whose methods are `state`'s, as a `CallEventCallback`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl CallEventCallbackImpl,
    ) -> Result<Local<'l, CallEventCallback>, Error<'l>> {
        let made = oxidroid_jni::handle::make::<CallEventCallbackRust>(env, Arc::new(state))?;
        Ok(Local::up(made))
    }
}

// The natives of `rust.android.telecom.CallEventCallback$Rust`: each finds the state and calls it;
// once it is closed, each is refused in words.

/// `public native void onCallEndpointChanged(CallEndpoint)`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.android.telecom.CallEventCallback$Rust`;
/// `new_call_endpoint` a `CallEndpoint` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_telecom_CallEventCallback_00024Rust_onCallEndpointChanged(
    env: *mut JNIEnv,
    this: jobject,
    new_call_endpoint: jobject,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.telecom.CallEventCallback$Rust`; `new_call_endpoint` a `CallEndpoint` or null.
    unsafe {
        let this = oxidroid_jni::native::this::<CallEventCallbackRust>(&this);
        let new_call_endpoint = oxidroid_jni::native::arg::<CallEndpoint>(&new_call_endpoint);
        oxidroid_jni::native::callback(
            env,
            "android.telecom.CallEventCallback.onCallEndpointChanged",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_call_endpoint_changed(env, this, new_call_endpoint),
                None => Err(Error::Closed(
                    "rust.android.telecom.CallEventCallback$Rust.onCallEndpointChanged",
                )),
            },
        )
    }
}

/// `public native void onAvailableCallEndpointsChanged(List)`.
///
/// # Safety
/// As above; `available_endpoints` a `List` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_telecom_CallEventCallback_00024Rust_onAvailableCallEndpointsChanged(
    env: *mut JNIEnv,
    this: jobject,
    available_endpoints: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<CallEventCallbackRust>(&this);
        let available_endpoints =
            oxidroid_jni::native::arg::<List<CallEndpoint>>(&available_endpoints);
        oxidroid_jni::native::callback(
            env,
            "android.telecom.CallEventCallback.onAvailableCallEndpointsChanged",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => {
                    its.on_available_call_endpoints_changed(env, this, available_endpoints)
                }
                None => Err(Error::Closed(
                    "rust.android.telecom.CallEventCallback$Rust.onAvailableCallEndpointsChanged",
                )),
            },
        )
    }
}

/// `public native void onMuteStateChanged(boolean)`.
///
/// # Safety
/// As above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_telecom_CallEventCallback_00024Rust_onMuteStateChanged(
    env: *mut JNIEnv,
    this: jobject,
    is_muted: jboolean,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<CallEventCallbackRust>(&this);
        let is_muted = is_muted != 0;
        oxidroid_jni::native::callback(
            env,
            "android.telecom.CallEventCallback.onMuteStateChanged",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_mute_state_changed(env, this, is_muted),
                None => Err(Error::Closed(
                    "rust.android.telecom.CallEventCallback$Rust.onMuteStateChanged",
                )),
            },
        )
    }
}

/// `public native void onCallStreamingFailed(int)`.
///
/// # Safety
/// As above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_telecom_CallEventCallback_00024Rust_onCallStreamingFailed(
    env: *mut JNIEnv,
    this: jobject,
    reason: i32,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<CallEventCallbackRust>(&this);
        oxidroid_jni::native::callback(
            env,
            "android.telecom.CallEventCallback.onCallStreamingFailed",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_call_streaming_failed(env, this, reason),
                None => Err(Error::Closed(
                    "rust.android.telecom.CallEventCallback$Rust.onCallStreamingFailed",
                )),
            },
        )
    }
}

/// `public native void onEvent(String, Bundle)`.
///
/// # Safety
/// As above; `event` a `String` or null and `extras` a `Bundle` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_telecom_CallEventCallback_00024Rust_onEvent(
    env: *mut JNIEnv,
    this: jobject,
    event: jobject,
    extras: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<CallEventCallbackRust>(&this);
        let event = oxidroid_jni::native::arg::<JString>(&event);
        let extras = oxidroid_jni::native::arg::<Bundle>(&extras);
        oxidroid_jni::native::callback(env, "android.telecom.CallEventCallback.onEvent", |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_event(env, this, event, extras),
                None => Err(Error::Closed(
                    "rust.android.telecom.CallEventCallback$Rust.onEvent",
                )),
            }
        })
    }
}
