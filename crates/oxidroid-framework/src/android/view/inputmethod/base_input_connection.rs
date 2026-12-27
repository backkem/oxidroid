//! `android.view.inputmethod.BaseInputConnection`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

use crate::android::text::Spannable;

/// `public class android.view.inputmethod.BaseInputConnection`: how a keyboard changes a text; here
/// only where the part is that it still composes, -1 if there is none.
#[repr(transparent)]
pub struct BaseInputConnection(Object);

// SAFETY: generated from `android/view/inputmethod/BaseInputConnection.class`:
// `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for BaseInputConnection {
    const NAME: &'static str = "android/view/inputmethod/BaseInputConnection";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(BaseInputConnection::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<BaseInputConnection> for BaseInputConnection {}

impl Deref for BaseInputConnection {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl BaseInputConnection {
    /// `public static int getComposingSpanStart(@NonNull android.text.Spannable text)`.
    pub fn get_composing_span_start<'l>(
        env: &mut Env<'l>,
        text: &Spannable,
    ) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getComposingSpanStart");
        env.call_static::<BaseInputConnection, _, _>(&M, (text,))
    }

    /// `public static int getComposingSpanEnd(@NonNull android.text.Spannable text)`.
    pub fn get_composing_span_end<'l>(
        env: &mut Env<'l>,
        text: &Spannable,
    ) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getComposingSpanEnd");
        env.call_static::<BaseInputConnection, _, _>(&M, (text,))
    }
}
