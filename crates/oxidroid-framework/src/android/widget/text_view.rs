//! `android.widget.TextView`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method};

use crate::android::view::View;
use crate::java::lang::CharSequence;

/// `public class android.widget.TextView`: text in a window; here what an `EditText` is.
#[repr(transparent)]
pub struct TextView(View);

// SAFETY: generated from `android/widget/TextView.class`: `#[repr(transparent)]` over `View`, its
// superclass; its own cell.
unsafe impl Class for TextView {
    const NAME: &'static str = "android/widget/TextView";
    type Super = View;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(TextView::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its bound ancestor `View` (`OnPreDrawListener` has no
// bindings).
unsafe impl Is<TextView> for TextView {}
// SAFETY: as above.
unsafe impl Is<View> for TextView {}

impl Deref for TextView {
    type Target = View;
    fn deref(&self) -> &View {
        &self.0
    }
}

impl TextView {
    /// `public final void setText(CharSequence text)`.
    pub fn set_text<'l>(
        &self,
        env: &mut Env<'l>,
        text: Option<&CharSequence>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setText");
        env.call::<TextView, _, _>(self, &M, (text,))
    }

    /// `public CharSequence getText()`.
    pub fn get_text<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, CharSequence>>, Error<'l>> {
        static M: Method = Method::new("getText");
        env.call::<TextView, _, _>(self, &M, ())
    }

    /// `public final void setHint(CharSequence hint)`.
    pub fn set_hint<'l>(
        &self,
        env: &mut Env<'l>,
        hint: Option<&CharSequence>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setHint");
        env.call::<TextView, _, _>(self, &M, (hint,))
    }

    /// `public void setSingleLine()`.
    pub fn set_single_line<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setSingleLine");
        env.call::<TextView, _, _>(self, &M, ())
    }
}
