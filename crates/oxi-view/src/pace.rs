//! How often a frame is drawn.

use std::time::Duration;

/// How often a frame is wanted of what moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    /// At each of the display's signals.
    Every,
    /// About 60 times a second, however fast the display is: a steady 60 looks calmer than an
    /// unsteady 75, and leaves the phone cooler.
    Sixty,
}

/// Less than this after a frame no other is drawn at [`Pace::Sixty`]: more than the time between
/// two signals at 120 Hz (8.3 ms), so that it is each second one there, and less than at 90 (11.1)
/// or 60, so that it is each one.
const LEAST: Duration = Duration::from_millis(10);

impl Pace {
    /// Whether a frame is wanted at the signal of `now`, the last having been drawn at that of `last`.
    pub fn due(self, last: Option<Duration>, now: Duration) -> bool {
        match (self, last) {
            (Pace::Sixty, Some(last)) => now.saturating_sub(last) >= LEAST || now < last,
            _ => true,
        }
    }

    /// The rate a system is told, a second: 0 for none, and it chooses.
    pub fn rate(self) -> f32 {
        match self {
            Pace::Every => 0.0,
            Pace::Sixty => 60.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixty_on_every_display() {
        for (hz, wanted) in [(60, 60), (90, 90), (120, 60), (144, 72), (240, 80)] {
            let mut last = None;
            let mut drawn = 0;
            for i in 0..hz {
                let now = Duration::from_secs(1) + Duration::from_secs(1) * i / hz;
                if Pace::Sixty.due(last, now) {
                    (last, drawn) = (Some(now), drawn + 1);
                }
                assert!(Pace::Every.due(last, now));
            }
            assert_eq!(drawn, wanted, "{hz} Hz");
        }
    }
}
