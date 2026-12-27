//! `android.view.WindowInsets.Type`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

/// `public static final class android.view.WindowInsets.Type`: the kinds of insets, as bits to be
/// or-ed into a `getInsets` mask; static methods only.
#[repr(transparent)]
pub struct WindowInsetsType(Object);

// SAFETY: generated from `android/view/WindowInsets$Type.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for WindowInsetsType {
    const NAME: &'static str = "android/view/WindowInsets$Type";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(WindowInsetsType::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<WindowInsetsType> for WindowInsetsType {}

impl Deref for WindowInsetsType {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl WindowInsetsType {
    /// `public static int statusBars()`.
    pub fn status_bars<'l>(env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("statusBars");
        env.call_static::<WindowInsetsType, _, _>(&M, ())
    }

    /// `public static int navigationBars()`.
    pub fn navigation_bars<'l>(env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("navigationBars");
        env.call_static::<WindowInsetsType, _, _>(&M, ())
    }

    /// `public static int systemBars()`.
    pub fn system_bars<'l>(env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("systemBars");
        env.call_static::<WindowInsetsType, _, _>(&M, ())
    }

    /// `public static int displayCutout()`.
    pub fn display_cutout<'l>(env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("displayCutout");
        env.call_static::<WindowInsetsType, _, _>(&M, ())
    }

    /// `public static int ime()`: the keyboard on the screen.
    pub fn ime<'l>(env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("ime");
        env.call_static::<WindowInsetsType, _, _>(&M, ())
    }
}
