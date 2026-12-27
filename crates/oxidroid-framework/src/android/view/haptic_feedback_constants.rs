//! `android.view.HapticFeedbackConstants`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is, Object};

/// `public class android.view.HapticFeedbackConstants`: the ticks `View.performHapticFeedback`
/// knows; constants only.
#[repr(transparent)]
pub struct HapticFeedbackConstants(Object);

// SAFETY: generated from `android/view/HapticFeedbackConstants.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for HapticFeedbackConstants {
    const NAME: &'static str = "android/view/HapticFeedbackConstants";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(HapticFeedbackConstants::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<HapticFeedbackConstants> for HapticFeedbackConstants {}

impl Deref for HapticFeedbackConstants {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl HapticFeedbackConstants {
    /// `public static final int VIRTUAL_KEY = 1`.
    pub const VIRTUAL_KEY: i32 = 1;
    /// `public static final int VIRTUAL_KEY_RELEASE = 8`.
    pub const VIRTUAL_KEY_RELEASE: i32 = 8;
    /// `public static final int LONG_PRESS = 0`.
    pub const LONG_PRESS: i32 = 0;
}
