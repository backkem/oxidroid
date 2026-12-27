//! The crate's one module of unsafe code: what it calls of AAudio, declared by hand, and a safe surface over it.
//!
//! Every function and value is in `aaudio/AAudio.h`: of API 26, and 28 for the input preset. What was read, and under
//! which licence: `LINEAGE.md`, at the repository's root.
//!
//! What is safe to rely on, and why:
//! - A stream is opened by one call and closed by one, which [`Stream::close`] makes. Closed, no callback of it runs any
//!   more, on which the callbacks' state is freed.
//! - That state is a box of this module's, reached by the pointer AAudio was given with the callbacks. Its parts for
//!   sound are the data callback's alone from the start to the close; `gone` is the error callback's, on another thread.
//! - AAudio's other calls may be made from any thread; here the thread that opened the stream makes them, or the data
//!   callback those that the header allows there.

use std::ffi::{CStr, c_char, c_void};
use std::ptr::null_mut;
use std::slice;
use std::time::Duration;

use crate::{Error, Form, heard_at};

/// Opaque: `AAudioStreamBuilder`.
#[repr(C)]
struct AAudioStreamBuilder {
    _private: [u8; 0],
}

/// Opaque: `AAudioStream`.
#[repr(C)]
struct AAudioStream {
    _private: [u8; 0],
}

const OK: i32 = 0;
const ERROR_UNAVAILABLE: i32 = -889;
const ERROR_NO_FREE_HANDLES: i32 = -888;
const ERROR_TIMEOUT: i32 = -885;
const ERROR_NO_SERVICE: i32 = -881;
const DIRECTION_OUTPUT: i32 = 0;
const DIRECTION_INPUT: i32 = 1;
const FORMAT_PCM_FLOAT: i32 = 2;
/// Of the device alone, for the least delay. Android gives a shared one where that cannot be.
const SHARING_MODE_EXCLUSIVE: i32 = 0;
const PERFORMANCE_MODE_LOW_LATENCY: i32 = 12;
const INPUT_PRESET_VOICE_RECOGNITION: i32 = 6;
const INPUT_PRESET_VOICE_COMMUNICATION: i32 = 7;
const CALLBACK_RESULT_CONTINUE: i32 = 0;
/// `linux/time.h`.
const CLOCK_MONOTONIC: i32 = 1;

type DataCallback = unsafe extern "C" fn(*mut AAudioStream, *mut c_void, *mut c_void, i32) -> i32;
type ErrorCallback = unsafe extern "C" fn(*mut AAudioStream, *mut c_void, i32);

#[link(name = "aaudio")]
unsafe extern "C" {
    fn AAudio_createStreamBuilder(builder: *mut *mut AAudioStreamBuilder) -> i32;
    fn AAudio_convertResultToText(result: i32) -> *const c_char;
    fn AAudioStreamBuilder_setDirection(builder: *mut AAudioStreamBuilder, direction: i32);
    fn AAudioStreamBuilder_setSampleRate(builder: *mut AAudioStreamBuilder, rate: i32);
    fn AAudioStreamBuilder_setChannelCount(builder: *mut AAudioStreamBuilder, channels: i32);
    fn AAudioStreamBuilder_setFormat(builder: *mut AAudioStreamBuilder, format: i32);
    fn AAudioStreamBuilder_setSharingMode(builder: *mut AAudioStreamBuilder, mode: i32);
    fn AAudioStreamBuilder_setPerformanceMode(builder: *mut AAudioStreamBuilder, mode: i32);
    fn AAudioStreamBuilder_setInputPreset(builder: *mut AAudioStreamBuilder, preset: i32);
    fn AAudioStreamBuilder_setDataCallback(
        builder: *mut AAudioStreamBuilder,
        callback: Option<DataCallback>,
        user: *mut c_void,
    );
    fn AAudioStreamBuilder_setErrorCallback(
        builder: *mut AAudioStreamBuilder,
        callback: Option<ErrorCallback>,
        user: *mut c_void,
    );
    fn AAudioStreamBuilder_openStream(
        builder: *mut AAudioStreamBuilder,
        stream: *mut *mut AAudioStream,
    ) -> i32;
    fn AAudioStreamBuilder_delete(builder: *mut AAudioStreamBuilder) -> i32;
    fn AAudioStream_requestStart(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_requestStop(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_close(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_getSampleRate(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_getChannelCount(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_getFormat(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_getFramesPerBurst(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_getBufferSizeInFrames(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_setBufferSizeInFrames(stream: *mut AAudioStream, frames: i32) -> i32;
    fn AAudioStream_getXRunCount(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_getPerformanceMode(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_getSharingMode(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_getFramesWritten(stream: *mut AAudioStream) -> i64;
    fn AAudioStream_getTimestamp(
        stream: *mut AAudioStream,
        clock: i32,
        frame: *mut i64,
        time: *mut i64,
    ) -> i32;
}

type Fills = Box<dyn FnMut(&mut [f32], &Moment) + Send>;
type Hears = Box<dyn FnMut(&[f32]) + Send>;

/// What a stream is for, with who gives its samples or takes them.
pub(crate) enum Side {
    Plays(Fills),
    /// And whether somebody speaks.
    Hears(Hears, bool),
}

/// While a speaker is filled: where that is in its sound, and when what is given now is heard.
#[derive(Debug)]
pub struct Moment {
    stream: *mut AAudioStream,
    rate: u32,
}

impl Moment {
    /// How many samples of each channel were given before the first of these, since the stream was opened last.
    pub fn given(&self) -> i64 {
        // SAFETY: the stream whose callback made this and lends it for the call; it only reads.
        unsafe { AAudioStream_getFramesWritten(self.stream) }
    }

    /// When the sample of this number, counted as [`given`](Self::given) does, is heard, or was, by the monotonic clock.
    /// None while Android cannot say, as in a stream's first moments. To be asked for now and then, not each time.
    pub fn when(&self, sample: i64) -> Option<Duration> {
        let (mut position, mut time) = (0, 0);
        // SAFETY: as above, and two places for the call to fill.
        let result = unsafe {
            AAudioStream_getTimestamp(self.stream, CLOCK_MONOTONIC, &mut position, &mut time)
        };
        let at = heard_at(sample, position, time, self.rate);
        (result == OK).then(|| Duration::from_nanos(at.unsigned_abs()))
    }
}

/// What the callbacks have.
struct Slot {
    side: Side,
    form: Form,
    /// How often sound was missing, when that was last looked at.
    missed: i32,
    /// Told that Android has ended the stream, on a thread of Android's.
    gone: Box<dyn Fn() + Send + Sync>,
}

/// An open stream with its callbacks' state.
pub(crate) struct Stream {
    raw: *mut AAudioStream,
    slot: *mut Slot,
}

// SAFETY: AAudio's calls may be made from any thread, and what the state holds is `Send`. The callbacks have it alone
// while there are any, and `close` after.
unsafe impl Send for Stream {}

/// AAudio's words for a result.
fn words(result: i32) -> String {
    // SAFETY: a text that is always there and ends in nought, for any number.
    let text = unsafe { AAudio_convertResultToText(result) };
    if text.is_null() {
        return format!("AAudio's error {result}");
    }
    // SAFETY: as above.
    let text = unsafe { CStr::from_ptr(text) };
    text.to_string_lossy().into_owned()
}

fn error(result: i32) -> Error {
    match result {
        ERROR_UNAVAILABLE | ERROR_NO_FREE_HANDLES | ERROR_TIMEOUT | ERROR_NO_SERVICE => {
            Error::Busy(words(result))
        }
        _ => Error::Refused(words(result)),
    }
}

/// Samples are wanted, or there are some. Waits for nothing, nor does what it calls, by the crate's word.
unsafe extern "C" fn on_data(
    stream: *mut AAudioStream,
    user: *mut c_void,
    data: *mut c_void,
    frames: i32,
) -> i32 {
    let slot = user.cast::<Slot>();
    // SAFETY: the box `open` gave AAudio with this callback, alive until the stream is closed. These parts are touched
    // by no other thread meanwhile.
    let (side, form, missed) = unsafe { (&mut (*slot).side, (*slot).form, &mut (*slot).missed) };
    let samples = usize::try_from(frames).unwrap_or(0) * usize::from(form.channels);
    match side {
        Side::Plays(fills) => {
            // SAFETY: AAudio hands over so many frames to be written, `f32` and of these channels (`open` refuses any
            // other form); each pattern of bits is an `f32`.
            let out = unsafe { slice::from_raw_parts_mut(data.cast::<f32>(), samples) };
            let rate = form.rate;
            fills(out, &Moment { stream, rate });
            // SAFETY: an open stream; the header has these called from here.
            unsafe {
                let now = AAudioStream_getXRunCount(stream);
                if now > *missed {
                    *missed = now;
                    let more = AAudioStream_getFramesPerBurst(stream);
                    let size = AAudioStream_getBufferSizeInFrames(stream).saturating_add(more);
                    // Android keeps it to what there is.
                    AAudioStream_setBufferSizeInFrames(stream, size);
                }
            }
        }
        Side::Hears(hears, _) => {
            // SAFETY: as above, to be read.
            hears(unsafe { slice::from_raw_parts(data.cast::<f32>(), samples) });
        }
    }
    CALLBACK_RESULT_CONTINUE
}

/// The stream has ended: what it was on went, or Android's sound did. It may not be closed from here.
unsafe extern "C" fn on_error(_: *mut AAudioStream, user: *mut c_void, _: i32) {
    // SAFETY: the same box, of which this part is only ever read.
    let gone = unsafe { &(*user.cast::<Slot>()).gone };
    gone();
}

impl Stream {
    /// Opens and starts one. If there is none, `side` is let go.
    pub(crate) fn open(
        side: Side,
        form: Form,
        gone: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, Error> {
        let (direction, preset) = match &side {
            Side::Plays(_) => (DIRECTION_OUTPUT, None),
            Side::Hears(_, true) => (DIRECTION_INPUT, Some(INPUT_PRESET_VOICE_COMMUNICATION)),
            Side::Hears(_, false) => (DIRECTION_INPUT, Some(INPUT_PRESET_VOICE_RECOGNITION)),
        };
        let slot = Box::into_raw(Box::new(Slot {
            side,
            form,
            missed: 0,
            gone: Box::new(gone),
        }));
        let (mut builder, mut raw) = (null_mut(), null_mut());
        // SAFETY: a builder that AAudio makes, is told of the stream and deletes; the pointer handed over with the
        // callbacks is the box, which lives until the stream is closed.
        let result = unsafe {
            let made = AAudio_createStreamBuilder(&mut builder);
            if made == OK {
                AAudioStreamBuilder_setDirection(builder, direction);
                AAudioStreamBuilder_setSampleRate(builder, form.rate.cast_signed());
                AAudioStreamBuilder_setChannelCount(builder, i32::from(form.channels));
                AAudioStreamBuilder_setFormat(builder, FORMAT_PCM_FLOAT);
                AAudioStreamBuilder_setSharingMode(builder, SHARING_MODE_EXCLUSIVE);
                AAudioStreamBuilder_setPerformanceMode(builder, PERFORMANCE_MODE_LOW_LATENCY);
                if let Some(preset) = preset {
                    AAudioStreamBuilder_setInputPreset(builder, preset);
                }
                AAudioStreamBuilder_setDataCallback(builder, Some(on_data), slot.cast());
                AAudioStreamBuilder_setErrorCallback(builder, Some(on_error), slot.cast());
                let opened = AAudioStreamBuilder_openStream(builder, &mut raw);
                AAudioStreamBuilder_delete(builder);
                opened
            } else {
                made
            }
        };
        if result != OK || raw.is_null() {
            // SAFETY: the box made above, which no stream has.
            drop(unsafe { Box::from_raw(slot) });
            return Err(error(result));
        }
        let stream = Self { raw, slot };
        let asked = (
            form.rate.cast_signed(),
            i32::from(form.channels),
            FORMAT_PCM_FLOAT,
        );
        // SAFETY: an open stream, not yet started.
        let (is, result) = unsafe {
            let is = (
                AAudioStream_getSampleRate(raw),
                AAudioStream_getChannelCount(raw),
                AAudioStream_getFormat(raw),
            );
            if direction == DIRECTION_OUTPUT {
                AAudioStream_setBufferSizeInFrames(raw, 2 * AAudioStream_getFramesPerBurst(raw));
            }
            // Of another form than its callback reads, it is not to run.
            let started = is == asked;
            (
                is,
                if started {
                    AAudioStream_requestStart(raw)
                } else {
                    OK
                },
            )
        };
        let wrong = match (is == asked, result) {
            (true, OK) => return Ok(stream),
            (true, result) => error(result),
            (false, _) => Error::Refused(format!("samples of another form, {is:?}")),
        };
        stream.close();
        Err(wrong)
    }

    /// What Android gave, in words for a log.
    pub(crate) fn says(&self) -> String {
        // SAFETY: an open stream; these only read.
        let (burst, size, mode, sharing) = unsafe {
            (
                AAudioStream_getFramesPerBurst(self.raw),
                AAudioStream_getBufferSizeInFrames(self.raw),
                AAudioStream_getPerformanceMode(self.raw),
                AAudioStream_getSharingMode(self.raw),
            )
        };
        let quick = match mode {
            PERFORMANCE_MODE_LOW_LATENCY => "of low latency",
            _ => "not of low latency",
        };
        let own = match sharing {
            SHARING_MODE_EXCLUSIVE => "exclusive",
            _ => "shared",
        };
        format!("{quick}, {own}, bursts of {burst} samples, a buffer of {size}")
    }

    /// Closes it, and gives back who gave its samples or took them. Not from a callback.
    pub(crate) fn close(self) -> Side {
        // SAFETY: an open stream, closed once: `self` ends here. After that no callback runs, and the box is ours.
        let slot = unsafe {
            AAudioStream_requestStop(self.raw);
            AAudioStream_close(self.raw);
            Box::from_raw(self.slot)
        };
        slot.side
    }
}
