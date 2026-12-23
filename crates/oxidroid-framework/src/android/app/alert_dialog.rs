//! `android.app.AlertDialog`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

use crate::android::app::DialogInterface;

/// `public class android.app.AlertDialog`: a small window over the activity that asks one thing, in
/// the phone's own look.
#[repr(transparent)]
pub struct AlertDialog(Object);

// SAFETY: generated from `android/app/AlertDialog.class`: `#[repr(transparent)]` over `Object`, its
// nearest bound superclass; its own cell.
unsafe impl Class for AlertDialog {
    const NAME: &'static str = "android/app/AlertDialog";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(AlertDialog::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `DialogInterface`.
unsafe impl Is<AlertDialog> for AlertDialog {}
// SAFETY: as above.
unsafe impl Is<DialogInterface> for AlertDialog {}

impl Deref for AlertDialog {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl AlertDialog {
    /// This `AlertDialog` as the interface `android.content.DialogInterface` it implements.
    pub fn as_dialog_interface(&self) -> &DialogInterface {
        oxidroid_jni::up(self)
    }

    /// `public void show()`.
    pub fn show<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("show");
        env.call::<AlertDialog, _, _>(self, &M, ())
    }
}
