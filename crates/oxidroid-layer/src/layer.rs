//! The layer, through Android's own classes, and its native window.
//!
//! What is declared here was compared with the headers of Android's source tree that `oxidroid-activity`'s `window`
//! and `ffi` name; only names, types and values are taken.

use std::ffi::c_void;
use std::ptr::NonNull;
use std::sync::Arc;

use oxidroid_framework::android::app::Activity;
use oxidroid_framework::android::view::{
    Surface, SurfaceControl, SurfaceControlBuilder, SurfaceControlTransaction,
};
use oxidroid_jni::raw::{JNIEnv, jobject};
use oxidroid_jni::{Env, Error, Global, JString};

use crate::Place;

/// Has the touches of the activity's window as it is now come when a finger makes them, or, not `at_once`, gathered for
/// the next frame, as is Android's way. On the main thread. Nothing to be done while the activity has no window.
pub fn touches_at_once<'l>(
    env: &mut Env<'l>,
    activity: &Activity,
    at_once: bool,
) -> Result<(), Error<'l>> {
    let Some(window) = activity.get_window(env)? else {
        return Ok(());
    };
    // `SOURCE_CLASS_POINTER` and `SOURCE_CLASS_NONE` of `android.view.InputDevice`.
    let class = if at_once { 2 } else { 0 };
    let view = window.get_decor_view(env)?;
    view.request_unbuffered_dispatch(env, class)
}

/// Opaque: `ANativeWindow` (`android/native_window.h`).
enum ANativeWindow {}

#[link(name = "android")]
unsafe extern "C" {
    /// `android/native_window_jni.h`, API 9. With a reference of the caller's.
    fn ANativeWindow_fromSurface(env: *mut JNIEnv, surface: jobject) -> *mut ANativeWindow;
    /// `android/native_window.h`, API 9.
    fn ANativeWindow_release(window: *mut ANativeWindow);
}

/// A layer over a part of an activity's window, seen once it is [placed](Layer::place).
pub struct Layer {
    control: Global<SurfaceControl>,
    surface: Global<Surface>,
    window: Arc<NativeWindow>,
    size: (u32, u32),
}

impl Layer {
    /// A layer that is nowhere yet, whose window has this many pixels, across and down. `name` is what
    /// Android's tools call it.
    pub fn new<'l>(env: &mut Env<'l>, name: &str, size: (u32, u32)) -> Result<Layer, Error<'l>> {
        let builder = SurfaceControlBuilder::new(env)?;
        let name = JString::new(env, name)?;
        builder.set_name(env, &name)?;
        builder.set_buffer_size(env, pixels(size.0), pixels(size.1))?;
        builder.set_opaque(env, true)?;
        let control = builder.build(env)?;
        let surface = Surface::new(env, &control)?;
        let window = env.lend(&*surface, |env, surface| {
            // SAFETY: this thread's environment and a live reference to a `Surface`, both for this call.
            unsafe { ANativeWindow_fromSurface(env, surface) }
        });
        let window =
            NonNull::new(window).ok_or_else(|| Error::Null("the layer's window".into()))?;
        Ok(Layer {
            control: Global::new(env, &*control)?,
            surface: Global::new(env, &*surface)?,
            window: Arc::new(NativeWindow(window)),
            size,
        })
    }

    /// What is drawn into to be seen on the layer.
    pub fn window(&self) -> Arc<NativeWindow> {
        self.window.clone()
    }

    /// Puts the layer over a part of the activity's window as it is now, and shows it there; the next picture drawn
    /// has the place's size. On the main thread. False while the activity has no window that is on the screen.
    pub fn place<'l>(
        &mut self,
        env: &mut Env<'l>,
        activity: &Activity,
        place: Place,
    ) -> Result<bool, Error<'l>> {
        let Some(window) = activity.get_window(env)? else {
            return Ok(false);
        };
        let Some(root) = window.get_root_surface_control(env)? else {
            return Ok(false);
        };
        let Some(change) = root.build_reparent_transaction(env, &self.control)? else {
            return Ok(false);
        };
        let size = (place.width, place.height);
        if self.size != size {
            change.set_buffer_size(env, &self.control, pixels(size.0), pixels(size.1))?;
            self.size = size;
        }
        change.set_position(env, &self.control, place.left as f32, place.top as f32)?;
        // Over the window's own picture, which is at 0.
        change.set_layer(env, &self.control, 1)?;
        change.set_visibility(env, &self.control, true)?;
        change.apply(env)?;
        Ok(true)
    }

    /// Takes the layer out of sight, where it stays.
    pub fn hide<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        let change = SurfaceControlTransaction::new(env)?;
        change.set_visibility(env, &self.control, false)?;
        change.apply(env)
    }

    /// Takes the layer off the screen for good. What still holds its window may go on drawing, and is not seen.
    pub fn close<'l>(self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        let change = SurfaceControlTransaction::new(env)?;
        change.reparent(env, &self.control, None)?;
        change.apply(env)?;
        self.surface.release(env)?;
        self.control.release(env)
    }
}

fn pixels(n: u32) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// A layer's window: one reference to an `ANativeWindow`, for whatever draws into one.
pub struct NativeWindow(NonNull<ANativeWindow>);

// SAFETY: an ANativeWindow is reference-counted and its calls are synchronised inside (it is a `Surface`); the
// reference this holds may be used and given back on any thread, and shared.
unsafe impl Send for NativeWindow {}
// SAFETY: as above.
unsafe impl Sync for NativeWindow {}

impl NativeWindow {
    /// The `ANativeWindow`, for a call that takes one. The pointer is good only while this lives, and is not to be
    /// released: the reference stays this one's.
    pub fn raw(&self) -> NonNull<c_void> {
        self.0.cast()
    }
}

impl Drop for NativeWindow {
    fn drop(&mut self) {
        // SAFETY: the reference `ANativeWindow_fromSurface` gave, given back once.
        unsafe { ANativeWindow_release(self.0.as_ptr()) };
    }
}
