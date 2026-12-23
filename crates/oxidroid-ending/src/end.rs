//! An ending as Android tells it (`android.app.ApplicationExitInfo`), and its words.

use std::fmt;

use crate::{tombstone, trace};

/// Why a process ended, by `ApplicationExitInfo`'s numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Reason {
    /// It ended itself.
    ExitSelf,
    /// A signal ended it.
    Signaled,
    /// Android needed its memory.
    LowMemory,
    /// A Java exception nobody caught.
    Crash,
    /// A native fault, or an abort: a panic of Rust's is one.
    NativeCrash,
    /// It did not answer.
    NotResponding,
    /// It did not come up.
    Initialization,
    /// It used too much of something.
    Excessive,
    /// It went past the memory Android allows an app.
    MemoryLimit,
    /// Another, by its number: the user closed it, an update, and the like.
    Other(i32),
}

impl From<i32> for Reason {
    fn from(n: i32) -> Reason {
        match n {
            1 => Reason::ExitSelf,
            2 => Reason::Signaled,
            3 => Reason::LowMemory,
            4 => Reason::Crash,
            5 => Reason::NativeCrash,
            6 => Reason::NotResponding,
            7 => Reason::Initialization,
            9 => Reason::Excessive,
            17 => Reason::MemoryLimit,
            n => Reason::Other(n),
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Reason::ExitSelf => "it ended itself",
            Reason::Signaled => "a signal ended it",
            Reason::LowMemory => "Android needed its memory",
            Reason::Crash => "a Java exception",
            Reason::NativeCrash => "a native fault or a panic",
            Reason::NotResponding => "it did not answer",
            Reason::Initialization => "it did not come up",
            Reason::Excessive => "it used too much",
            Reason::MemoryLimit => "it went past its memory limit",
            Reason::Other(10) => "closed by its user",
            Reason::Other(11) => "its user was stopped",
            Reason::Other(16) => "it was updated",
            Reason::Other(n) => return write!(f, "reason {n}"),
        })
    }
}

/// How one process of the app ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct End {
    /// Why.
    pub reason: Reason,
    /// What it exited with, or the signal that ended it.
    pub status: i32,
    /// How much Android thought of it then: 100 is in front of the user, 125 a service the user
    /// sees, more is less.
    pub importance: i32,
    /// When, in ms since 1970.
    pub at_ms: u64,
    /// Its process.
    pub pid: i32,
    /// Android's own words.
    pub description: String,
    /// The stacks, as Android keeps them: text for a process that did not answer, a tombstone's
    /// bytes for a native fault; empty when there are none.
    pub trace: Vec<u8>,
}

impl End {
    /// Whether a user would call it a crash. What Android ends to make room, or by a signal, is
    /// one only while the app was in use.
    pub fn bad(&self) -> bool {
        let in_use = self.importance <= 125;
        match self.reason {
            Reason::Crash
            | Reason::NativeCrash
            | Reason::NotResponding
            | Reason::Initialization
            | Reason::Excessive
            | Reason::MemoryLimit => true,
            Reason::ExitSelf => self.status != 0,
            Reason::Signaled | Reason::LowMemory => in_use,
            // UNKNOWN and ANOMALY.
            Reason::Other(n) => in_use && matches!(n, 0 | 18),
        }
    }

    /// Why, in a few words; of a native fault what it said of itself, if it did.
    pub fn why(&self) -> String {
        if self.reason == Reason::NativeCrash
            && let Some(said) = tombstone::said(&self.trace)
        {
            return said;
        }
        self.reason.to_string()
    }

    /// It in a line: when, why, and Android's words.
    pub fn line(&self) -> String {
        let words = if self.description.is_empty() {
            String::new()
        } else {
            format!(": {}", self.description)
        };
        format!(
            "{} UTC, process {}, {} (status {}, importance {}){words}",
            when(self.at_ms),
            self.pid,
            self.reason,
            self.status,
            self.importance,
        )
    }

    /// Its stacks as text, at most `most` bytes and a line: empty when there are none.
    pub(crate) fn stacks(&self, most: usize) -> String {
        if self.trace.is_empty() {
            return String::new();
        }
        let mut text = match self.reason {
            Reason::NativeCrash => tombstone::tombstone(&self.trace)
                .unwrap_or_else(|| format!("{} bytes that are no tombstone\n", self.trace.len())),
            _ => trace::of_the_app(&String::from_utf8_lossy(&self.trace)),
        };
        if text.len() > most {
            let mut at = most;
            while !text.is_char_boundary(at) {
                at -= 1;
            }
            text.truncate(at);
            text.push_str("\n(more was left out)\n");
        }
        text
    }
}

/// A time as a date and a time of day.
pub(crate) fn when(ms: u64) -> String {
    let secs = ms / 1000;
    let (days, of_day) = (secs / 86_400, secs % 86_400);
    // Days from 0000-03-01, in years that end with February: the leap day is a year's last.
    let days = days + 719_468;
    let era = days / 146_097;
    let day = days % 146_097;
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let of_year = day - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year + era * 400 + u64::from(month <= 2);
    format!(
        "{year}-{month:02}-{day:02} {:02}:{:02}:{:02}",
        of_day / 3600,
        of_day / 60 % 60,
        of_day % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn end(reason: i32, importance: i32) -> End {
        End {
            reason: reason.into(),
            status: 0,
            importance,
            at_ms: 1,
            pid: 7,
            description: String::new(),
            trace: Vec::new(),
        }
    }

    #[test]
    fn a_time_is_a_date() {
        assert_eq!(when(0), "1970-01-01 00:00:00");
        assert_eq!(when(951_782_400_000), "2000-02-29 00:00:00");
        assert_eq!(when(1_798_761_599_999), "2026-12-31 23:59:59");
    }

    #[test]
    fn what_a_user_would_call_a_crash() {
        for n in [4, 5, 6, 7, 9, 17] {
            assert!(end(n, 400).bad(), "{n}");
        }
        // closed by the user, updated, frozen.
        for n in [10, 14, 16] {
            assert!(!end(n, 100).bad(), "{n}");
        }
        for n in [0, 2, 3, 18] {
            assert!(end(n, 100).bad() && !end(n, 400).bad(), "{n}");
        }
        let exits = End {
            status: 1,
            ..end(1, 400)
        };
        assert!(exits.bad() && !end(1, 100).bad());
    }
}
