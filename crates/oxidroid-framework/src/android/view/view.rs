//! `android.view.View`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::view::{ViewOnApplyWindowInsetsListener, WindowInsets};

/// `public class android.view.View`: a rectangle of the window that draws and is told of input;
/// here only for the window insets, asked of the decor view.
#[repr(transparent)]
pub struct View(Object);

// SAFETY: generated from `android/view/View.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for View {
    const NAME: &'static str = "android/view/View";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(View::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<View> for View {}

impl Deref for View {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl View {
    /// `public android.view.WindowInsets getRootWindowInsets()`.
    pub fn get_root_window_insets<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, WindowInsets>>, Error<'l>> {
        static M: Method = Method::new("getRootWindowInsets");
        env.call::<View, _, _>(self, &M, ())
    }

    /// `public void setOnApplyWindowInsetsListener(android.view.View.OnApplyWindowInsetsListener
    /// listener)`.
    pub fn set_on_apply_window_insets_listener<'l>(
        &self,
        env: &mut Env<'l>,
        listener: Option<&ViewOnApplyWindowInsetsListener>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setOnApplyWindowInsetsListener");
        env.call::<View, _, _>(self, &M, (listener,))
    }

    /// `public android.view.WindowInsets onApplyWindowInsets(android.view.WindowInsets insets)`.
    pub fn on_apply_window_insets<'l>(
        &self,
        env: &mut Env<'l>,
        insets: Option<&WindowInsets>,
    ) -> Result<Option<Local<'l, WindowInsets>>, Error<'l>> {
        static M: Method = Method::new("onApplyWindowInsets");
        env.call::<View, _, _>(self, &M, (insets,))
    }

    /// `public void requestApplyInsets()`.
    pub fn request_apply_insets<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("requestApplyInsets");
        env.call::<View, _, _>(self, &M, ())
    }

    /// `public boolean performHapticFeedback(int feedbackConstant)`: a tick under the finger, when
    /// the system's setting is on; needs no permission.
    pub fn perform_haptic_feedback<'l>(
        &self,
        env: &mut Env<'l>,
        feedback_constant: i32,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("performHapticFeedback");
        env.call::<View, _, _>(self, &M, (feedback_constant,))
    }
}
