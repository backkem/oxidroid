//! What a finger is about: a press, or a drag of what scrolls. Pure: the interface says what is under
//! it, and does what comes of it.
//!
//! The rules are Android's (`ScrollView`, `View`), so that a list here feels as every other one:
//!
//! - On something that scrolls, a press is not shown before the finger was still for [`WAIT`]; one
//!   that goes further than [`SLOP`] up or down in that time has pressed nothing.
//! - Past it, at any time, it scrolls, and what it had pressed is let go.
//! - One that is lifted sooner has tapped: pressed and lifted at once.
//! - One that comes down on what still rolls stops it, and presses nothing.

use std::time::Duration;

/// How long a finger is on something that scrolls before it presses what is there:
/// `ViewConfiguration`'s `TAP_TIMEOUT`.
pub const WAIT: Duration = Duration::from_millis(100);
/// How far a finger goes before it is no press but a drag: `TOUCH_SLOP`.
pub const SLOP: f64 = 8.0;

/// How many of the places it was at are kept: more than the display shows of a tenth of a second.
const KEPT: usize = 20;

/// A place in the window's logical pixels.
pub type Place = (f64, f64);

/// What is under a finger that comes down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Under {
    /// Nothing that could scroll.
    Fixed,
    /// Something that scrolls, at rest.
    Scrolls,
    /// Something that still rolled, and was stopped.
    Rolled,
}

/// What comes of what the finger did, in order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// It presses what is here.
    Press(Place),
    /// Pressing, it moved to here.
    Move(Place),
    /// It is lifted here: a press that is still one is done.
    Lift(Place),
    /// What it had pressed is let go, and nothing done.
    Drop,
    /// What scrolls, where it came down, moves by so much.
    Scroll(Place, f64),
    /// What it scrolled is let go ([`Finger::lately`]).
    LetGo,
}

/// The finger: the first one down, and no other.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finger {
    doing: Doing,
    /// Where it came down.
    from: Place,
    /// How far down it was lately, the latest last, each with its time.
    lately: Vec<(Duration, f64)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Doing {
    /// It is not down.
    #[default]
    Up,
    /// On something that scrolls, and not yet known what it is about.
    Waits {
        from: Place,
        at: Place,
        until: Duration,
    },
    /// It presses, and may still scroll what is there, if anything does.
    Presses { from: Place, scrolls: bool },
    /// It scrolls, and was last so far down.
    Scrolls { at: f64 },
}

impl Finger {
    /// It comes down at `place`, `now` by the clock of all its events.
    pub fn down(&mut self, place: Place, under: Under, now: Duration) -> Vec<Act> {
        self.lately.clear();
        self.from = place;
        self.was(place, now);
        let (doing, act) = match under {
            Under::Fixed => {
                let presses = Doing::Presses {
                    from: place,
                    scrolls: false,
                };
                (presses, Some(Act::Press(place)))
            }
            Under::Scrolls => {
                let waits = Doing::Waits {
                    from: place,
                    at: place,
                    until: now + WAIT,
                };
                (waits, None)
            }
            Under::Rolled => (Doing::Scrolls { at: place.1 }, None),
        };
        self.doing = doing;
        act.into_iter().collect()
    }

    /// It was at `place` on its way to where it is said to be next.
    pub fn passed(&mut self, place: Place, then: Duration) {
        self.was(place, then);
    }

    fn was(&mut self, place: Place, then: Duration) {
        if self.lately.len() == KEPT {
            self.lately.remove(0);
        }
        self.lately.push((then, place.1));
    }

    /// Of one that was lifted `at` by the clock of all its events: how long after it was last seen
    /// anywhere, and how far down it had come by then.
    pub fn went(&self, at: Duration) -> (Duration, f64) {
        let (then, place) = self.lately.last().copied().unwrap_or((at, self.from.1));
        (at.saturating_sub(then), place - self.from.1)
    }

    /// How far down it was lately, the latest last, each with its time: what says how fast it was.
    pub fn lately(&self) -> &[(Duration, f64)] {
        &self.lately
    }

    /// It moved to `place`.
    pub fn moved(&mut self, place: Place, now: Duration) -> Vec<Act> {
        self.was(place, now);
        let start = self.from;
        let past = |from: Place| {
            let by = place.1 - from.1;
            // From where it became a drag, so that nothing jumps.
            (by.abs() > SLOP).then(|| Act::Scroll(start, by - SLOP.copysign(by)))
        };
        match &mut self.doing {
            Doing::Up => Vec::new(),
            Doing::Waits { from, at, .. } => {
                *at = place;
                let scroll = past(*from);
                if scroll.is_some() {
                    self.doing = Doing::Scrolls { at: place.1 };
                }
                scroll.into_iter().collect()
            }
            Doing::Presses { from, scrolls } => {
                if *scrolls && let Some(scroll) = past(*from) {
                    self.doing = Doing::Scrolls { at: place.1 };
                    return vec![Act::Drop, scroll];
                }
                vec![Act::Move(place)]
            }
            Doing::Scrolls { at } => {
                let by = place.1 - std::mem::replace(at, place.1);
                vec![Act::Scroll(start, by)]
            }
        }
    }

    /// It is lifted at `place`.
    pub fn up(&mut self, place: Place) -> Vec<Act> {
        match std::mem::take(&mut self.doing) {
            Doing::Up => Vec::new(),
            Doing::Waits { from, .. } => vec![Act::Press(from), Act::Lift(place)],
            Doing::Presses { .. } => vec![Act::Lift(place)],
            Doing::Scrolls { .. } => vec![Act::LetGo],
        }
    }

    /// The system took it away.
    pub fn cancel(&mut self) -> Vec<Act> {
        match std::mem::take(&mut self.doing) {
            Doing::Presses { .. } => vec![Act::Drop],
            _ => Vec::new(),
        }
    }

    /// When it is next to be asked what it is about, if it is still where it is.
    pub fn due(&self) -> Option<Duration> {
        match self.doing {
            Doing::Waits { until, .. } => Some(until),
            _ => None,
        }
    }

    /// Time went by: `now`, a finger that was still long enough presses.
    pub fn wait(&mut self, now: Duration) -> Vec<Act> {
        match self.doing {
            Doing::Waits { from, at, until } if now >= until => {
                self.doing = Doing::Presses {
                    from,
                    scrolls: true,
                };
                vec![Act::Press(from), Act::Move(at)]
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: Place = (50.0, 300.0);

    fn ms(ms: u64) -> Duration {
        Duration::from_millis(1000 + ms)
    }

    fn down(under: Under) -> (Finger, Vec<Act>) {
        let mut finger = Finger::default();
        let acts = finger.down(HERE, under, ms(0));
        (finger, acts)
    }

    fn lower(by: f64) -> Place {
        (HERE.0, HERE.1 + by)
    }

    #[test]
    fn a_press_where_nothing_scrolls_is_shown_at_once() {
        let (mut finger, acts) = down(Under::Fixed);
        assert_eq!(acts, [Act::Press(HERE)]);
        assert_eq!(finger.due(), None);
        // However far it goes, it is no scroll: whether it is still a press, what was pressed knows.
        assert_eq!(finger.moved(lower(90.0), ms(8)), [Act::Move(lower(90.0))]);
        assert_eq!(finger.up(lower(90.0)), [Act::Lift(lower(90.0))]);
    }

    #[test]
    fn a_press_where_something_scrolls_waits() {
        let (mut finger, acts) = down(Under::Scrolls);
        assert!(acts.is_empty());
        assert_eq!(finger.due(), Some(ms(100)));
        assert!(finger.moved(lower(-7.9), ms(40)).is_empty(), "it trembles");
        assert!(finger.wait(ms(99)).is_empty());
        assert_eq!(
            finger.wait(ms(100)),
            [Act::Press(HERE), Act::Move(lower(-7.9))]
        );
        assert_eq!((finger.due(), finger.wait(ms(900))), (None, Vec::new()));
        // And is dropped when it becomes a drag after all.
        assert_eq!(
            finger.moved(lower(-10.0), ms(950)),
            [Act::Drop, Act::Scroll(HERE, -2.0)]
        );
        assert_eq!(
            finger.moved(lower(-15.0), ms(960)),
            [Act::Scroll(HERE, -5.0)]
        );
    }

    #[test]
    fn a_drag_at_once_presses_nothing() {
        let (mut finger, _) = down(Under::Scrolls);
        assert_eq!(finger.moved(lower(20.0), ms(8)), [Act::Scroll(HERE, 12.0)]);
        assert_eq!(finger.due(), None);
        assert!(finger.wait(ms(500)).is_empty());
        // Back over where it began: still a scroll.
        assert_eq!(finger.moved(lower(0.0), ms(16)), [Act::Scroll(HERE, -20.0)]);
    }

    #[test]
    fn a_tap_sooner_than_the_wait_is_one() {
        let (mut finger, _) = down(Under::Scrolls);
        assert_eq!(
            finger.up(lower(3.0)),
            [Act::Press(HERE), Act::Lift(lower(3.0))]
        );
        assert_eq!(finger.due(), None);
    }

    #[test]
    fn what_let_it_go_is_told_where_it_was() {
        let (mut finger, _) = down(Under::Scrolls);
        for i in 1..=6_u32 {
            let place = |ms: f64| lower(-2.0 * ms);
            let t = f64::from(i) * 16.0;
            // Android hands over a frame's worth of places at once.
            finger.passed(place(t - 8.0), ms(u64::from(i) * 16 - 8));
            let _ = finger.moved(place(t), ms(u64::from(i) * 16));
        }
        assert_eq!(finger.up(lower(-192.0)), [Act::LetGo]);
        let lately = finger.lately();
        assert_eq!(
            lately.len(),
            13,
            "where it came down, and two places a frame"
        );
        assert_eq!(lately.last(), Some(&(ms(96), lower(-192.0).1)));
        assert_eq!(finger.went(ms(98)), (Duration::from_millis(2), -192.0));
    }

    #[test]
    fn a_finger_on_what_rolls_stops_it_and_presses_nothing() {
        let (mut finger, acts) = down(Under::Rolled);
        assert!(acts.is_empty());
        assert_eq!(finger.due(), None);
        let mut drags = finger.clone();
        assert_eq!(finger.up(HERE), [Act::LetGo]);
        // And it goes on from there without a slop.
        assert_eq!(drags.moved(lower(3.0), ms(8)), [Act::Scroll(HERE, 3.0)]);
    }

    #[test]
    fn what_is_taken_away_does_nothing() {
        let (mut pressed, _) = down(Under::Fixed);
        assert_eq!(pressed.cancel(), [Act::Drop]);
        let (mut waits, _) = down(Under::Scrolls);
        assert!(waits.cancel().is_empty());
        for finger in [&mut pressed, &mut waits] {
            assert!(finger.wait(ms(500)).is_empty());
            assert!(finger.moved(HERE, ms(500)).is_empty(), "no finger is down");
            assert!(finger.up(HERE).is_empty());
        }
    }
}
