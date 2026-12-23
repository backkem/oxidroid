//! `android.R.drawable`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is, Object};

/// `public static final class android.R.drawable`: the framework's own pictures, by resource id.
#[repr(transparent)]
pub struct RDrawable(Object);

// SAFETY: generated from `android/R$drawable.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for RDrawable {
    const NAME: &'static str = "android/R$drawable";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(RDrawable::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<RDrawable> for RDrawable {}

impl Deref for RDrawable {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl RDrawable {
    /// `public static final int stat_sys_upload = 17301640`.
    pub const STAT_SYS_UPLOAD: i32 = 17301640;
}
