//! Android's keyboards for an app that draws its own text.
//!
//! A keyboard of Android's does not send keys: it asks a text field what stands in it, composes a word there, corrects
//! the last one, guesses the next, and changes the field. An app that draws its text itself has no such field. This is
//! one, a real `EditText` of Android's, laid where the app draws its own and never seen, since the app's window shows
//! what the app draws and no view's picture. All that Android has for a field therefore works as in any app: every
//! keyboard, a voice, a real keyboard, a password manager's keys.
//!
//! ```ignore
//! let typing = Typing::new(env, &activity, |heard| { /* on the main thread: keep it, wake the app */ })?;
//! typing.write(env, &activity, &field, "what stands there", 17..17)?;     // the keyboard comes
//! ```
//!
//! - **On the main thread**, all of it, as every view.
//! - **What a keyboard does is told as what stands there after it** ([`Heard::Stands`]): a keyboard makes a change in many
//!   small steps, and those of one turn of the main thread are told as one.
//! - **What the app sets is not told back.** It may set the text at any time; a keyboard then begins its word anew, so it is best
//!   set only when it is another.
//! - **How much of the window the keyboard covers** is told by [`Heard::Covers`], as soon as it begins to come or go. The manifest's
//!   app must be of API 30 or later, whose window reaches under the keyboard.
//! - **A long press is the app's to see**, since no finger finds the field: told of one that came down on the text (`Typing::pressed`),
//!   it has Android's own bubble come beside the caret, with Cut, Copy, Paste and Select all, whose words and look are the phone's. What
//!   comes of it is told as what a keyboard does.
//! - **Places in the text are counted in UTF-16 code units**, as Java does.

#![forbid(unsafe_code)]

use std::ops::Range;

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod bubble;
#[cfg(target_os = "android")]
mod typing;

#[cfg(target_os = "android")]
pub use typing::{Typing, copy};

/// Where text is written, but for the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// What it is for, for who cannot see it.
    pub label: String,
    /// Where its caret is drawn, in the window's pixels: its left, top, right and bottom.
    pub caret: [i32; 4],
    /// What is written there.
    pub kind: Kind,
    /// What the keyboard's Enter is called.
    pub enter: Enter,
    /// Enter begins a new line.
    pub lines: bool,
    /// Nothing of it is shown by the keyboard, or learned.
    pub secret: bool,
    /// Words are put right, and sentences begun with a capital.
    pub corrected: bool,
}

/// What is written, by which a keyboard has its keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Anything.
    Text,
    /// Digits and a sign for the parts of one.
    Decimal,
    /// Digits.
    Digits,
    /// A telephone's number.
    Phone,
    /// A mail address.
    Email,
    /// A web address.
    Url,
}

/// What the keyboard's Enter is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Enter {
    Plain,
    Done,
    Go,
    Next,
    Previous,
    Search,
    Send,
}

/// What stands in a field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stands {
    /// All of it.
    pub text: String,
    /// What is chosen, or where the caret is.
    pub selected: Range<u32>,
    /// What the keyboard may still change of itself.
    pub composing: Option<Range<u32>>,
}

/// What is told of a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// The keyboard, or the person, made this of it.
    Stands(Stands),
    /// Enter was pressed, in one without lines.
    Entered,
    /// The keyboard was put away by the person.
    Left,
    /// It covers so many pixels of the window, from below.
    Covers(u32),
}
