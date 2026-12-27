//! `android.app.Application`, and `rust.android.app.Application$Rust`, through which Rust extends
//! it: the class Android makes by name, from the manifest's `android:name`, before any activity.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jint, jlong, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method};

use crate::android::content::Context;

/// `public class android.app.Application`, a `Context` across an ancestor with no bindings
/// (`ContextWrapper`).
#[repr(transparent)]
pub struct Application(Context);

// SAFETY: generated from `android/app/Application.class`: `#[repr(transparent)]` over `Context`,
// its nearest bound superclass; its own cell.
unsafe impl Class for Application {
    const NAME: &'static str = "android/app/Application";
    type Super = Context;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Application::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its bound ancestor `Context` (`ComponentCallbacks2` has
// no bindings).
unsafe impl Is<Application> for Application {}
// SAFETY: as above.
unsafe impl Is<Context> for Application {}

impl Deref for Application {
    type Target = Context;
    fn deref(&self) -> &Context {
        &self.0
    }
}

impl Application {
    /// `public static String getProcessName()`.
    pub fn get_process_name<'l>(
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getProcessName");
        env.call_static::<Application, _, _>(&M, ())
    }

    /// `public @CallSuper void onCreate()`.
    pub fn on_create<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onCreate");
        env.call::<Application, _, _>(self, &M, ())
    }

    /// `public @CallSuper void onTrimMemory(int level)`.
    pub fn on_trim_memory<'l>(&self, env: &mut Env<'l>, level: i32) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onTrimMemory");
        env.call::<Application, _, _>(self, &M, (level,))
    }
}

/// `rust.android.app.Application$Rust`, which the generator writes: an `Application` whose
/// overridden methods forward to Rust ([`ApplicationImpl`]). This view of it is the subclass's: it
/// has the protected members and the `super_` calls, which a `&Application` has not.
#[repr(transparent)]
pub struct ApplicationRust(Application);

// SAFETY: generated: `#[repr(transparent)]` over `Application`, its superclass; its own cell.
unsafe impl Class for ApplicationRust {
    const NAME: &'static str = "rust/android/app/Application$Rust";
    type Super = Application;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ApplicationRust::NAME);
        &CELL
    }
}

// SAFETY: from the class it extends: itself, `Application` and `Context`.
unsafe impl Is<ApplicationRust> for ApplicationRust {}
// SAFETY: as above.
unsafe impl Is<Application> for ApplicationRust {}
// SAFETY: as above.
unsafe impl Is<Context> for ApplicationRust {}

impl Deref for ApplicationRust {
    type Target = Application;
    fn deref(&self) -> &Application {
        &self.0
    }
}

impl Forwarder for ApplicationRust {
    type State = Arc<dyn ApplicationImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn ApplicationImpl>> = Forwarding::new();
        &F
    }
}

/// What only [`ApplicationRust::super_on_create`] gives: `onCreate` is `@CallSuper`, so its
/// override returns this, and cannot without calling the one it replaces.
pub struct OnCreateCalled(());

/// What only [`ApplicationRust::super_on_trim_memory`] gives, as [`OnCreateCalled`].
pub struct OnTrimMemoryCalled(());

/// Rust's subclass of `Application`: one method per method the forwarder overrides (the ones the
/// generator was told to). Each calls the one it replaces unless given.
pub trait ApplicationImpl: Send + Sync + 'static {
    /// `protected void attachBaseContext(android.content.Context base)` (of `ContextWrapper`, which
    /// has no bindings), called by Android before `onCreate`. Until the one it replaces has run,
    /// the application has no base: every `Context` method of it throws.
    fn attach_base_context<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ApplicationRust,
        base: Option<&Context>,
    ) -> Result<(), Error<'l>> {
        this.super_attach_base_context(env, base)
    }

    /// `public @CallSuper void onCreate()`, called by Android on the main thread.
    fn on_create<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ApplicationRust,
    ) -> Result<OnCreateCalled, Error<'l>> {
        this.super_on_create(env)
    }

    /// `public @CallSuper void onTrimMemory(int level)`, called by Android on the main thread.
    fn on_trim_memory<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ApplicationRust,
        level: i32,
    ) -> Result<OnTrimMemoryCalled, Error<'l>> {
        this.super_on_trim_memory(env, level)
    }
}

impl ApplicationRust {
    /// A new `Application$Rust` whose overridden methods are `state`'s. Android makes the one an
    /// app runs as itself, by name: see [`ApplicationRust::set_factory`].
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl ApplicationImpl,
    ) -> Result<Local<'l, ApplicationRust>, Error<'l>> {
        oxidroid_jni::handle::make::<ApplicationRust>(env, Arc::new(state))
    }

    /// Sets what makes the state of the `Application$Rust` that Android makes by name. Set it in
    /// `JNI_OnLoad`, which runs first (the forwarder's static initializer loads the library).
    /// Only the first is kept: whether this was it.
    pub fn set_factory<S: ApplicationImpl>(
        factory: impl Fn() -> S + Send + Sync + 'static,
    ) -> bool {
        oxidroid_jni::handle::set_factory::<ApplicationRust>(move || {
            Arc::new(factory()) as Arc<dyn ApplicationImpl>
        })
    }
    /// Sets what makes the state of `Application$Rust`'s subclass `name`, which Android makes by
    /// name too: a class of the app's DEX that extends `Application$Rust` with nothing but a
    /// constructor, so that one forwarder serves two components of a manifest, each with a state of
    /// its own (rule 35). Only the first for a name is kept: whether this was it.
    pub fn set_factory_as<S: ApplicationImpl>(
        name: &'static str,
        factory: impl Fn() -> S + Send + Sync + 'static,
    ) -> bool {
        oxidroid_jni::handle::set_factory_as::<ApplicationRust>(name, move || {
            Arc::new(factory()) as Arc<dyn ApplicationImpl>
        })
    }

    /// `protected void attachBaseContext(android.content.Context base)` (of `ContextWrapper`),
    /// called virtually.
    pub fn attach_base_context<'l>(
        &self,
        env: &mut Env<'l>,
        base: Option<&Context>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("attachBaseContext");
        env.call::<Application, _, _>(self, &M, (base,))
    }

    /// `super.attachBaseContext(base)`: `ContextWrapper`'s own.
    pub fn super_attach_base_context<'l>(
        &self,
        env: &mut Env<'l>,
        base: Option<&Context>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("attachBaseContext");
        env.call_nonvirtual::<Application, _, _>(self, &M, (base,))
    }

    /// `super.onCreate()`: `Application`'s own.
    pub fn super_on_create<'l>(&self, env: &mut Env<'l>) -> Result<OnCreateCalled, Error<'l>> {
        static M: Method = Method::new("onCreate");
        env.call_nonvirtual::<Application, _, ()>(self, &M, ())?;
        Ok(OnCreateCalled(()))
    }

    /// `super.onTrimMemory(level)`: `Application`'s own.
    pub fn super_on_trim_memory<'l>(
        &self,
        env: &mut Env<'l>,
        level: i32,
    ) -> Result<OnTrimMemoryCalled, Error<'l>> {
        static M: Method = Method::new("onTrimMemory");
        env.call_nonvirtual::<Application, _, ()>(self, &M, (level,))?;
        Ok(OnTrimMemoryCalled(()))
    }
}

// The natives of `rust.android.app.Application$Rust`: each finds the state and calls it; once it is
// closed, every one runs the one it overrides (none is abstract).

/// `private static native long rust$made()`.
///
/// # Safety
/// Called by Java only, as that native method.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_Application_00024Rust_rust_00024made(
    env: *mut JNIEnv,
    _class: jobject,
) -> jlong {
    // SAFETY: Java calls this with its environment, on this thread.
    unsafe { oxidroid_jni::native::call(env, |_| oxidroid_jni::handle::made::<ApplicationRust>()) }
}
/// `private static native long rust$madeAs(String name)`: the state of the subclass `name` (rule
/// 35).
///
/// # Safety
/// Called by Java only, as that native method.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_Application_00024Rust_rust_00024madeAs(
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
            oxidroid_jni::handle::made_as::<ApplicationRust>(&name)
        })
    }
}

/// `protected native void attachBaseContext(Context)`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.android.app.Application$Rust`; `base` is a
/// `Context` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_Application_00024Rust_attachBaseContext(
    env: *mut JNIEnv,
    this: jobject,
    base: jobject,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.app.Application$Rust`; `base` is a `Context` or null.
    unsafe {
        let this = oxidroid_jni::native::this::<ApplicationRust>(&this);
        let base = oxidroid_jni::native::arg::<Context>(&base);
        oxidroid_jni::native::call(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.attach_base_context(env, this, base),
            None => this.super_attach_base_context(env, base),
        })
    }
}

/// `public native void onCreate()`.
///
/// # Safety
/// As above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_Application_00024Rust_onCreate(
    env: *mut JNIEnv,
    this: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<ApplicationRust>(&this);
        oxidroid_jni::native::call(env, |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_create(env, this)?,
                None => this.super_on_create(env)?,
            };
            Ok(())
        })
    }
}

/// `public native void onTrimMemory(int)`.
///
/// # Safety
/// As above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_Application_00024Rust_onTrimMemory(
    env: *mut JNIEnv,
    this: jobject,
    level: jint,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<ApplicationRust>(&this);
        oxidroid_jni::native::call(env, |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_trim_memory(env, this, level)?,
                None => this.super_on_trim_memory(env, level)?,
            };
            Ok(())
        })
    }
}
