//! The window's part of what is called of Android's native interface: a window, and a frame of it. As [`crate::ffi`]
//! says it of the rest, each declaration names its header and its API level; these stand apart so that a test on the
//! build machine can put a window of its own behind them (`tests`, below).
//!
//! An `ANativeWindow` is reference-counted and may be used from any thread; [`Window`] holds one reference
//! (`ANativeWindow_acquire`) and gives it back when dropped.

#![allow(non_camel_case_types, non_snake_case)]

use std::ffi::c_void;
use std::ptr::NonNull;

#[cfg(target_os = "android")]
use android::*;
#[cfg(not(target_os = "android"))]
use tests::made_up::*;

/// Opaque: `ANativeWindow` (`android/native_window.h`).
pub(crate) enum ANativeWindow {}

/// `ARect` (`android/rect.h`, API 9).
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct ARect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// `ANativeWindow_Buffer` (`android/native_window.h`, API 9).
#[repr(C)]
struct ANativeWindow_Buffer {
    width: i32,
    height: i32,
    stride: i32,
    format: i32,
    bits: *mut c_void,
    reserved: [u32; 6],
}

/// `WINDOW_FORMAT_RGBA_8888` and `WINDOW_FORMAT_RGBX_8888` (`android/native_window.h`): four
/// bytes a pixel, red first.
const WINDOW_FORMAT_RGBA_8888: i32 = 1;
const WINDOW_FORMAT_RGBX_8888: i32 = 2;

/// All of them: `android/native_window.h`, API 9.
#[cfg(target_os = "android")]
mod android {
    use super::{ANativeWindow, ANativeWindow_Buffer, ARect};

    #[link(name = "android")]
    unsafe extern "C" {
        pub fn ANativeWindow_acquire(window: *mut ANativeWindow);
        pub fn ANativeWindow_release(window: *mut ANativeWindow);
        pub fn ANativeWindow_getWidth(window: *mut ANativeWindow) -> i32;
        pub fn ANativeWindow_getHeight(window: *mut ANativeWindow) -> i32;
        pub fn ANativeWindow_getFormat(window: *mut ANativeWindow) -> i32;
        pub fn ANativeWindow_setBuffersGeometry(
            window: *mut ANativeWindow,
            width: i32,
            height: i32,
            format: i32,
        ) -> i32;
        pub fn ANativeWindow_lock(
            window: *mut ANativeWindow,
            out: *mut ANativeWindow_Buffer,
            dirty: *mut ARect,
        ) -> i32;
        pub fn ANativeWindow_unlockAndPost(window: *mut ANativeWindow) -> i32;
    }
}

/// A window to draw into, four bytes a pixel: one reference to an `ANativeWindow`.
pub struct Window(NonNull<ANativeWindow>);

// SAFETY: an ANativeWindow is reference-counted and its calls are synchronised inside (it is a
// `Surface`); the reference this holds may be used and given back on any thread.
unsafe impl Send for Window {}

/// A window's size and format, as it says them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Geometry {
    /// Pixels across.
    pub width: i32,
    /// Rows.
    pub height: i32,
    /// `AHARDWAREBUFFER_FORMAT_*`: 1 is RGBA_8888, 2 RGBX_8888.
    pub format: i32,
}

/// Why a frame could not be had.
#[derive(Debug)]
#[non_exhaustive]
pub enum LockError {
    /// `ANativeWindow_lock` answered this status.
    Lock(i32),
    /// The buffer is not what the painter takes: its format, size or address, as given.
    Buffer {
        /// The buffer's format.
        format: i32,
        /// Its width.
        width: i32,
        /// Its height.
        height: i32,
        /// Its stride, in pixels.
        stride: i32,
    },
}

impl std::fmt::Display for LockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LockError::Lock(status) => write!(f, "ANativeWindow_lock answered {status}"),
            LockError::Buffer {
                format,
                width,
                height,
                stride,
            } => {
                write!(
                    f,
                    "a buffer of {width}x{height} stride {stride} format {format}, not four bytes a pixel in memory"
                )
            }
        }
    }
}

impl Window {
    /// The window a callback was given, with a reference of its own, and asked for buffers of its own size in
    /// `RGBX_8888`: an activity's has two bytes a pixel until then, and an app is not to have to know. What Android
    /// answered comes along. There is no other way to a [`Window`].
    ///
    /// # Safety
    /// `window` is null, or live for this call.
    pub(crate) unsafe fn given(window: *mut ANativeWindow) -> Option<(Window, Result<(), i32>)> {
        let window = NonNull::new(window)?;
        // SAFETY: live by the contract; the reference taken keeps it so. 0 by 0 keeps the window's size.
        let status = unsafe {
            ANativeWindow_acquire(window.as_ptr());
            ANativeWindow_setBuffersGeometry(window.as_ptr(), 0, 0, WINDOW_FORMAT_RGBX_8888)
        };
        let asked = if status == 0 { Ok(()) } else { Err(status) };
        Some((Window(window), asked))
    }

    /// The window itself, for a call of Android's that is declared elsewhere. The pointer is good
    /// only while this `Window` lives, and is not to be released: the reference stays this one's.
    pub fn raw(&self) -> *mut c_void {
        self.0.as_ptr().cast()
    }

    /// The window's size and format now.
    pub fn geometry(&self) -> Geometry {
        let w = self.0.as_ptr();
        // SAFETY: a live window (this holds a reference).
        unsafe {
            Geometry {
                width: ANativeWindow_getWidth(w),
                height: ANativeWindow_getHeight(w),
                format: ANativeWindow_getFormat(w),
            }
        }
    }

    /// Locks the next buffer for writing by the processor. It is posted when the frame is
    /// posted or dropped.
    pub fn lock(&mut self) -> Result<Frame<'_>, LockError> {
        self.lock_dirty(None)
    }

    /// Locks the next buffer as [`Window::lock`] does, for the app to write only `rows` of it
    /// again. Answers the rows it must write: those asked for, or more (all of them, when Android
    /// has no last frame of this size to keep the others from). The other rows hold what the last
    /// frame posted showed.
    pub fn lock_rows(
        &mut self,
        rows: std::ops::Range<u32>,
    ) -> Result<(Frame<'_>, std::ops::Range<u32>), LockError> {
        let whole = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
        let mut dirty = ARect {
            left: 0,
            top: whole(rows.start),
            right: self.geometry().width,
            bottom: whole(rows.end),
        };
        let frame = self.lock_dirty(Some(&mut dirty))?;
        let row = |v: i32| u32::try_from(v).unwrap_or(0);
        Ok((frame, row(dirty.top)..row(dirty.bottom)))
    }

    /// Locks the next buffer; `dirty`, in and out, is the part the app writes again.
    fn lock_dirty(&mut self, dirty: Option<&mut ARect>) -> Result<Frame<'_>, LockError> {
        let mut buffer = ANativeWindow_Buffer {
            width: 0,
            height: 0,
            stride: 0,
            format: 0,
            bits: std::ptr::null_mut(),
            reserved: [0; 6],
        };
        let dirty = dirty.map_or(std::ptr::null_mut(), std::ptr::from_mut);
        // SAFETY: a live window, a buffer description for the call to fill, and a dirty rect to
        // read and fill, or none.
        let status = unsafe { ANativeWindow_lock(self.0.as_ptr(), &mut buffer, dirty) };
        if status != 0 {
            return Err(LockError::Lock(status));
        }
        let bad = || LockError::Buffer {
            format: buffer.format,
            width: buffer.width,
            height: buffer.height,
            stride: buffer.stride,
        };
        let four_bytes = matches!(
            buffer.format,
            WINDOW_FORMAT_RGBA_8888 | WINDOW_FORMAT_RGBX_8888
        );
        let sizes = (
            usize::try_from(buffer.width),
            usize::try_from(buffer.height),
            usize::try_from(buffer.stride),
        );
        let len = match sizes {
            (Ok(w), Ok(h), Ok(s)) if w <= s => s.checked_mul(h),
            _ => None,
        };
        let aligned = buffer.bits.align_offset(align_of::<u32>()) == 0;
        match (len, four_bytes && aligned && !buffer.bits.is_null()) {
            (Some(len), true) => Ok(Frame {
                window: self,
                buffer,
                len,
            }),
            _ => {
                let error = bad();
                // SAFETY: the window was locked above; it must be unlocked.
                unsafe { ANativeWindow_unlockAndPost(self.0.as_ptr()) };
                Err(error)
            }
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: gives back the reference `acquire` took.
        unsafe { ANativeWindow_release(self.0.as_ptr()) };
    }
}

/// A locked buffer of a window: four bytes a pixel, red first.
pub struct Frame<'a> {
    window: &'a mut Window,
    buffer: ANativeWindow_Buffer,
    /// `stride × height`, checked when locked.
    len: usize,
}

impl Frame<'_> {
    /// The width shown, the rows and the stride (pixels from one row to the next), and the format.
    pub fn layout(&self) -> (usize, usize, usize, i32) {
        // Checked non-negative when locked.
        let size = |v: i32| usize::try_from(v).unwrap_or(0);
        (
            size(self.buffer.width),
            size(self.buffer.height),
            size(self.buffer.stride),
            self.buffer.format,
        )
    }

    /// The pixels: `height` rows of `stride`.
    pub fn pixels(&mut self) -> &mut [u32] {
        // SAFETY: while the window is locked, `bits` points at `stride × height` pixels of four
        // bytes, writable by this process and by nothing else; checked non-null and aligned
        // when locked. The slice borrows the frame, so it ends before the unlock.
        unsafe { std::slice::from_raw_parts_mut(self.buffer.bits.cast::<u32>(), self.len) }
    }

    /// Unlocks the buffer and queues it to be shown; answers Android's status.
    pub fn post(self) -> Result<(), i32> {
        let window = self.window.0.as_ptr();
        std::mem::forget(self);
        // SAFETY: the window is locked (by this frame, now gone).
        let status = unsafe { ANativeWindow_unlockAndPost(window) };
        if status == 0 { Ok(()) } else { Err(status) }
    }
}

impl Drop for Frame<'_> {
    fn drop(&mut self) {
        // SAFETY: the window is locked by this frame; there is no unlock that does not post.
        unsafe { ANativeWindow_unlockAndPost(self.window.0.as_ptr()) };
    }
}

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    use made_up::Made;

    use super::{LockError, WINDOW_FORMAT_RGBX_8888, Window};

    /// A window of the test's in Android's place, as far as is told of it here: it hands out buffers in the format
    /// that was last asked for, and an activity's begins with two bytes a pixel.
    pub(super) mod made_up {
        use std::ptr::null_mut;

        use super::super::{ANativeWindow, ANativeWindow_Buffer, ARect};

        /// `WINDOW_FORMAT_RGB_565`.
        const TWO_BYTES: i32 = 4;

        pub struct Made {
            pub references: i32,
            pub posted: u32,
            /// What it answers who asks for a format.
            pub answers: i32,
            format: i32,
            size: (i32, i32),
            memory: Vec<u32>,
        }

        impl Made {
            pub fn new() -> Made {
                Made {
                    references: 1,
                    posted: 0,
                    answers: 0,
                    format: TWO_BYTES,
                    size: (3, 2),
                    memory: vec![0; 8],
                }
            }

            pub fn as_androids(&mut self) -> *mut ANativeWindow {
                std::ptr::from_mut(self).cast()
            }
        }

        /// The window behind `window`, which a test made.
        unsafe fn made<'a>(window: *mut ANativeWindow) -> &'a mut Made {
            // SAFETY: the tests make no other, on one thread, and look at it only between calls.
            unsafe { &mut *window.cast::<Made>() }
        }

        pub unsafe fn ANativeWindow_acquire(window: *mut ANativeWindow) {
            // SAFETY: the test's window, by the contract of the call.
            unsafe { made(window) }.references += 1;
        }

        pub unsafe fn ANativeWindow_release(window: *mut ANativeWindow) {
            // SAFETY: the test's window, by the contract of the call.
            unsafe { made(window) }.references -= 1;
        }

        pub unsafe fn ANativeWindow_getWidth(window: *mut ANativeWindow) -> i32 {
            // SAFETY: the test's window, by the contract of the call.
            unsafe { made(window) }.size.0
        }

        pub unsafe fn ANativeWindow_getHeight(window: *mut ANativeWindow) -> i32 {
            // SAFETY: the test's window, by the contract of the call.
            unsafe { made(window) }.size.1
        }

        pub unsafe fn ANativeWindow_getFormat(window: *mut ANativeWindow) -> i32 {
            // SAFETY: the test's window, by the contract of the call.
            unsafe { made(window) }.format
        }

        pub unsafe fn ANativeWindow_setBuffersGeometry(
            window: *mut ANativeWindow,
            width: i32,
            height: i32,
            format: i32,
        ) -> i32 {
            // SAFETY: the test's window, by the contract of the call.
            let made = unsafe { made(window) };
            assert_eq!((width, height), (0, 0), "its own size");
            if made.answers == 0 {
                made.format = format;
            }
            made.answers
        }

        pub unsafe fn ANativeWindow_lock(
            window: *mut ANativeWindow,
            out: *mut ANativeWindow_Buffer,
            _dirty: *mut ARect,
        ) -> i32 {
            // SAFETY: the test's window, by the contract of the call.
            let made = unsafe { made(window) };
            let buffer = ANativeWindow_Buffer {
                width: made.size.0,
                height: made.size.1,
                stride: 4,
                format: made.format,
                bits: made.memory.as_mut_ptr().cast(),
                reserved: [0; 6],
            };
            // SAFETY: the caller's description, to be filled.
            unsafe { out.write(buffer) };
            0
        }

        pub unsafe fn ANativeWindow_unlockAndPost(window: *mut ANativeWindow) -> i32 {
            // SAFETY: the test's window, by the contract of the call.
            unsafe { made(window) }.posted += 1;
            0
        }

        // So that a null is told from a window.
        pub const NONE: *mut ANativeWindow = null_mut();
    }

    /// An app paints the window it is given and asks for nothing first: one that had to would show black, and
    /// only on a phone.
    #[test]
    fn a_window_comes_ready_to_be_painted() {
        let mut made = Made::new();
        let androids = made.as_androids();
        // SAFETY: a window the test made, which outlives this.
        let (mut window, asked) = unsafe { Window::given(androids) }.expect("a window");
        assert_eq!(asked, Ok(()));
        assert_eq!(window.raw(), androids.cast());
        let its = window.geometry();
        assert_eq!(
            (its.width, its.height, its.format),
            (3, 2, WINDOW_FORMAT_RGBX_8888)
        );
        let (mut frame, rows) = window.lock_rows(1..2).expect("four bytes a pixel");
        assert_eq!((frame.layout().2, rows), (4, 1..2));
        assert_eq!(frame.pixels().len(), 8);
        frame.pixels().fill(7);
        assert_eq!(frame.post(), Ok(()));
        drop(window);
        assert_eq!((made.posted, made.references), (1, 1));
    }

    #[test]
    fn a_window_that_keeps_another_format_is_refused_in_words() {
        let mut made = Made::new();
        made.answers = -22;
        // SAFETY: as above.
        let (mut window, asked) = unsafe { Window::given(made.as_androids()) }.expect("a window");
        assert_eq!(asked, Err(-22));
        let refused = window.lock().err().expect("two bytes a pixel");
        assert!(matches!(refused, LockError::Buffer { format: 4, .. }));
        drop(window);
        assert_eq!(
            (made.posted, made.references),
            (1, 1),
            "unlocked, and let go"
        );
        // SAFETY: null.
        assert!(unsafe { Window::given(made_up::NONE) }.is_none());
    }
}
