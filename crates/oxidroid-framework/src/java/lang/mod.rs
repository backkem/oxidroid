//! Java package `java.lang`.

mod boolean;
mod runnable;

pub use boolean::{Boolean, CharSequence, Void};
pub use runnable::{Runnable, RunnableImpl, RunnableRust};
