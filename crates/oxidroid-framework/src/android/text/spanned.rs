//! `android.text.Spanned`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is, Object};

use crate::java::lang::CharSequence;

/// `public interface android.text.Spanned`: a text with marks on parts of it: what is chosen, what
/// a keyboard still composes, who watches it.
#[repr(transparent)]
pub struct Spanned(Object);

// SAFETY: generated from `android/text/Spanned.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Spanned {
    const NAME: &'static str = "android/text/Spanned";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Spanned::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `CharSequence`.
unsafe impl Is<Spanned> for Spanned {}
// SAFETY: as above.
unsafe impl Is<CharSequence> for Spanned {}

impl Deref for Spanned {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Spanned {
    /// `public static final int SPAN_INCLUSIVE_INCLUSIVE = 18`.
    pub const SPAN_INCLUSIVE_INCLUSIVE: i32 = 18;

    /// This `Spanned` as the interface `java.lang.CharSequence` it implements.
    pub fn as_char_sequence(&self) -> &CharSequence {
        oxidroid_jni::up(self)
    }
}
