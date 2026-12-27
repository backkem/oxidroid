//! An Android activity in Rust alone: its life as safe calls, its window's pixels, its touches and the
//! display's frames.
//!
//! Android has an activity of its own for apps without Java, `android.app.NativeActivity`. It loads the app's
//! library and calls it through C functions. This crate is those functions, declared by hand, behind types that
//! cannot be used wrongly; it depends on nothing.
//!
//! An app is a `Life`: what is to happen at each of an activity's callbacks. [`activity!`] names what makes
//! one, and is all there is to an app's entry:
//!
//! ```ignore
//! oxidroid_activity::activity!(|born| Box::new(Hello::new(born)));
//! ```
//!
//! - `life`: the callbacks.
//! - `Window` and `Frame`: the pixels, written by the processor, and shown when the frame is posted.
//! - `Looper`, `Waker`, `Choreographer`: a thread that sleeps until it is woken, touched, or due to draw.
//! - `InputQueue` and [`input`]: touches and keys.
//! - [`handoff`]: from the main thread, where the callbacks come, to a thread that does the work, and back when it
//!   is done: for an app whose drawing is not to hold up the main thread.
//! - `log`, `property`, `abort`: Android's log, its properties, and an end with words it keeps.
//!
//! Those in plain letters are there on Android only. The rest is the same everywhere, for tests.
//!
//! In the manifest, the activity is `android.app.NativeActivity`, with the library's name as the meta-data
//! `android.app.lib_name`; an app with no Java at all says `android:hasCode="false"`.

#![deny(unsafe_code)]

#[cfg(target_os = "android")]
#[allow(unsafe_code)]
mod ffi;
pub mod handoff;
pub mod input;
#[cfg(target_os = "android")]
pub mod life;
#[cfg(any(test, target_os = "android"))]
#[allow(unsafe_code)]
mod window;

#[cfg(all(target_os = "android", feature = "timelines"))]
pub use ffi::Timeline;
#[cfg(all(target_os = "android", panic = "unwind"))]
pub use ffi::abort;
#[cfg(target_os = "android")]
pub use ffi::{
    ANativeActivity, Choreographer, InputQueue, Looper, Poll, Priority, Waker, log, on_create,
    property, seconds_east, set_tag, thread_cpu_ns,
};
#[cfg(target_os = "android")]
pub use life::{Born, Java, Life, Lifecycle, Make};
#[cfg(target_os = "android")]
pub use window::{Frame, Geometry, LockError, Window};

/// The app's entry: exports `ANativeActivity_onCreate`, which Android calls for each activity it makes, with
/// what makes its `Life`, a `Make`. Once in an app, in its library; elsewhere than on Android it is nothing.
///
/// An app may be asked for a second activity while the first is still ending, so nothing here is one of a kind.
#[macro_export]
macro_rules! activity {
    ($make:expr) => {
        #[cfg(target_os = "android")]
        #[unsafe(no_mangle)]
        #[doc(hidden)]
        pub unsafe extern "C" fn ANativeActivity_onCreate(
            activity: *mut $crate::ANativeActivity,
            saved: *mut ::core::ffi::c_void,
            saved_len: usize,
        ) {
            // SAFETY: Android calls this, on the main thread, with an activity it has just made.
            unsafe { $crate::on_create(activity, saved, saved_len, $make) }
        }
    };
}
