//! The phone's camera as grey rows, for what looks at a picture and does not show it: a scanner of
//! codes.
//!
//! On Android, `Camera::open` opens one and hands each frame to a closure as [`Grey`]; dropping the
//! `Camera` closes it. It is Android's own camera interface for native code (`libcamera2ndk.so`,
//! `libmediandk.so`), declared by hand in `ffi`, the one module of unsafe code; no Java, no
//! dependency, nothing drawn.
//!
//! What the app does:
//! - It asks the person for `android.permission.CAMERA`, which its manifest names; without it
//!   [`Error::NotAllowed`].
//! - It opens and drops the camera off its main thread: both wait for the camera service.
//! - It drops the camera when it leaves the front (`onPause`). Android takes a camera from an app that
//!   does not, which the closure hears as [`Event::Lost`]; the camera is dropped then as well, and
//!   opened again at the next `onResume`.

#![deny(unsafe_code)]

#[cfg(target_os = "android")]
#[allow(unsafe_code)]
mod ffi;
#[cfg(target_os = "android")]
mod open;

#[cfg(target_os = "android")]
pub use open::Camera;

/// One frame: how bright each pixel is (the Y of the camera's YUV), in rows from the top.
#[derive(Clone, Copy)]
pub struct Grey<'a> {
    bytes: &'a [u8],
    width: usize,
    height: usize,
    stride: usize,
    /// When it was taken, in nanoseconds of a clock of the camera's; it only rises.
    pub time_ns: i64,
}

impl<'a> Grey<'a> {
    /// A frame of `height` rows of `width` bytes, a row every `stride` bytes; `None` when `bytes`
    /// does not hold them (the last row may end with its last pixel).
    pub fn new(
        bytes: &'a [u8],
        (width, height): (usize, usize),
        stride: usize,
        time_ns: i64,
    ) -> Option<Self> {
        let need = stride.checked_mul(height.checked_sub(1)?)?;
        if width == 0 || width > stride || bytes.len() < need.checked_add(width)? {
            return None;
        }
        Some(Self {
            bytes,
            width,
            height,
            stride,
            time_ns,
        })
    }

    /// Pixels in a row.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Rows.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Bytes from one row's start to the next one's: at least [`Self::width`].
    pub fn stride(&self) -> usize {
        self.stride
    }

    /// The bytes as they are, with what lies between the rows.
    pub fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// The rows, from the top, each [`Self::width`] bytes.
    pub fn rows(&self) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.bytes
            .chunks(self.stride)
            .take(self.height)
            .filter_map(|row| row.get(..self.width))
    }
}

/// What a camera tells its closure.
pub enum Event<'a> {
    /// A frame. It is the newest there was: those that came while the closure was busy are let go.
    Frame(Grey<'a>),
    /// No frame comes any more; the camera is only to be dropped.
    Lost(Lost),
}

/// Why no frame comes any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lost {
    /// Android took the camera: another app with more claim to it, or this app left the front.
    Taken,
    /// The camera, or the service behind it, failed: Android's number for it.
    Failed(i32),
}

/// Where a camera looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    /// Away from the person.
    Back,
    /// At the person.
    Front,
    /// Anywhere: a camera beside the phone.
    External,
}

/// Which camera, and how large its frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want {
    /// Where it should look; another camera is opened when none looks there.
    pub facing: Facing,
    /// The least width and height of a frame, as the camera has them (lying). The smallest frames it
    /// offers that are as large are taken, or else the largest it has.
    pub size: (u32, u32),
}

/// Why no camera was opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The phone has none, or none that gives frames a program can read.
    None,
    /// The person has not let the app use the camera.
    NotAllowed,
    /// Another app has it.
    InUse,
    /// The phone's user or its policy has turned cameras off.
    Disabled,
    /// Android refused a step: its name and Android's number.
    Failed(&'static str, i32),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::None => f.write_str("no camera"),
            Self::NotAllowed => f.write_str("not allowed to use the camera"),
            Self::InUse => f.write_str("another app has the camera"),
            Self::Disabled => f.write_str("cameras are turned off"),
            Self::Failed(step, status) => write!(f, "{step} failed ({status})"),
        }
    }
}

impl std::error::Error for Error {}

/// Of `sizes`, the smallest at least as wide and as high as `want`, or else the largest.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn choose(sizes: &[(i32, i32)], want: (u32, u32)) -> Option<(i32, i32)> {
    let area = |&(w, h): &(i32, i32)| i64::from(w) * i64::from(h);
    let covers = |&(w, h): &(i32, i32)| {
        i64::from(w) >= i64::from(want.0) && i64::from(h) >= i64::from(want.1)
    };
    let sizes = || sizes.iter().copied().filter(|&(w, h)| w > 0 && h > 0);
    sizes()
        .filter(covers)
        .min_by_key(area)
        .or_else(|| sizes().max_by_key(area))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_holds_its_rows() {
        let bytes: Vec<u8> = (0..14).collect();
        let g = Grey::new(&bytes, (4, 3), 5, 7).unwrap();
        let rows: Vec<&[u8]> = g.rows().collect();
        assert_eq!(rows, [&bytes[0..4], &bytes[5..9], &bytes[10..14]]);
        for (bytes, size, stride) in [
            (&bytes[..13], (4, 3), 5),
            (&bytes[..], (6, 2), 5),
            (&bytes[..], (0, 3), 5),
            (&bytes[..], (4, 0), 5),
            (&bytes[..], (4, usize::MAX), 5),
        ] {
            assert!(Grey::new(bytes, size, stride, 0).is_none());
        }
    }

    #[test]
    fn the_smallest_that_is_large_enough() {
        let sizes = [(1920, 1080), (640, 480), (1280, 720), (320, 240), (0, 9)];
        assert_eq!(choose(&sizes, (640, 480)), Some((640, 480)));
        assert_eq!(choose(&sizes, (641, 480)), Some((1280, 720)));
        assert_eq!(choose(&sizes, (4000, 3000)), Some((1920, 1080)));
        assert_eq!(choose(&[], (1, 1)), None);
    }
}
