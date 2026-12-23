//! An input event as Android's input queue gives it, and what of it reaches the interface.
//! There is no Android in it: a test makes them by hand.

use std::time::Duration;

/// A touch, in the window's pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    /// The finger down.
    Down(f64, f64),
    /// The finger moved.
    Move(f64, f64),
    /// The finger up.
    Up(f64, f64),
    /// The gesture taken away by the system.
    Cancel,
}

/// What a touch did, from `AMotionEvent_getAction`'s low byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Phase {
    /// The first finger down.
    Down,
    /// The last finger up.
    Up,
    /// A finger moved.
    Move,
    /// The gesture was taken away (by the system).
    Cancel,
    /// Another finger down.
    PointerDown,
    /// A finger up, others still down.
    PointerUp,
    /// Anything else (hover, scroll and the like), with its number.
    Other(i32),
}

/// Where a finger was on its way to where a [`Phase::Move`] says it is: a screen feels it more
/// often than the display draws, and Android hands over what was felt between two frames at once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passed {
    /// In the window's pixels.
    pub x: f32,
    /// In the window's pixels.
    pub y: f32,
    /// When it was there, by the clock of the event's own time.
    pub at: Duration,
}

/// An input event.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Input {
    /// A touch on the screen; the coordinates are the pointer the phase is about.
    Touch {
        /// What happened.
        phase: Phase,
        /// The pointer's id, stable for the gesture.
        pointer: i32,
        /// How many pointers are down.
        pointers: usize,
        /// In the window's pixels.
        x: f32,
        /// In the window's pixels.
        y: f32,
        /// When it was so, by the clock the display's signals are timed by.
        at: Duration,
    },
    /// A key: back, the volume.
    Key {
        /// Down, or up.
        down: bool,
        /// Android's key code (`KEYCODE_VOLUME_UP` is 24).
        code: i32,
    },
    /// An event of another type, with its number.
    Other(i32),
}

impl Input {
    /// The touch the interface is given, if any. One finger is the interface's pointer: the
    /// gesture's first; other fingers are not passed on.
    pub fn touch(&self) -> Option<Touch> {
        let Input::Touch {
            phase,
            pointers,
            x,
            y,
            ..
        } = *self
        else {
            return None;
        };
        let (x, y) = (f64::from(x), f64::from(y));
        match phase {
            Phase::Down => Some(Touch::Down(x, y)),
            Phase::Move if pointers >= 1 => Some(Touch::Move(x, y)),
            Phase::Up => Some(Touch::Up(x, y)),
            Phase::Cancel => Some(Touch::Cancel),
            _ => None,
        }
    }

    /// Whether the app takes the event: a touch is the app's; a key is not, so that Android does
    /// its default (the back key ends the activity, the volume keys change the volume).
    pub fn handled(&self) -> bool {
        matches!(self, Input::Touch { .. })
    }

    /// It in a line, for a log.
    pub fn line(&self) -> String {
        match *self {
            Input::Touch { phase, x, y, .. } => {
                let what = match phase {
                    Phase::Down => "down".to_owned(),
                    Phase::Up => "up".to_owned(),
                    Phase::Move => "move".to_owned(),
                    Phase::Cancel => "cancel".to_owned(),
                    Phase::PointerDown => "pointer down".to_owned(),
                    Phase::PointerUp => "pointer up".to_owned(),
                    Phase::Other(n) => format!("action {n}"),
                };
                format!("touch {what} {x:.0},{y:.0}")
            }
            Input::Key { down, code } => {
                format!("key {} {code}", if down { "down" } else { "up" })
            }
            Input::Other(kind) => format!("input of type {kind}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(phase: Phase) -> Input {
        Input::Touch {
            phase,
            pointer: 0,
            pointers: 1,
            x: 360.4,
            y: 667.6,
            at: Duration::ZERO,
        }
    }

    #[test]
    fn touches_reach_the_interface() {
        assert_eq!(
            touch(Phase::Down).touch(),
            Some(Touch::Down(f64::from(360.4_f32), f64::from(667.6_f32)))
        );
        assert_eq!(touch(Phase::Cancel).touch(), Some(Touch::Cancel));
        assert_eq!(touch(Phase::PointerDown).touch(), None);
        assert_eq!(touch(Phase::Down).line(), "touch down 360,668");
    }

    #[test]
    fn keys_are_android_s() {
        let back = Input::Key {
            down: true,
            code: 4,
        };
        assert!(!back.handled());
        assert_eq!(back.touch(), None);
        assert_eq!(back.line(), "key down 4");
        assert!(touch(Phase::Up).handled());
    }
}
