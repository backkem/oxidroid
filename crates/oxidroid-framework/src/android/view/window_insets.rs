//! `android.view.WindowInsets`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::graphics::Insets;

/// `public final class android.view.WindowInsets`: the parts of the window that the system bars,
/// the display cutout and the keyboard cover, as Android tells a view of them.
#[repr(transparent)]
pub struct WindowInsets(Object);

// SAFETY: generated from `android/view/WindowInsets.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for WindowInsets {
    const NAME: &'static str = "android/view/WindowInsets";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(WindowInsets::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<WindowInsets> for WindowInsets {}

impl Deref for WindowInsets {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl WindowInsets {
    /// `public @NonNull android.graphics.Insets getInsets(int typeMask)`.
    pub fn get_insets<'l>(
        &self,
        env: &mut Env<'l>,
        type_mask: i32,
    ) -> Result<Local<'l, Insets>, Error<'l>> {
        static M: Method = Method::new("getInsets");
        env.call::<WindowInsets, _, _>(self, &M, (type_mask,))
    }

    /// `public boolean isVisible(int typeMask)`.
    pub fn is_visible<'l>(&self, env: &mut Env<'l>, type_mask: i32) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("isVisible");
        env.call::<WindowInsets, _, _>(self, &M, (type_mask,))
    }
}
