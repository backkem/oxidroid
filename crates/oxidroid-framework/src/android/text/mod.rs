//! Java package `android.text`.

mod editable;
mod input_type;
mod span_watcher;
mod spannable;
mod spanned;
mod text_watcher;

pub use editable::Editable;
pub use input_type::InputType;
pub use span_watcher::{SpanWatcher, SpanWatcherImpl, SpanWatcherRust};
pub use spannable::Spannable;
pub use spanned::Spanned;
pub use text_watcher::{TextWatcher, TextWatcherImpl, TextWatcherRust};
