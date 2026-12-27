//! The phone's speaker and microphone as samples, with the least delay it has.
//!
//! On Android, `Speaker::open` has a closure fill what is played next, and `Microphone::open` has one hear what was
//! recorded; dropping either closes it. It is AAudio (`libaaudio.so`), Android's own interface for sound from native
//! code, declared by hand in `ffi`, the one module of unsafe code; no Java, no dependency.
//!
//! ```ignore
//! let speaker = Speaker::open(Form { rate: 48_000, channels: 1 }, move |out, _| {
//!     out.fill_with(|| synth.next())
//! })?;
//! ```
//!
//! - **The closure runs on a thread that must not wait**: no lock that another thread may hold, nothing allocated, no
//!   file. Late once, and it is heard. Samples come to it by a ring.
//! - **Samples are `f32`**, from -1 to 1, turn about for each channel, at the rate that was asked for: Android makes of
//!   them what the phone has.
//! - **What it plays on may change.** Headphones come and go, and Android ends every stream of the ones that went: it is
//!   opened again on what there is now, with the same closure. If there is nothing, the closure is dropped, by which its
//!   owner can tell.
//! - **The delay is the phone's.** A speaker begins with a buffer of two of the phone's bursts, and has it grow each time
//!   sound was missing. `Moment::when` says when a sample is heard.
//! - **The microphone needs `android.permission.RECORD_AUDIO`**, which the app's manifest names and which it asks the
//!   person for first: without it Android refuses, and does not say why.

#![deny(unsafe_code)]

use std::fmt;

#[cfg(target_os = "android")]
#[allow(unsafe_code)]
mod ffi;
#[cfg(target_os = "android")]
mod open;

#[cfg(target_os = "android")]
pub use ffi::Moment;
#[cfg(target_os = "android")]
pub use open::{Microphone, Speaker};

/// How the samples of a stream lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Form {
    /// Samples a second for each channel.
    pub rate: u32,
    /// How many, turn about, left first.
    pub channels: u8,
}

/// Why there is no sound, or none to be heard, with Android's words for it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// It cannot be had now: another app has it, or Android's sound is not there.
    Busy(String),
    /// Android refused.
    Refused(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Busy(why) => write!(f, "it cannot be had now: {why}"),
            Error::Refused(why) => write!(f, "Android refused: {why}"),
        }
    }
}

impl std::error::Error for Error {}

/// When a sample is heard, by another that Android has told of: the one at `position` is, or was, at `time` nanoseconds.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn heard_at(sample: i64, position: i64, time: i64, rate: u32) -> i64 {
    let off = i128::from(sample) - i128::from(position);
    let off = off * 1_000_000_000 / i128::from(rate.max(1));
    time.saturating_add(i64::try_from(off).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::heard_at;

    #[test]
    fn a_sample_is_heard_as_long_after_another_as_it_comes_after_it() {
        assert_eq!(heard_at(48_000, 0, 5, 48_000), 1_000_000_005);
        assert_eq!(heard_at(0, 480, 20_000_000, 48_000), 10_000_000);
        assert_eq!(heard_at(7, 7, 3, 0), 3);
    }
}
