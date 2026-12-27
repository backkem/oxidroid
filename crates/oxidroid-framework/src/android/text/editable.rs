//! `android.text.Editable`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::text::{Spannable, Spanned};
use crate::java::lang::CharSequence;

/// `public interface android.text.Editable`: one that can be changed: what stands in an `EditText`.
#[repr(transparent)]
pub struct Editable(Object);

// SAFETY: generated from `android/text/Editable.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Editable {
    const NAME: &'static str = "android/text/Editable";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Editable::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interfaces `Spannable`, `Spanned` and `CharSequence`
// (its other interfaces have no bindings).
unsafe impl Is<Editable> for Editable {}
// SAFETY: as above.
unsafe impl Is<Spannable> for Editable {}
// SAFETY: as above.
unsafe impl Is<Spanned> for Editable {}
// SAFETY: as above.
unsafe impl Is<CharSequence> for Editable {}

impl Deref for Editable {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Editable {
    /// This `Editable` as the interface `android.text.Spannable` it implements.
    pub fn as_spannable(&self) -> &Spannable {
        oxidroid_jni::up(self)
    }

    /// This `Editable` as the interface `android.text.Spanned` it implements.
    pub fn as_spanned(&self) -> &Spanned {
        oxidroid_jni::up(self)
    }

    /// This `Editable` as the interface `java.lang.CharSequence` it implements.
    pub fn as_char_sequence(&self) -> &CharSequence {
        oxidroid_jni::up(self)
    }

    /// `android.text.Editable replace(int st, int en, CharSequence text)`.
    pub fn replace<'l>(
        &self,
        env: &mut Env<'l>,
        st: i32,
        en: i32,
        text: Option<&CharSequence>,
    ) -> Result<Option<Local<'l, Editable>>, Error<'l>> {
        static M: Method = Method::new("replace");
        env.call::<Editable, _, _>(self, &M, (st, en, text))
    }
}
