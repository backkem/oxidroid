//! `android.content.ServiceConnection`: how a client hears that a service it bound is connected,
//! and lost, and `rust.android.content.ServiceConnection$Rust`, through which Rust implements it.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::content::ComponentName;
use crate::android::os::IBinder;

/// `public interface android.content.ServiceConnection`.
#[repr(transparent)]
pub struct ServiceConnection(Object);

// SAFETY: generated from `android/content/ServiceConnection.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for ServiceConnection {
    const NAME: &'static str = "android/content/ServiceConnection";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ServiceConnection::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ServiceConnection> for ServiceConnection {}

impl Deref for ServiceConnection {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ServiceConnection {
    /// `void onServiceConnected(android.content.ComponentName name, android.os.IBinder service)`.
    pub fn on_service_connected<'l>(
        &self,
        env: &mut Env<'l>,
        name: Option<&ComponentName>,
        service: Option<&IBinder>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onServiceConnected");
        env.call::<ServiceConnection, _, _>(self, &M, (name, service))
    }

    /// `void onServiceDisconnected(android.content.ComponentName name)`.
    pub fn on_service_disconnected<'l>(
        &self,
        env: &mut Env<'l>,
        name: Option<&ComponentName>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onServiceDisconnected");
        env.call::<ServiceConnection, _, _>(self, &M, (name,))
    }
}

/// `rust.android.content.ServiceConnection$Rust`, which the generator writes: a raw
/// `ServiceConnection` whose methods forward to Rust ([`ServiceConnectionImpl`]).
#[repr(transparent)]
pub struct ServiceConnectionRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for ServiceConnectionRust {
    const NAME: &'static str = "rust/android/content/ServiceConnection$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ServiceConnectionRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ServiceConnectionRust> for ServiceConnectionRust {}
// SAFETY: it implements `ServiceConnection`.
unsafe impl Is<ServiceConnection> for ServiceConnectionRust {}

impl Deref for ServiceConnectionRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Forwarder for ServiceConnectionRust {
    type State = Arc<dyn ServiceConnectionImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn ServiceConnectionImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `ServiceConnection`.
pub trait ServiceConnectionImpl: Send + Sync + 'static {
    /// `void onServiceConnected(android.content.ComponentName name, android.os.IBinder service)`.
    fn on_service_connected<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ServiceConnectionRust,
        name: Option<&ComponentName>,
        service: Option<&IBinder>,
    ) -> Result<(), Error<'l>>;

    /// `void onServiceDisconnected(android.content.ComponentName name)`.
    fn on_service_disconnected<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ServiceConnectionRust,
        name: Option<&ComponentName>,
    ) -> Result<(), Error<'l>>;
}

impl ServiceConnectionRust {
    /// A new `ServiceConnection$Rust` whose methods are `state`'s, as a `ServiceConnection`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl ServiceConnectionImpl,
    ) -> Result<Local<'l, ServiceConnection>, Error<'l>> {
        let made = oxidroid_jni::handle::make::<ServiceConnectionRust>(env, Arc::new(state))?;
        Ok(Local::up(made))
    }
}

// The natives of `rust.android.content.ServiceConnection$Rust`: each finds the state and calls it;
// once it is closed, each is refused in words.

/// `public native void onServiceConnected(ComponentName, IBinder)`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.android.content.ServiceConnection$Rust`;
/// `name` a `ComponentName` or null and `service` an `IBinder` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_content_ServiceConnection_00024Rust_onServiceConnected(
    env: *mut JNIEnv,
    this: jobject,
    name: jobject,
    service: jobject,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.content.ServiceConnection$Rust`; `name` a `ComponentName` or null and `service`
    // an `IBinder` or null.
    unsafe {
        let this = oxidroid_jni::native::this::<ServiceConnectionRust>(&this);
        let name = oxidroid_jni::native::arg::<ComponentName>(&name);
        let service = oxidroid_jni::native::arg::<IBinder>(&service);
        oxidroid_jni::native::callback(
            env,
            "android.content.ServiceConnection.onServiceConnected",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_service_connected(env, this, name, service),
                None => Err(Error::Closed(
                    "rust.android.content.ServiceConnection$Rust.onServiceConnected",
                )),
            },
        )
    }
}

/// `public native void onServiceDisconnected(ComponentName)`.
///
/// # Safety
/// As above; `name` a `ComponentName` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_content_ServiceConnection_00024Rust_onServiceDisconnected(
    env: *mut JNIEnv,
    this: jobject,
    name: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<ServiceConnectionRust>(&this);
        let name = oxidroid_jni::native::arg::<ComponentName>(&name);
        oxidroid_jni::native::callback(
            env,
            "android.content.ServiceConnection.onServiceDisconnected",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_service_disconnected(env, this, name),
                None => Err(Error::Closed(
                    "rust.android.content.ServiceConnection$Rust.onServiceDisconnected",
                )),
            },
        )
    }
}
