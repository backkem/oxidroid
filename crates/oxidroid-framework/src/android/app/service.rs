//! `android.app.Service`, and `rust.android.app.Service$Rust`, through which Rust extends it: the
//! class Android makes by name, from the manifest's `<service android:name>`, when it is first
//! started.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jint, jlong, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method};

use crate::android::app::Notification;
use crate::android::content::{Context, Intent};
use crate::android::os::IBinder;

/// `public abstract class android.app.Service`, a `Context` across an ancestor with no bindings
/// (`ContextWrapper`).
#[repr(transparent)]
pub struct Service(Context);

// SAFETY: generated from `android/app/Service.class`: `#[repr(transparent)]` over `Context`, its
// nearest bound superclass; its own cell.
unsafe impl Class for Service {
    const NAME: &'static str = "android/app/Service";
    type Super = Context;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Service::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its bound ancestor `Context` (`ComponentCallbacks2` has
// no bindings).
unsafe impl Is<Service> for Service {}
// SAFETY: as above.
unsafe impl Is<Context> for Service {}

impl Deref for Service {
    type Target = Context;
    fn deref(&self) -> &Context {
        &self.0
    }
}

impl Service {
    /// `public static final int START_NOT_STICKY = 2`.
    pub const START_NOT_STICKY: i32 = 2;
    /// `public static final int STOP_FOREGROUND_REMOVE = 1`.
    pub const STOP_FOREGROUND_REMOVE: i32 = 1;

    /// `public final void startForeground(int id, @NonNull android.app.Notification notification,
    /// @RequiresPermission int foregroundServiceType)`.
    pub fn start_foreground<'l>(
        &self,
        env: &mut Env<'l>,
        id: i32,
        notification: &Notification,
        foreground_service_type: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("startForeground");
        env.call::<Service, _, _>(self, &M, (id, notification, foreground_service_type))
    }

    /// `public final void stopForeground(int notificationBehavior)`.
    pub fn stop_foreground<'l>(
        &self,
        env: &mut Env<'l>,
        notification_behavior: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("stopForeground");
        env.call::<Service, _, _>(self, &M, (notification_behavior,))
    }

    /// `public final void stopSelf()`.
    pub fn stop_self<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("stopSelf");
        env.call::<Service, _, _>(self, &M, ())
    }
}

/// `rust.android.app.Service$Rust`, which the generator writes: a `Service` whose overridden
/// methods forward to Rust ([`ServiceImpl`]). This view of it is the subclass's: it has the
/// protected members and the `super_` calls, which a `&Service` has not.
#[repr(transparent)]
pub struct ServiceRust(Service);

// SAFETY: generated: `#[repr(transparent)]` over `Service`, its superclass; its own cell.
unsafe impl Class for ServiceRust {
    const NAME: &'static str = "rust/android/app/Service$Rust";
    type Super = Service;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ServiceRust::NAME);
        &CELL
    }
}

// SAFETY: from the class it extends: itself, `Service` and `Context`.
unsafe impl Is<ServiceRust> for ServiceRust {}
// SAFETY: as above.
unsafe impl Is<Service> for ServiceRust {}
// SAFETY: as above.
unsafe impl Is<Context> for ServiceRust {}

impl Deref for ServiceRust {
    type Target = Service;
    fn deref(&self) -> &Service {
        &self.0
    }
}

impl Forwarder for ServiceRust {
    type State = Arc<dyn ServiceImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn ServiceImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's subclass of `Service`: one method per method the forwarder overrides (the ones the
/// generator was told to). Each calls the one it replaces unless given; an abstract one replaces
/// none, so it is always given.
pub trait ServiceImpl: Send + Sync + 'static {
    /// `public void onCreate()`, called by Android on the main thread, once, when it makes the
    /// service.
    fn on_create<'l>(&self, env: &mut Env<'l>, this: &ServiceRust) -> Result<(), Error<'l>> {
        this.super_on_create(env)
    }

    /// `public int onStartCommand(android.content.Intent intent, int flags, int startId)`, called
    /// by Android on the main thread for each start; what it returns says what Android does when it
    /// ends the process with the service started.
    fn on_start_command<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ServiceRust,
        intent: Option<&Intent>,
        flags: i32,
        start_id: i32,
    ) -> Result<i32, Error<'l>> {
        this.super_on_start_command(env, intent, flags, start_id)
    }

    /// `public abstract @Nullable android.os.IBinder onBind(android.content.Intent intent)`, called
    /// by Android on the main thread when a client binds; abstract, so Rust gives it.
    fn on_bind<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ServiceRust,
        intent: Option<&Intent>,
    ) -> Result<Option<Local<'l, IBinder>>, Error<'l>>;

    /// `public void onDestroy()`, called by Android on the main thread when the service is stopped.
    fn on_destroy<'l>(&self, env: &mut Env<'l>, this: &ServiceRust) -> Result<(), Error<'l>> {
        this.super_on_destroy(env)
    }
}

impl ServiceRust {
    /// A new `Service$Rust` whose overridden methods are `state`'s. Android makes the one an app
    /// runs as itself, by name: see [`ServiceRust::set_factory`].
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl ServiceImpl,
    ) -> Result<Local<'l, ServiceRust>, Error<'l>> {
        oxidroid_jni::handle::make::<ServiceRust>(env, Arc::new(state))
    }

    /// Sets what makes the state of the `Service$Rust` that Android makes by name. Set it in
    /// `JNI_OnLoad`, which runs first (the forwarder's static initializer loads the library).
    /// Only the first is kept: whether this was it.
    pub fn set_factory<S: ServiceImpl>(factory: impl Fn() -> S + Send + Sync + 'static) -> bool {
        oxidroid_jni::handle::set_factory::<ServiceRust>(move || {
            Arc::new(factory()) as Arc<dyn ServiceImpl>
        })
    }
    /// Sets what makes the state of `Service$Rust`'s subclass `name`, which Android makes by name
    /// too: a class of the app's DEX that extends `Service$Rust` with nothing but a constructor, so
    /// that one forwarder serves two components of a manifest, each with a state of its own (rule
    /// 35). Only the first for a name is kept: whether this was it.
    pub fn set_factory_as<S: ServiceImpl>(
        name: &'static str,
        factory: impl Fn() -> S + Send + Sync + 'static,
    ) -> bool {
        oxidroid_jni::handle::set_factory_as::<ServiceRust>(name, move || {
            Arc::new(factory()) as Arc<dyn ServiceImpl>
        })
    }

    /// `super.onCreate()`: `Service`'s own.
    pub fn super_on_create<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onCreate");
        env.call_nonvirtual::<Service, _, _>(self, &M, ())
    }

    /// `super.onStartCommand(intent, flags, startId)`: `Service`'s own.
    pub fn super_on_start_command<'l>(
        &self,
        env: &mut Env<'l>,
        intent: Option<&Intent>,
        flags: i32,
        start_id: i32,
    ) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("onStartCommand");
        env.call_nonvirtual::<Service, _, _>(self, &M, (intent, flags, start_id))
    }

    /// `super.onDestroy()`: `Service`'s own.
    pub fn super_on_destroy<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onDestroy");
        env.call_nonvirtual::<Service, _, _>(self, &M, ())
    }
}

// The natives of `rust.android.app.Service$Rust`: each finds the state and calls it; once it is
// closed, an abstract one is refused in words and every other runs the one it overrides.

/// `private static native long rust$made()`.
///
/// # Safety
/// Called by Java only, as that native method.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_Service_00024Rust_rust_00024made(
    env: *mut JNIEnv,
    _class: jobject,
) -> jlong {
    // SAFETY: Java calls this with its environment, on this thread.
    unsafe { oxidroid_jni::native::call(env, |_| oxidroid_jni::handle::made::<ServiceRust>()) }
}
/// `private static native long rust$madeAs(String name)`: the state of the subclass `name` (rule
/// 35).
///
/// # Safety
/// Called by Java only, as that native method.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_Service_00024Rust_rust_00024madeAs(
    env: *mut JNIEnv,
    _class: jobject,
    name: jobject,
) -> jlong {
    // SAFETY: Java calls this with its environment, on this thread; `name` is a `String` or null.
    unsafe {
        let name = oxidroid_jni::native::arg::<JString>(&name);
        oxidroid_jni::native::call(env, |env| {
            let name = name
                .ok_or_else(|| Error::Null("rust$madeAs's name".into()))?
                .to_rust(env)?;
            oxidroid_jni::handle::made_as::<ServiceRust>(&name)
        })
    }
}

/// `public native void onCreate()`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.android.app.Service$Rust`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_Service_00024Rust_onCreate(
    env: *mut JNIEnv,
    this: jobject,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.app.Service$Rust`.
    unsafe {
        let this = oxidroid_jni::native::this::<ServiceRust>(&this);
        oxidroid_jni::native::call(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_create(env, this),
            None => this.super_on_create(env),
        })
    }
}

/// `public native int onStartCommand(Intent, int, int)`.
///
/// # Safety
/// As above; `intent` is an `Intent` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_Service_00024Rust_onStartCommand(
    env: *mut JNIEnv,
    this: jobject,
    intent: jobject,
    flags: jint,
    start_id: jint,
) -> jint {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<ServiceRust>(&this);
        let intent = oxidroid_jni::native::arg::<Intent>(&intent);
        oxidroid_jni::native::call(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_start_command(env, this, intent, flags, start_id),
            None => this.super_on_start_command(env, intent, flags, start_id),
        })
    }
}

/// `public native android.os.IBinder onBind(Intent)`.
///
/// # Safety
/// As above; `intent` is an `Intent` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_Service_00024Rust_onBind(
    env: *mut JNIEnv,
    this: jobject,
    intent: jobject,
) -> jobject {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<ServiceRust>(&this);
        let intent = oxidroid_jni::native::arg::<Intent>(&intent);
        oxidroid_jni::native::object(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_bind(env, this, intent),
            None => Err(Error::Closed("rust.android.app.Service$Rust.onBind")),
        })
    }
}

/// `public native void onDestroy()`.
///
/// # Safety
/// As above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_Service_00024Rust_onDestroy(
    env: *mut JNIEnv,
    this: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<ServiceRust>(&this);
        oxidroid_jni::native::call(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_destroy(env, this),
            None => this.super_on_destroy(env),
        })
    }
}
