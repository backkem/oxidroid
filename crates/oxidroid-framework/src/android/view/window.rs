//! `android.view.Window`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::view::{AttachedSurfaceControl, View, WindowInsetsController};

/// `public abstract class android.view.Window`: the activity's window, whose decor view is the top
/// of its views; abstract (Android's own subclass, `PhoneWindow`, is hidden).
#[repr(transparent)]
pub struct Window(Object);

// SAFETY: generated from `android/view/Window.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Window {
    const NAME: &'static str = "android/view/Window";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Window::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Window> for Window {}

impl Deref for Window {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Window {
    /// `public abstract @NonNull android.view.View getDecorView()`.
    pub fn get_decor_view<'l>(&self, env: &mut Env<'l>) -> Result<Local<'l, View>, Error<'l>> {
        static M: Method = Method::new("getDecorView");
        env.call::<Window, _, _>(self, &M, ())
    }

    /// `public @Nullable android.view.WindowInsetsController getInsetsController()`.
    pub fn get_insets_controller<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, WindowInsetsController>>, Error<'l>> {
        static M: Method = Method::new("getInsetsController");
        env.call::<Window, _, _>(self, &M, ())
    }

    /// `public @Nullable android.view.AttachedSurfaceControl getRootSurfaceControl()`: the window
    /// as Android puts it on the screen: where a surface of the app's own can hang. None while the
    /// window is not there.
    pub fn get_root_surface_control<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, AttachedSurfaceControl>>, Error<'l>> {
        static M: Method = Method::new("getRootSurfaceControl");
        env.call::<Window, _, _>(self, &M, ())
    }
}
