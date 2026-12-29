//! `android.app.AlertDialog.Builder`, and `android.content.DialogInterface` (a type identity only).

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, Local, Method, Object};

use crate::android::app::AlertDialog;
use crate::android::content::{Context, DialogInterfaceOnClickListener};
use crate::android::view::View;
use crate::java::lang::CharSequence;

/// `public static class android.app.AlertDialog.Builder`: makes an `AlertDialog` from its parts. A
/// button without a listener only closes it.
#[repr(transparent)]
pub struct AlertDialogBuilder(Object);

// SAFETY: generated from `android/app/AlertDialog$Builder.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for AlertDialogBuilder {
    const NAME: &'static str = "android/app/AlertDialog$Builder";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(AlertDialogBuilder::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<AlertDialogBuilder> for AlertDialogBuilder {}

impl Deref for AlertDialogBuilder {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl AlertDialogBuilder {
    /// `public AlertDialog.Builder(android.content.Context context)`.
    pub fn new<'l>(
        env: &mut Env<'l>,
        context: Option<&Context>,
    ) -> Result<Local<'l, AlertDialogBuilder>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<AlertDialogBuilder, _>(&M, (context,))
    }

    /// `public android.app.AlertDialog.Builder setTitle(CharSequence title)`.
    pub fn set_title<'l>(
        &self,
        env: &mut Env<'l>,
        title: Option<&CharSequence>,
    ) -> Result<Option<Local<'l, AlertDialogBuilder>>, Error<'l>> {
        static M: Method = Method::new("setTitle");
        env.call::<AlertDialogBuilder, _, _>(self, &M, (title,))
    }

    /// `public android.app.AlertDialog.Builder setMessage(CharSequence message)`.
    pub fn set_message<'l>(
        &self,
        env: &mut Env<'l>,
        message: Option<&CharSequence>,
    ) -> Result<Option<Local<'l, AlertDialogBuilder>>, Error<'l>> {
        static M: Method = Method::new("setMessage");
        env.call::<AlertDialogBuilder, _, _>(self, &M, (message,))
    }

    /// `public android.app.AlertDialog.Builder setView(android.view.View view)`.
    pub fn set_view<'l>(
        &self,
        env: &mut Env<'l>,
        view: Option<&View>,
    ) -> Result<Option<Local<'l, AlertDialogBuilder>>, Error<'l>> {
        static M: Method = Method::new("setView");
        env.call::<AlertDialogBuilder, _, _>(self, &M, (view,))
    }

    /// `public android.app.AlertDialog.Builder setPositiveButton(CharSequence text,
    /// android.content.DialogInterface.OnClickListener listener)`.
    pub fn set_positive_button<'l>(
        &self,
        env: &mut Env<'l>,
        text: Option<&CharSequence>,
        listener: Option<&DialogInterfaceOnClickListener>,
    ) -> Result<Option<Local<'l, AlertDialogBuilder>>, Error<'l>> {
        static M: Method = Method::new("setPositiveButton");
        env.call::<AlertDialogBuilder, _, _>(self, &M, (text, listener))
    }

    /// `public android.app.AlertDialog.Builder setNegativeButton(CharSequence text,
    /// android.content.DialogInterface.OnClickListener listener)`.
    pub fn set_negative_button<'l>(
        &self,
        env: &mut Env<'l>,
        text: Option<&CharSequence>,
        listener: Option<&DialogInterfaceOnClickListener>,
    ) -> Result<Option<Local<'l, AlertDialogBuilder>>, Error<'l>> {
        static M: Method = Method::new("setNegativeButton");
        env.call::<AlertDialogBuilder, _, _>(self, &M, (text, listener))
    }

    /// `public android.app.AlertDialog.Builder setCancelable(boolean cancelable)`.
    pub fn set_cancelable<'l>(
        &self,
        env: &mut Env<'l>,
        cancelable: bool,
    ) -> Result<Option<Local<'l, AlertDialogBuilder>>, Error<'l>> {
        static M: Method = Method::new("setCancelable");
        env.call::<AlertDialogBuilder, _, _>(self, &M, (cancelable,))
    }

    /// `public android.app.AlertDialog create()`.
    pub fn create<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, AlertDialog>>, Error<'l>> {
        static M: Method = Method::new("create");
        env.call::<AlertDialogBuilder, _, _>(self, &M, ())
    }
}

/// `public interface android.content.DialogInterface`: a dialog, as its listeners are given it.
#[repr(transparent)]
pub struct DialogInterface(Object);

// SAFETY: generated from `android/content/DialogInterface.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for DialogInterface {
    const NAME: &'static str = "android/content/DialogInterface";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(DialogInterface::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<DialogInterface> for DialogInterface {}

impl Deref for DialogInterface {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}
