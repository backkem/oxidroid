//! `android.view.Display`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

/// `public final class android.view.Display`.
#[repr(transparent)]
pub struct Display(Object);

// SAFETY: generated from `android/view/Display.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Display {
    const NAME: &'static str = "android/view/Display";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Display::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Display> for Display {}

impl Deref for Display {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Display {
    /// `public float getRefreshRate()`: how many pictures a second the app is given now, which may
    /// be fewer than the display shows. The rates it has are in its `toString` alone:
    /// `getSupportedModes` answers an array, which is not bound.
    pub fn get_refresh_rate<'l>(&self, env: &mut Env<'l>) -> Result<f32, Error<'l>> {
        static M: Method = Method::new("getRefreshRate");
        env.call::<Display, _, _>(self, &M, ())
    }
}
