//! `android.widget.TextView`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method};

use crate::android::text::TextWatcher;
use crate::android::view::View;
use crate::android::widget::TextViewOnEditorActionListener;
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

    /// `public void setInputType(int type)`: what is written in it (`android.text.InputType`), by
    /// which a keyboard chooses its keys and what it does by itself.
    pub fn set_input_type<'l>(&self, env: &mut Env<'l>, type_: i32) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setInputType");
        env.call::<TextView, _, _>(self, &M, (type_,))
    }

    /// `public void setImeOptions(int imeOptions)`: what the keyboard's Enter is, and how it shows
    /// itself (`android.view.inputmethod.EditorInfo`).
    pub fn set_ime_options<'l>(
        &self,
        env: &mut Env<'l>,
        ime_options: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setImeOptions");
        env.call::<TextView, _, _>(self, &M, (ime_options,))
    }

    /// `public void setOnEditorActionListener(android.widget.TextView.OnEditorActionListener l)`.
    pub fn set_on_editor_action_listener<'l>(
        &self,
        env: &mut Env<'l>,
        l: Option<&TextViewOnEditorActionListener>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setOnEditorActionListener");
        env.call::<TextView, _, _>(self, &M, (l,))
    }

    /// `public void addTextChangedListener(android.text.TextWatcher watcher)`.
    pub fn add_text_changed_listener<'l>(
        &self,
        env: &mut Env<'l>,
        watcher: Option<&TextWatcher>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("addTextChangedListener");
        env.call::<TextView, _, _>(self, &M, (watcher,))
    }

    /// `public int getSelectionStart()`.
    pub fn get_selection_start<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getSelectionStart");
        env.call::<TextView, _, _>(self, &M, ())
    }

    /// `public int getSelectionEnd()`.
    pub fn get_selection_end<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getSelectionEnd");
        env.call::<TextView, _, _>(self, &M, ())
    }

    /// `public boolean onTextContextMenuItem(int id)`: does what an item of Android's own menu for
    /// text does, by the item's id (`android.R.id.cut`, `copy`, `pasteAsPlainText`, `selectAll`).
    pub fn on_text_context_menu_item<'l>(
        &self,
        env: &mut Env<'l>,
        id: i32,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("onTextContextMenuItem");
        env.call::<TextView, _, _>(self, &M, (id,))
    }
}
