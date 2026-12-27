//! `android.text.Spannable`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

use crate::android::text::Spanned;
use crate::java::lang::CharSequence;

/// `public interface android.text.Spannable`: one whose marks can be set.
#[repr(transparent)]
pub struct Spannable(Object);

// SAFETY: generated from `android/text/Spannable.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Spannable {
    const NAME: &'static str = "android/text/Spannable";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Spannable::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interfaces `Spanned` and `CharSequence`.
unsafe impl Is<Spannable> for Spannable {}
// SAFETY: as above.
unsafe impl Is<Spanned> for Spannable {}
// SAFETY: as above.
unsafe impl Is<CharSequence> for Spannable {}

impl Deref for Spannable {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Spannable {
    /// This `Spannable` as the interface `android.text.Spanned` it implements.
    pub fn as_spanned(&self) -> &Spanned {
        oxidroid_jni::up(self)
    }

    /// This `Spannable` as the interface `java.lang.CharSequence` it implements.
    pub fn as_char_sequence(&self) -> &CharSequence {
        oxidroid_jni::up(self)
    }

    /// `void setSpan(Object what, int start, int end, int flags)`.
    pub fn set_span<'l>(
        &self,
        env: &mut Env<'l>,
        what: Option<&Object>,
        start: i32,
        end: i32,
        flags: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setSpan");
        env.call::<Spannable, _, _>(self, &M, (what, start, end, flags))
    }
}
