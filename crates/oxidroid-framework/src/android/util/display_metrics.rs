//! `android.util.DisplayMetrics`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is, Object};

/// `public class android.util.DisplayMetrics`: the display's pixels to an inch, and how large the
/// user has the letters: what `TypedValue` reckons by.
#[repr(transparent)]
pub struct DisplayMetrics(Object);

// SAFETY: generated from `android/util/DisplayMetrics.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for DisplayMetrics {
    const NAME: &'static str = "android/util/DisplayMetrics";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(DisplayMetrics::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<DisplayMetrics> for DisplayMetrics {}

impl Deref for DisplayMetrics {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}
