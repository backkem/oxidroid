//! The unsafe code that is this crate's own: the activity handed over, the main thread's way into Java, the clock
//! the display's signals are timed by, and the rate asked of the display.
//!
//! What is declared here was compared on 2026-12-22 with the headers of Android's source tree at
//! `android-17.0.0_r2`; only names, types and values are taken.
//!
//! | Project, revision | Headers | Licence, by each file's own header |
//! |---|---|---|
//! | `platform/frameworks/native`, `593e3052380a5890d9c5fcefcda1e7275f6a2c01` | `libs/nativewindow/include/android/native_window.h` | Apache License 2.0 |
//! | `platform/bionic`, `1e1721d77f0129d8c097bc7a745c65cece499ae1` | `libc/include/time.h`, with `bits/timespec.h` beside it; `libc/kernel/uapi/linux/time.h` | BSD, two clauses; `linux/time.h` is generated from Linux's own and states none |

use std::cell::Cell;
use std::ffi::{CStr, c_int, c_void};
use std::time::Duration;

use oxidroid_activity::{Java, Priority, Window, log, set_tag};
use oxidroid_framework::android::app::{Activity, ApplicationImpl, ApplicationRust};
use oxidroid_jni::raw::{JNIEnv, jobject};
use oxidroid_jni::{Env, Error, Object, native};

thread_local! {
    /// The main thread's environment, on the main thread only: null on every other.
    static MAIN: Cell<*mut JNIEnv> = const { Cell::new(std::ptr::null_mut()) };
}

/// What Android makes of the app before anything else, by the application's name in the manifest. It does nothing of
/// its own: its class loads the library, and so the app's own classes find their code there.
struct Application;

impl ApplicationImpl for Application {}

/// What an app's `JNI_OnLoad` does: names the app in Android's log, keeps the way into Java, and says what the
/// application is made of. Gives the version of JNI to answer Java with.
///
/// An app whose application does something of its own gives `oxidroid-framework` that factory before.
///
/// # Safety
/// `vm` is what the runtime gave `JNI_OnLoad`, and this runs in that call.
pub unsafe fn on_load(vm: *mut c_void, tag: &'static CStr) -> i32 {
    set_tag(tag);
    // SAFETY: the caller's guarantee.
    let version = unsafe { oxidroid_jni::on_load(vm.cast(), "rust/android/app/Application$Rust") };
    ApplicationRust::set_factory(|| Application);
    if version <= 0 {
        log(Priority::Error, "no way into Java");
    }
    version
}

/// Runs `f` with the activity an entry was handed, and keeps the main thread's environment for `on_main`. What
/// fails is logged as `what`.
pub fn with_activity(
    java: Java<'_>,
    what: &str,
    f: impl for<'l> FnOnce(&mut Env<'l>, &Activity) -> Result<(), Error<'l>>,
) {
    if !oxidroid_jni::is_loaded() {
        let why = "Java did not load this library; is the manifest's application `rust.android.app.Application$Rust`?";
        log(Priority::Error, &format!("{what}: {why}"));
        return;
    }
    let (env, object) = (java.env().cast::<JNIEnv>(), jobject::new(java.activity()));
    MAIN.set(env);
    // SAFETY: the main thread's environment and a reference that is good for the call `java` lasts for:
    // `oxidroid-activity` makes no other. Nothing is left pending for `NativeActivity`: an error is logged here.
    unsafe {
        let object = native::arg::<Object>(&object);
        native::call(env, |env| {
            let done = object
                .ok_or_else(|| Error::Null("the activity".into()))
                .and_then(|object| env.cast::<Activity, Object>(object))
                .and_then(|activity| activity.ok_or_else(|| Error::WrongType("no activity".into())))
                .and_then(|activity| f(env, activity));
            if let Err(e) = done {
                let words = e.describe(env);
                log(Priority::Error, &format!("{what}: {words}"));
            }
            Ok(())
        });
    }
}

/// Runs `f` with the main thread's environment, in a frame of its own; does nothing on any other
/// thread. For the callbacks `NativeActivity` makes there.
pub fn on_main(f: impl for<'l> FnOnce(&mut Env<'l>)) {
    let env = MAIN.get();
    if env.is_null() {
        return;
    }
    // SAFETY: this thread's environment, which lasts as long as the thread does: Java made the
    // main thread and never detaches it. The callback this runs in is a native method's call.
    unsafe {
        native::call(env, |env| {
            // No frame, no work: nothing of it is thrown into Android's own code.
            let _ = env.frame(32, |env| {
                f(env);
                Ok(())
            });
            Ok(())
        });
    }
}

/// `struct timespec` (LP64; `time.h`, Bionic's libc).
#[repr(C)]
struct timespec {
    tv_sec: i64,
    tv_nsec: i64,
}

const CLOCK_MONOTONIC: c_int = 1;

#[link(name = "nativewindow")]
unsafe extern "C" {
    /// `native_window.h`, since API 30.
    fn ANativeWindow_setFrameRate(window: *mut c_void, rate: f32, compatibility: i8) -> i32;
}

unsafe extern "C" {
    fn clock_gettime(clock: c_int, out: *mut timespec) -> c_int;
}

/// The time now by the clock the choreographer gives the display's signals in.
pub fn now() -> Duration {
    let mut t = timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: a timespec for the call to fill; it cannot fail for this clock, and then leaves 0.
    unsafe { clock_gettime(CLOCK_MONOTONIC, &mut t) };
    Duration::new(
        u64::try_from(t.tv_sec).unwrap_or(0),
        u32::try_from(t.tv_nsec).unwrap_or(0),
    )
}

/// Tells Android how many frames a second the window will be given, so that the display may go
/// slower too; 0 takes it back. False when Android will not hear it.
pub fn frame_rate(window: &Window, rate: f32) -> bool {
    /// The rate is a wish: nothing here is wrong at another.
    const DEFAULT: i8 = 0;
    // SAFETY: a live window for the length of the call, which keeps nothing of it.
    unsafe { ANativeWindow_setFrameRate(window.raw(), rate, DEFAULT) == 0 }
}

/// A native fault, on purpose: how a check sees one told.
pub fn fault() {
    // SAFETY: none: a write to address 0, which no process of Android's has mapped, so the kernel
    // ends the process here with SIGSEGV. Only a debug property a shell sets leads to it.
    unsafe { core::ptr::null_mut::<u8>().write_volatile(1) };
}
