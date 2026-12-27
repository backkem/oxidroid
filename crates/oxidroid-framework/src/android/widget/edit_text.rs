//! `android.widget.EditText`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, Local, Method};

use crate::android::content::Context;
use crate::android::view::View;
use crate::android::widget::TextView;

/// `public class android.widget.EditText`: a field for text, with the phone's keyboard.
#[repr(transparent)]
pub struct EditText(TextView);

// SAFETY: generated from `android/widget/EditText.class`: `#[repr(transparent)]` over `TextView`,
// its superclass; its own cell.
unsafe impl Class for EditText {
    const NAME: &'static str = "android/widget/EditText";
    type Super = TextView;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(EditText::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its bound ancestors `TextView` and `View`.
unsafe impl Is<EditText> for EditText {}
// SAFETY: as above.
unsafe impl Is<TextView> for EditText {}
// SAFETY: as above.
unsafe impl Is<View> for EditText {}

impl Deref for EditText {
    type Target = TextView;
    fn deref(&self) -> &TextView {
        &self.0
    }
}

impl EditText {
    /// `public EditText(android.content.Context context)`.
    pub fn new<'l>(
        env: &mut Env<'l>,
        context: Option<&Context>,
    ) -> Result<Local<'l, EditText>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<EditText, _>(&M, (context,))
    }

    /// `public void selectAll()`.
    pub fn select_all<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("selectAll");
        env.call::<EditText, _, _>(self, &M, ())
    }

    /// `public void setSelection(int start, int stop)`.
    pub fn set_selection<'l>(
        &self,
        env: &mut Env<'l>,
        start: i32,
        stop: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setSelection");
        env.call::<EditText, _, _>(self, &M, (start, stop))
    }
}
