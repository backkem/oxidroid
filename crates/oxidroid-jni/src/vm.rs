//! The process's `JavaVM` and the app's class loader, kept by [`on_load`]; threads of Rust's
//! attached by [`attach`].

use std::ffi::CString;
use std::sync::OnceLock;
use std::sync::atomic::Ordering;

use crate::class::{LOOKUPS, Shared, c, dotted};
use crate::raw::{Attached, JNI_VERSION_1_6, JavaVM, Jni, Vm, jint, jmethodID, jobject, jvalue};
use crate::{Env, Error, Local, Object, native};

static VM: OnceLock<Vm> = OnceLock::new();

/// The app's class loader, and `ClassLoader.loadClass(String)`.
struct AppLoader {
    loader: Shared,
    load_class: jmethodID,
}
// SAFETY: a global reference and a method identity of a class that stays loaded: valid on
// every thread.
unsafe impl Send for AppLoader {}
// SAFETY: as above.
unsafe impl Sync for AppLoader {}

static LOADER: OnceLock<AppLoader> = OnceLock::new();

/// What a native library's `JNI_OnLoad` does first: keeps the `JavaVM`, and the class loader of
/// `app_class` (a class of the app, slashed: `proof/Main`), which `FindClass` sees only here and
/// in the app's own native methods. Every class is then found through that loader, on any
/// thread. Returns the JNI version to give back to Java, or -1 when the class is not found.
///
/// # Safety
/// `vm` is the `JavaVM*` that `JNI_OnLoad` was given, called on the thread loading the library
/// (from `System.loadLibrary` in one of the app's classes).
pub unsafe fn on_load(vm: *mut JavaVM, app_class: &str) -> jint {
    let vm = Vm(vm);
    let _ = VM.set(vm);
    // SAFETY: the thread loading the library is attached.
    let Attached::Yes(jni) = (unsafe { vm.get_env() }) else {
        return -1;
    };
    // SAFETY: this thread's environment, in the frame of `JNI_OnLoad`, which `f` cannot leave.
    let kept = native::catch(jni, |env| keep_loader(env, app_class));
    if kept.is_some() { JNI_VERSION_1_6 } else { -1 }
}

fn keep_loader<'l>(env: &mut Env<'l>, app_class: &str) -> Result<(), Error<'l>> {
    let jni = env.jni();
    // SAFETY: this thread's environment with no exception pending; names NUL-terminated.
    unsafe {
        let app = jni.find_class(c(app_class).as_ptr());
        env.check()?;
        let app =
            Local::<Object>::from_raw(jni, app).ok_or_else(|| Error::Missing(dotted(app_class)))?;
        let class_class = jni.find_class(c"java/lang/Class".as_ptr());
        let get_loader = jni.get_method_id(
            class_class,
            c"getClassLoader".as_ptr(),
            c"()Ljava/lang/ClassLoader;".as_ptr(),
            false,
        );
        env.check()?;
        let loader: jobject =
            jni.call_virtual(crate::refs::raw(&*app), get_loader, core::ptr::null());
        env.check()?;
        let loader_class = jni.find_class(c"java/lang/ClassLoader".as_ptr());
        let load_class = jni.get_method_id(
            loader_class,
            c"loadClass".as_ptr(),
            c"(Ljava/lang/String;)Ljava/lang/Class;".as_ptr(),
            false,
        );
        env.check()?;
        LOOKUPS.fetch_add(2, Ordering::Relaxed);
        let global = jni.new_global_ref(loader);
        jni.delete_local_ref(loader);
        jni.delete_local_ref(class_class);
        jni.delete_local_ref(loader_class);
        if global.is_null() {
            return Err(Error::Jni("NewGlobalRef returned null: out of memory"));
        }
        if LOADER
            .set(AppLoader {
                loader: Shared(global),
                load_class,
            })
            .is_err()
        {
            jni.delete_global_ref(global);
        }
    }
    Ok(())
}

/// The class `name` (slashed), through the app's loader when it is kept, else `FindClass`.
pub(crate) fn load_class<'l>(
    env: &mut Env<'l>,
    name: &str,
) -> Result<Local<'l, Object>, Error<'l>> {
    LOOKUPS.fetch_add(1, Ordering::Relaxed);
    let jni = env.jni();
    let class = match LOADER.get() {
        // An array class (`[B`) is no class a loader defines: `FindClass` makes it.
        Some(_) if name.starts_with('[') => {
            // SAFETY: no exception is pending; a NUL-terminated descriptor.
            unsafe { jni.find_class(c(name).as_ptr()) }
        }
        Some(app) => {
            let dotted_name = crate::JString::new(env, &dotted(name))?;
            let arg = [jvalue {
                l: crate::refs::raw(&*dotted_name),
            }];
            // SAFETY: the loader is a live global `ClassLoader`, `load_class` its method taking a
            // `String`; no exception is pending.
            unsafe { jni.call_virtual::<jobject>(app.loader.0, app.load_class, arg.as_ptr()) }
        }
        // SAFETY: no exception is pending; a NUL-terminated name.
        None => unsafe { jni.find_class(c(name).as_ptr()) },
    };
    if let Err(e) = env.check() {
        // `ClassNotFoundException` (or `NoClassDefFoundError`): said in words.
        drop(e);
        return Err(Error::Missing(format!("class {}", dotted(name))));
    }
    // SAFETY: a new local reference to a `Class`, or null.
    unsafe { Local::from_raw(jni, class) }
        .ok_or_else(|| Error::Missing(format!("class {}", dotted(name))))
}

/// Runs `f` with this thread's environment, attaching the thread as a daemon for the moment if
/// it is not attached; does nothing without a `JavaVM`.
pub(crate) fn with_any_env(f: impl FnOnce(Jni)) {
    let Some(vm) = VM.get() else { return };
    // SAFETY: the VM is live.
    match unsafe { vm.get_env() } {
        Attached::Yes(jni) => f(jni),
        Attached::No => {
            // SAFETY: the thread is not attached; it is detached again before this returns.
            unsafe {
                if let Some(jni) = vm.attach(c"oxidroid-release".as_ptr(), true) {
                    f(jni);
                    vm.detach();
                }
            }
        }
        Attached::Failed => {}
    }
}

/// Why [`attach`] did not run its closure.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttachError {
    /// No `JavaVM`: `oxidroid_jni::on_load` did not run.
    NotLoaded,
    /// The thread is attached already, so it has an environment of its own: use that one.
    AlreadyAttached,
    /// `AttachCurrentThread` failed.
    Failed,
}

impl core::fmt::Display for AttachError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::NotLoaded => "oxidroid_jni::on_load has not run: there is no JavaVM",
            Self::AlreadyAttached => "this thread is attached already: use its environment",
            Self::Failed => "AttachCurrentThread failed",
        })
    }
}

/// Whether [`on_load`] has run: without it no thread finds Java, nor Java an app's own classes.
pub fn is_loaded() -> bool {
    VM.get().is_some()
}

/// Whether this thread is attached to Java now, by [`attach`] or by anybody: a system library that calls
/// Java on the thread that called it may attach it, and leave it so (Android's `getenv` in
/// `android_graphics_BLASTBufferQueue.cpp` and others).
pub fn is_attached() -> bool {
    // SAFETY: the VM is live.
    VM.get()
        .is_some_and(|vm| matches!(unsafe { vm.get_env() }, Attached::Yes(_)))
}

/// Attaches this thread of Rust's, named `name` in Java, runs `f` with its environment, and
/// detaches it, also when `f` panics. Every local reference `f` makes is gone with it.
///
/// A thread that is attached already (a thread of Java's, or one inside `attach`) is refused:
/// a second environment of one thread could make references of a frame it does not own. So a thread
/// that calls system libraries is not one to call this on: they may attach it ([`is_attached`]). Such
/// a thread sends what it asks of Java to one that does nothing else.
///
/// What `f` returns cannot hold a reference of its frame:
///
/// ```compile_fail
/// let s = oxidroid_jni::attach("worker", |env| oxidroid_jni::JString::new(env, "a local reference"));
/// ```
pub fn attach<R>(name: &str, f: impl for<'l> FnOnce(&mut Env<'l>) -> R) -> Result<R, AttachError> {
    let vm = *VM.get().ok_or(AttachError::NotLoaded)?;
    // SAFETY: the VM is live.
    match unsafe { vm.get_env() } {
        Attached::No => {}
        Attached::Yes(_) => return Err(AttachError::AlreadyAttached),
        Attached::Failed => return Err(AttachError::Failed),
    }
    let name = CString::new(name).unwrap_or_default();
    // SAFETY: the thread is not attached; `Detach` below detaches it.
    let jni = unsafe { vm.attach(name.as_ptr(), false) }.ok_or(AttachError::Failed)?;
    struct Detach(Vm);
    impl Drop for Detach {
        fn drop(&mut self) {
            // SAFETY: this thread was attached by `attach`, and every reference of its frame is
            // gone (`f` has returned or unwound).
            unsafe { self.0.detach() };
        }
    }
    let _detach = Detach(vm);
    // SAFETY: this thread's environment; the frame lasts until `Detach` runs, after `f`.
    let mut env = unsafe { Env::new(jni) };
    Ok(f(&mut env))
}
