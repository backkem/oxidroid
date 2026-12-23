//! The frame asked of the display, and what is known when none comes. A frame that is asked for and
//! never drawn leaves the screen as it is for ever, for no second is asked for while one is awaited:
//! so it is told, and asked for again. Pure: the host brings the times.

use std::fmt;
use std::time::Duration;

/// After this long without a frame something is wrong: the slowest display gives one within a
/// thirtieth of it.
const LONG: Duration = Duration::from_secs(2);

/// Whether a frame is awaited.
#[derive(Debug, Default)]
pub struct Asked {
    /// Since when; later than it was asked for, if the screen was away in between.
    since: Option<Duration>,
    /// The events of a finger or a key since.
    events: u32,
    /// Whether the screen is before its owner: elsewhere the display may give no signal.
    before: bool,
}

/// A frame that did not come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stood {
    waited: Duration,
    events: u32,
}

impl Asked {
    /// A frame is wanted: whether one is to be asked for, none being awaited.
    pub fn ask(&mut self, now: Duration) -> bool {
        let ask = self.since.is_none();
        if ask {
            (self.since, self.events) = (Some(now), 0);
        }
        ask
    }

    /// Whether one is awaited.
    pub fn is_awaited(&self) -> bool {
        self.since.is_some()
    }

    /// It came.
    pub fn came(&mut self) {
        self.since = None;
    }

    /// An event was taken.
    pub fn event(&mut self) {
        self.events = self.events.saturating_add(1);
    }

    /// The screen came before its owner at `now`, or left.
    pub fn before(&mut self, now: Duration, before: bool) {
        self.before = before;
        self.since = self.since.map(|_| now);
    }

    /// Whether the screen is before its owner.
    pub fn is_before(&self) -> bool {
        self.before
    }

    /// If the frame is overdue at `now`, that; and none is awaited any more, so that the next
    /// [`ask`](Asked::ask) asks again.
    pub fn overdue(&mut self, now: Duration) -> Option<Stood> {
        let waited = now.saturating_sub(self.since?);
        if !self.before || waited < LONG {
            return None;
        }
        self.since = None;
        Some(Stood {
            waited,
            events: self.events,
        })
    }
}

impl fmt::Display for Stood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a frame asked for {:.1} s before did not come, {} events since",
            self.waited.as_secs_f64(),
            self.events
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn s(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    #[test]
    fn a_frame_that_does_not_come_is_told_once_and_asked_for_again() {
        let mut asked = Asked::default();
        asked.before(s(0), true);
        assert!(asked.ask(s(10)));
        assert!(!asked.ask(s(11)), "one is awaited");
        asked.event();
        assert_eq!(asked.overdue(s(11)), None);
        let stood = asked.overdue(s(13)).expect("overdue");
        assert_eq!(
            stood.to_string(),
            "a frame asked for 3.0 s before did not come, 1 events since"
        );
        assert_eq!(asked.overdue(s(14)), None, "once");
        assert!(asked.ask(s(14)));
        asked.came();
        assert_eq!(asked.overdue(s(20)), None, "nothing is awaited at rest");
    }

    #[test]
    fn a_screen_that_is_away_awaits_nothing() {
        let mut asked = Asked::default();
        assert!(asked.ask(s(1)));
        assert_eq!(asked.overdue(s(9)), None);
        asked.before(s(100), true);
        assert_eq!(asked.overdue(s(101)), None, "it has only just come");
        assert!(asked.overdue(s(102)).is_some());
    }
}
