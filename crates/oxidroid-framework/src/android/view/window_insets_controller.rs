//! `android.view.WindowInsetsController`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

/// `public interface android.view.WindowInsetsController`: what an app says of the system's bars
/// over its window; here only whether what is behind them is light, so that what is written on them
/// is dark.
#[repr(transparent)]
pub struct WindowInsetsController(Object);

// SAFETY: generated from `android/view/WindowInsetsController.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for WindowInsetsController {
    const NAME: &'static str = "android/view/WindowInsetsController";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(WindowInsetsController::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<WindowInsetsController> for WindowInsetsController {}

impl Deref for WindowInsetsController {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl WindowInsetsController {
    /// `public static final int APPEARANCE_LIGHT_STATUS_BARS = 8`.
    pub const APPEARANCE_LIGHT_STATUS_BARS: i32 = 8;
    /// `public static final int APPEARANCE_LIGHT_NAVIGATION_BARS = 16`.
    pub const APPEARANCE_LIGHT_NAVIGATION_BARS: i32 = 16;

    /// `void setSystemBarsAppearance(int appearance, int mask)`.
    pub fn set_system_bars_appearance<'l>(
        &self,
        env: &mut Env<'l>,
        appearance: i32,
        mask: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setSystemBarsAppearance");
        env.call::<WindowInsetsController, _, _>(self, &M, (appearance, mask))
    }

    /// `void show(int types)`: with `WindowInsets.Type.ime()` the keyboard comes, for the view that
    /// has the focus.
    pub fn show<'l>(&self, env: &mut Env<'l>, types: i32) -> Result<(), Error<'l>> {
        static M: Method = Method::new("show");
        env.call::<WindowInsetsController, _, _>(self, &M, (types,))
    }

    /// `void hide(int types)`.
    pub fn hide<'l>(&self, env: &mut Env<'l>, types: i32) -> Result<(), Error<'l>> {
        static M: Method = Method::new("hide");
        env.call::<WindowInsetsController, _, _>(self, &M, (types,))
    }
}
