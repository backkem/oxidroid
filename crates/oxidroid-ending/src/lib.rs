//! How an app last ended, for a user who has no debugger: a panic kept in a file before the
//! process is gone, and at the next start what Android itself says of how the app's processes
//! ended, with the stacks of a native fault. An app that finds it stood still says so too
//! ([`stood_still`], [`went_on`]), and what its run is like ([`says`]). It makes a line for the screen and a text to be sent;
//! showing the one and sending the other are the app's, and nothing leaves the phone by itself.
//!
//! An app calls [`keep`] once its directory is known, and `last` (on Android) on a thread that has
//! a way into Java. Each ending is told once. Android keeps the endings of a package across an
//! update, so a version that has this tells also how the versions before it ended.
//!
//! Pure but for `ask.rs`, which asks Android: the rest runs, and is tested, anywhere. On a system that tells an app nothing
//! of its endings, an iPhone's, [`keep`] and [`tell`] without any are enough for the panics.

#[cfg(target_os = "android")]
mod ask;
mod end;
mod kept;
mod proto;
mod tombstone;
mod trace;

use std::path::Path;

#[cfg(target_os = "android")]
pub use ask::last;
pub use end::{End, Reason};
pub use kept::{Build, keep, says, stood_still, went_on};
pub use tombstone::tombstone;

/// The file that says up to when the endings were told.
const TOLD: &str = "ending-told.txt";
/// How much of one ending's stacks goes into the text: a share sheet takes no more than a few
/// hundred kilobytes.
const TRACE: usize = 16 * 1024;

/// What to tell the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Last {
    /// One line for the screen.
    pub line: String,
    /// All of it, to be sent.
    pub text: String,
}

/// Of the endings Android knows (`ends`, the latest first) and what earlier runs kept in `dir`, what
/// was not told yet; and marks it as told. None when the app has neither ended badly nor stood still
/// since.
///
/// `facts` are lines about the phone and the app, for the text's head.
pub fn tell(dir: &Path, build: Build, facts: &[String], ends: &[End]) -> Option<Last> {
    let told: u64 = std::fs::read_to_string(dir.join(TOLD))
        .ok()
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0);
    let new: Vec<&End> = ends.iter().filter(|e| e.at_ms > told).collect();
    if let Some(latest) = new.iter().map(|e| e.at_ms).max() {
        // Not written: it is told again at the next start, which is no harm.
        let _ = std::fs::write(dir.join(TOLD), latest.to_string());
    }
    let panic = kept::take(dir, kept::PANIC);
    let stood = kept::take(dir, kept::STOOD);
    let bad: Vec<&&End> = new.iter().filter(|e| e.bad()).collect();
    let line = match (bad.as_slice(), &panic) {
        ([], None) => match stood.as_ref().map(|s| kept::times(s)) {
            None => return None,
            Some(..=1) => format!("{} stood still last time.", build.name),
            Some(n) => format!("{} stood still {n} times last time.", build.name),
        },
        ([], Some(_)) => format!("{} stopped last time: a panic.", build.name),
        ([one], _) => format!("{} stopped by itself: {}.", build.name, one.why()),
        ([one, ..], _) => format!(
            "{} stopped by itself {} times, last: {}.",
            build.name,
            bad.len(),
            one.why()
        ),
    };
    let mut text = format!("{line}\nTold by {build}\n");
    for fact in facts {
        text.push_str(fact);
        text.push('\n');
    }
    if let Some(said) = kept::take(dir, kept::SAID) {
        text.push_str(&format!("The run before said: {}\n", said.trim_end()));
    }
    if let Some(panic) = panic {
        text.push_str("\nThe panic it kept:\n");
        text.push_str(panic.trim_end());
        text.push('\n');
    }
    if let Some(stood) = stood {
        text.push_str("\nIt stood still:\n");
        text.push_str(stood.trim_end());
        text.push('\n');
    }
    if !new.is_empty() {
        text.push_str("\nHow it ended, the latest first:\n");
    }
    for end in &new {
        text.push_str(&end.line());
        text.push('\n');
        if end.bad() {
            text.push_str(&end.stacks(TRACE));
        }
    }
    Some(Last { line, text })
}
