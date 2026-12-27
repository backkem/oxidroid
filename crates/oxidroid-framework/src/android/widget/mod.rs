//! Java package `android.widget`.

mod edit_text;
mod text_view;
mod text_view_on_editor_action_listener;

pub use edit_text::EditText;
pub use text_view::TextView;
pub use text_view_on_editor_action_listener::{
    TextViewOnEditorActionListener, TextViewOnEditorActionListenerImpl,
    TextViewOnEditorActionListenerRust,
};
