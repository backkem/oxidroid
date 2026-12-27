//! The crate's unsafe code, but for the window's part (`window.rs`): what it calls of Android's native interface, declared by hand, and the
//! safe surface over it.
//!
//! Every declaration names the header it is written from and the API level it appeared in; the layouts are
//! LP64. What was read of each, and under which licence: `LINEAGE.md`, at the repository's root.
//!
//! What is safe to rely on, and why:
//! - Android calls every `ANativeActivity` callback on the app's main thread, one at a time,
//!   between `ANativeActivity_onCreate` and the return of `onDestroy` (`native_activity.h`).
//!   The instance behind `activity->instance` is touched only there.
//! - An `AInputQueue` is valid until `onInputQueueDestroyed` returns. [`InputQueue`] is a lease on
//!   it: that callback does not return until every lease on the queue is dropped (it waits on the
//!   lease's gate), whatever the safe code does with it; a lease dropped while attached detaches.
//! - An `ALooper` is reference-counted; `ALooper_wake` may be called from any thread.
//! - An `AChoreographer` is the calling thread's, which must have a looper; a frame callback
//!   posted to it is called once, on that thread, from inside `ALooper_pollOnce`, which then
//!   answers `ALOOPER_POLL_CALLBACK` (`android/choreographer.h`, `android/looper.h`).

#![allow(non_camel_case_types, non_snake_case)]

use std::cell::Cell;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::marker::PhantomData;
use std::path::Path;
use std::ptr::NonNull;
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};
use std::time::Duration;

use crate::input::{Input, Passed, Phase};
use crate::life::{Born, Java, Life, Lifecycle, Make};
use crate::window::{ANativeWindow, ARect, Window};

// ---------------------------------------------------------------------------------------------
// The declarations.

/// `ANativeActivity` (`android/native_activity.h`, API 9). Android owns it.
#[repr(C)]
pub struct ANativeActivity {
    callbacks: *mut ANativeActivityCallbacks,
    vm: *mut c_void,
    env: *mut c_void,
    clazz: *mut c_void,
    internalDataPath: *const c_char,
    externalDataPath: *const c_char,
    sdkVersion: i32,
    instance: *mut c_void,
    assetManager: *mut AAssetManager,
    obbPath: *const c_char,
}

/// `ANativeActivityCallbacks` (`android/native_activity.h`, API 9): Android owns the table and
/// `ANativeActivity_onCreate` fills it; an empty slot is not called.
#[repr(C)]
struct ANativeActivityCallbacks {
    onStart: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
    onResume: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
    onSaveInstanceState:
        Option<unsafe extern "C" fn(*mut ANativeActivity, *mut usize) -> *mut c_void>,
    onPause: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
    onStop: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
    onDestroy: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
    onWindowFocusChanged: Option<unsafe extern "C" fn(*mut ANativeActivity, c_int)>,
    onNativeWindowCreated: Option<unsafe extern "C" fn(*mut ANativeActivity, *mut ANativeWindow)>,
    onNativeWindowResized: Option<unsafe extern "C" fn(*mut ANativeActivity, *mut ANativeWindow)>,
    onNativeWindowRedrawNeeded:
        Option<unsafe extern "C" fn(*mut ANativeActivity, *mut ANativeWindow)>,
    onNativeWindowDestroyed: Option<unsafe extern "C" fn(*mut ANativeActivity, *mut ANativeWindow)>,
    onInputQueueCreated: Option<unsafe extern "C" fn(*mut ANativeActivity, *mut AInputQueue)>,
    onInputQueueDestroyed: Option<unsafe extern "C" fn(*mut ANativeActivity, *mut AInputQueue)>,
    onContentRectChanged: Option<unsafe extern "C" fn(*mut ANativeActivity, *const ARect)>,
    onConfigurationChanged: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
    onLowMemory: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
}

/// Opaque: `AInputQueue` and `AInputEvent` (`android/input.h`), `ALooper` (`android/looper.h`), `AChoreographer`
/// (`android/choreographer.h`), `AConfiguration` (`android/configuration.h`), `AAssetManager`
/// (`android/asset_manager.h`).
enum AInputQueue {}
enum AInputEvent {}
enum ALooper {}
enum AChoreographer {}
#[cfg(feature = "timelines")]
enum AChoreographerFrameCallbackData {}
enum AConfiguration {}
enum AAssetManager {}

/// `ALOOPER_PREPARE_ALLOW_NON_CALLBACKS` and the negative answers of `ALooper_pollOnce`
/// (`android/looper.h`).
const ALOOPER_PREPARE_ALLOW_NON_CALLBACKS: c_int = 1;
const ALOOPER_POLL_WAKE: c_int = -1;
const ALOOPER_POLL_CALLBACK: c_int = -2;
const ALOOPER_POLL_TIMEOUT: c_int = -3;

/// `AINPUT_EVENT_TYPE_KEY`, `AINPUT_EVENT_TYPE_MOTION`, `AKEY_EVENT_ACTION_DOWN`,
/// `AMOTION_EVENT_ACTION_MASK`, `AMOTION_EVENT_ACTION_POINTER_INDEX_MASK` and `_SHIFT`
/// (`android/input.h`).
const AINPUT_EVENT_TYPE_KEY: i32 = 1;
const AINPUT_EVENT_TYPE_MOTION: i32 = 2;
const AKEY_EVENT_ACTION_DOWN: i32 = 0;
const AMOTION_EVENT_ACTION_MASK: i32 = 0xff;
const AMOTION_EVENT_ACTION_POINTER_INDEX_MASK: i32 = 0xff00;
const AMOTION_EVENT_ACTION_POINTER_INDEX_SHIFT: i32 = 8;

#[link(name = "android")]
unsafe extern "C" {

    // android/input.h, API 9.
    fn AInputQueue_attachLooper(
        queue: *mut AInputQueue,
        looper: *mut ALooper,
        ident: c_int,
        callback: *const c_void,
        data: *mut c_void,
    );
    fn AInputQueue_detachLooper(queue: *mut AInputQueue);
    fn AInputQueue_getEvent(queue: *mut AInputQueue, out: *mut *mut AInputEvent) -> i32;
    fn AInputQueue_preDispatchEvent(queue: *mut AInputQueue, event: *mut AInputEvent) -> i32;
    fn AInputQueue_finishEvent(queue: *mut AInputQueue, event: *mut AInputEvent, handled: c_int);
    fn AInputEvent_getType(event: *const AInputEvent) -> i32;
    fn AKeyEvent_getAction(event: *const AInputEvent) -> i32;
    fn AKeyEvent_getKeyCode(event: *const AInputEvent) -> i32;
    fn AMotionEvent_getAction(event: *const AInputEvent) -> i32;
    fn AMotionEvent_getPointerCount(event: *const AInputEvent) -> usize;
    fn AMotionEvent_getPointerId(event: *const AInputEvent, index: usize) -> i32;
    fn AMotionEvent_getX(event: *const AInputEvent, index: usize) -> f32;
    fn AMotionEvent_getY(event: *const AInputEvent, index: usize) -> f32;
    fn AMotionEvent_getEventTime(event: *const AInputEvent) -> i64;
    fn AMotionEvent_getHistorySize(event: *const AInputEvent) -> usize;
    fn AMotionEvent_getHistoricalEventTime(event: *const AInputEvent, index: usize) -> i64;
    fn AMotionEvent_getHistoricalX(event: *const AInputEvent, pointer: usize, index: usize) -> f32;
    fn AMotionEvent_getHistoricalY(event: *const AInputEvent, pointer: usize, index: usize) -> f32;

    // android/looper.h, API 9.
    fn ALooper_prepare(opts: c_int) -> *mut ALooper;
    fn ALooper_acquire(looper: *mut ALooper);
    fn ALooper_release(looper: *mut ALooper);
    fn ALooper_pollOnce(
        timeout_ms: c_int,
        fd: *mut c_int,
        events: *mut c_int,
        data: *mut *mut c_void,
    ) -> c_int;
    fn ALooper_wake(looper: *mut ALooper);

    // android/choreographer.h: getInstance API 24, postFrameCallback64 API 29.
    fn AChoreographer_getInstance() -> *mut AChoreographer;
    fn AChoreographer_postFrameCallback64(
        choreographer: *mut AChoreographer,
        callback: unsafe extern "C" fn(frame_time_nanos: i64, data: *mut c_void),
        data: *mut c_void,
    );

    // android/choreographer.h, API 33.
    #[cfg(feature = "timelines")]
    fn AChoreographer_postVsyncCallback(
        choreographer: *mut AChoreographer,
        callback: unsafe extern "C" fn(*const AChoreographerFrameCallbackData, *mut c_void),
        data: *mut c_void,
    );
    #[cfg(feature = "timelines")]
    fn AChoreographerFrameCallbackData_getFrameTimeNanos(
        data: *const AChoreographerFrameCallbackData,
    ) -> i64;
    #[cfg(feature = "timelines")]
    fn AChoreographerFrameCallbackData_getFrameTimelinesLength(
        data: *const AChoreographerFrameCallbackData,
    ) -> usize;
    #[cfg(feature = "timelines")]
    fn AChoreographerFrameCallbackData_getFrameTimelineDeadlineNanos(
        data: *const AChoreographerFrameCallbackData,
        index: usize,
    ) -> i64;
    #[cfg(feature = "timelines")]
    fn AChoreographerFrameCallbackData_getFrameTimelineExpectedPresentationTimeNanos(
        data: *const AChoreographerFrameCallbackData,
        index: usize,
    ) -> i64;

    // android/configuration.h, API 9.
    fn AConfiguration_new() -> *mut AConfiguration;
    fn AConfiguration_delete(config: *mut AConfiguration);
    fn AConfiguration_fromAssetManager(config: *mut AConfiguration, assets: *mut AAssetManager);
    fn AConfiguration_getDensity(config: *mut AConfiguration) -> i32;
}

#[link(name = "log")]
unsafe extern "C" {
    // android/log.h, API 3.
    fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}

/// `struct timespec` (LP64) and `CLOCK_THREAD_CPUTIME_ID` (`time.h`, Bionic's libc).
#[repr(C)]
struct timespec {
    tv_sec: i64,
    tv_nsec: i64,
}
const CLOCK_THREAD_CPUTIME_ID: c_int = 3;

unsafe extern "C" {
    // time.h (Bionic's libc), API 1.
    fn clock_gettime(clock: c_int, out: *mut timespec) -> c_int;
    // C's own.
    fn malloc(size: usize) -> *mut c_void;
    // sys/system_properties.h (Bionic's libc), API 3.
    fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
    // android/set_abort_message.h (Bionic's libc), API 21, as Rust's own `panic_abort` declares it.
    #[cfg(panic = "unwind")]
    fn android_set_abort_message(message: *const c_char);
}

// ---------------------------------------------------------------------------------------------
// The safe surface: the log.

/// The tag of every line logged, once the app said it.
static TAG: OnceLock<&'static CStr> = std::sync::OnceLock::new();

/// The tag until the app says its own.
const NO_TAG: &CStr = c"oxidroid";

/// Sets the tag of every line logged from now on; only the first call counts.
pub fn set_tag(tag: &'static CStr) {
    let _ = TAG.set(tag);
}

/// A log priority (`android_LogPriority`, `android/log.h`).
#[derive(Clone, Copy, Debug)]
#[repr(i32)]
pub enum Priority {
    /// `ANDROID_LOG_INFO`.
    Info = 4,
    /// `ANDROID_LOG_WARN`.
    Warn = 5,
    /// `ANDROID_LOG_ERROR`.
    Error = 6,
    /// `ANDROID_LOG_FATAL`.
    Fatal = 7,
}

/// Writes `text` to Android's log under the app's tag ([`set_tag`]). A NUL in it is written as `\0`.
pub fn log(priority: Priority, text: &str) {
    let text = CString::new(text.replace('\0', "\\0")).unwrap_or_default();
    // SAFETY: two NUL-terminated strings that outlive the call; liblog is thread-safe.
    unsafe {
        __android_log_write(
            priority as c_int,
            TAG.get().copied().unwrap_or(NO_TAG).as_ptr(),
            text.as_ptr(),
        )
    };
}

/// Ends the process as a panic does that aborts: Android keeps `words` with how it ended.
#[cfg(panic = "unwind")]
pub fn abort(words: &str) -> ! {
    let words = CString::new(words.replace('\0', "\\0")).unwrap_or_default();
    // SAFETY: a NUL-terminated string, which Bionic copies; any thread may say it.
    unsafe { android_set_abort_message(words.as_ptr()) };
    std::process::abort()
}

/// The processor time the calling thread has used, in ns; 0 when the clock cannot be read.
pub fn thread_cpu_ns() -> u64 {
    let mut t = timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: a clock Bionic knows and a timespec for the call to fill.
    if unsafe { clock_gettime(CLOCK_THREAD_CPUTIME_ID, &mut t) } != 0 {
        return 0;
    }
    let secs = u64::try_from(t.tv_sec).unwrap_or(0);
    let nanos = u64::try_from(t.tv_nsec).unwrap_or(0);
    secs.saturating_mul(1_000_000_000).saturating_add(nanos)
}

/// `struct tm` (`time.h`, Bionic's libc, LP64).
#[repr(C)]
struct tm {
    tm_sec: c_int,
    tm_min: c_int,
    tm_hour: c_int,
    tm_mday: c_int,
    tm_mon: c_int,
    tm_year: c_int,
    tm_wday: c_int,
    tm_yday: c_int,
    tm_isdst: c_int,
    tm_gmtoff: i64,
    tm_zone: *const c_char,
}

unsafe extern "C" {
    // time.h, API 1.
    fn tzset();
    fn localtime_r(time: *const i64, out: *mut tm) -> *mut tm;
}

/// How many seconds the phone's clock on the wall is ahead of UTC at `at`, in seconds of the epoch, by the
/// time zone the phone is set to now; 0 if the system does not say.
pub fn seconds_east(at: i64) -> i64 {
    // SAFETY: a struct of integers and a pointer nobody follows, for which zeroes are values.
    let mut out: tm = unsafe { std::mem::zeroed() };
    // SAFETY: Bionic's own calls, which take its lock on the zone (it keeps no `TZ` of the app's, which sets
    // none); a time to read and a struct for the call to fill, both the caller's.
    let filled = unsafe {
        tzset();
        localtime_r(&at, &mut out)
    };
    match filled.is_null() {
        true => 0,
        false => out.tm_gmtoff,
    }
}

/// A system property's value, or `None` when it is unset or empty.
pub fn property(name: &CStr) -> Option<String> {
    // PROP_VALUE_MAX (sys/system_properties.h) is 92, the NUL included.
    let mut value = [0 as c_char; 92];
    // SAFETY: a NUL-terminated name, and a buffer of PROP_VALUE_MAX bytes, which the call fills
    // with at most that many, NUL included.
    let n = unsafe { __system_property_get(name.as_ptr(), value.as_mut_ptr()) };
    if n <= 0 {
        return None;
    }
    // SAFETY: the call wrote a NUL-terminated string into the buffer.
    let value = unsafe { CStr::from_ptr(value.as_ptr()) };
    Some(value.to_string_lossy().into_owned())
}

// ---------------------------------------------------------------------------------------------
// The looper and the input queue.

/// The calling thread's looper (`ALooper_prepare`). Not `Send`: it is the thread's.
pub struct Looper {
    looper: NonNull<ALooper>,
    _thread: PhantomData<*const ()>,
}

/// What a poll of the looper gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Poll {
    /// Woken by [`Waker::wake`].
    Wake,
    /// The time ran out.
    Timeout,
    /// A callback of the looper's ran (the choreographer's frame callback).
    Callback,
    /// The source attached with this identifier is ready.
    Ready(i32),
    /// Anything else (an error), with its number.
    Other(i32),
}

impl Looper {
    /// The calling thread's looper, made if it has none.
    pub fn prepare() -> Option<Looper> {
        // SAFETY: no precondition; the answer is the thread's looper.
        let looper = NonNull::new(unsafe { ALooper_prepare(ALOOPER_PREPARE_ALLOW_NON_CALLBACKS) })?;
        // SAFETY: a live looper; this reference is given back on drop.
        unsafe { ALooper_acquire(looper.as_ptr()) };
        Some(Looper {
            looper,
            _thread: PhantomData,
        })
    }

    /// Waits up to `timeout_ms` (forever if negative) for a source or a wake.
    pub fn poll(&self, timeout_ms: i32) -> Poll {
        // SAFETY: called on the looper's own thread (this is not Send); the out-parameters may be
        // null.
        let n = unsafe {
            ALooper_pollOnce(
                timeout_ms,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        match n {
            ALOOPER_POLL_WAKE => Poll::Wake,
            ALOOPER_POLL_TIMEOUT => Poll::Timeout,
            ALOOPER_POLL_CALLBACK => Poll::Callback,
            n if n >= 0 => Poll::Ready(n),
            n => Poll::Other(n),
        }
    }

    /// A handle that wakes this looper from any thread.
    pub fn waker(&self) -> Waker {
        // SAFETY: a live looper; the waker's reference is given back on its drop.
        unsafe { ALooper_acquire(self.looper.as_ptr()) };
        Waker(self.looper)
    }
}

impl Drop for Looper {
    fn drop(&mut self) {
        // SAFETY: gives back the reference `prepare` took.
        unsafe { ALooper_release(self.looper.as_ptr()) };
    }
}

/// Wakes a looper from any thread.
pub struct Waker(NonNull<ALooper>);

// SAFETY: ALooper_wake and ALooper_release may be called from any thread (`android/looper.h`).
unsafe impl Send for Waker {}
// SAFETY: as above; `wake` takes `&self` and the looper synchronises inside.
unsafe impl Sync for Waker {}

impl Waker {
    /// Wakes the looper's poll.
    pub fn wake(&self) {
        // SAFETY: a live looper (this holds a reference).
        unsafe { ALooper_wake(self.0.as_ptr()) };
    }
}

impl Drop for Waker {
    fn drop(&mut self) {
        // SAFETY: gives back the reference `waker` took.
        unsafe { ALooper_release(self.0.as_ptr()) };
    }
}

// ---------------------------------------------------------------------------------------------
// The frame callback.

thread_local! {
    /// The time of the frame the choreographer last called back for, not yet taken: set by the
    /// callback, which runs on the looper's thread, inside its poll.
    static FRAME: Cell<Option<i64>> = const { Cell::new(None) };
}

#[cfg(feature = "timelines")]
thread_local! {
    /// The timelines of that frame, where it was asked for with them.
    static TIMELINES: Cell<Vec<Timeline>> = const { Cell::new(Vec::new()) };
}

/// A way that a frame may take to the display, as Android reckons it; in ns of the monotonic clock.
#[cfg(feature = "timelines")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Timeline {
    /// By when the frame must be handed over, drawn, to go this way.
    pub deadline: i64,
    /// When it is then expected on the display.
    pub shown: i64,
}

/// The calling thread's choreographer: frame callbacks, timed to the display. Not `Send`: it is
/// the thread's, and its callback is called there.
pub struct Choreographer {
    choreographer: NonNull<AChoreographer>,
    _thread: PhantomData<*const ()>,
}

/// The frame callback: notes the frame's time for [`Choreographer::take_frame`].
unsafe extern "C" fn on_frame(frame_time_nanos: i64, _data: *mut c_void) {
    FRAME.with(|frame| frame.set(Some(frame_time_nanos)));
}

/// The same, with the frame's timelines for [`Choreographer::take_timelines`].
#[cfg(feature = "timelines")]
unsafe extern "C" fn on_vsync(data: *const AChoreographerFrameCallbackData, _: *mut c_void) {
    // SAFETY: Android's data, which is valid during the callback; an index is below the length it says.
    let (at, timelines) = unsafe {
        let timelines =
            (0..AChoreographerFrameCallbackData_getFrameTimelinesLength(data)).map(|index| {
                Timeline {
                deadline: AChoreographerFrameCallbackData_getFrameTimelineDeadlineNanos(
                    data, index,
                ),
                shown:
                    AChoreographerFrameCallbackData_getFrameTimelineExpectedPresentationTimeNanos(
                        data, index,
                    ),
            }
            });
        let timelines = timelines.collect();
        (
            AChoreographerFrameCallbackData_getFrameTimeNanos(data),
            timelines,
        )
    };
    FRAME.with(|frame| frame.set(Some(at)));
    TIMELINES.with(|of| of.set(timelines));
}

impl Choreographer {
    /// The choreographer of the calling thread, which has a looper (the borrow says so).
    pub fn instance(_looper: &Looper) -> Option<Choreographer> {
        // SAFETY: called on a thread with a looper (the borrowed one is this thread's: a Looper is
        // not Send); the answer is the thread's choreographer, which lives as long as the thread.
        let choreographer = NonNull::new(unsafe { AChoreographer_getInstance() })?;
        Some(Choreographer {
            choreographer,
            _thread: PhantomData,
        })
    }

    /// Asks for one callback at the next frame; [`Choreographer::take_frame`] then gives its time
    /// after the looper's poll that ran it.
    pub fn post_frame(&self) {
        // SAFETY: the thread's choreographer; a callback that touches only this thread's own
        // state, and no data pointer.
        unsafe {
            AChoreographer_postFrameCallback64(
                self.choreographer.as_ptr(),
                on_frame,
                std::ptr::null_mut(),
            )
        };
    }

    /// The same, and [`Choreographer::take_timelines`] gives the ways it may take.
    #[cfg(feature = "timelines")]
    pub fn post_frame_with_timelines(&self) {
        // SAFETY: as in `post_frame`.
        unsafe {
            AChoreographer_postVsyncCallback(
                self.choreographer.as_ptr(),
                on_vsync,
                std::ptr::null_mut(),
            )
        };
    }

    /// The timelines of the frame that [`Choreographer::take_frame`] gave, the earliest first; none if it was not asked
    /// for with them.
    #[cfg(feature = "timelines")]
    pub fn take_timelines(&self) -> Vec<Timeline> {
        TIMELINES.with(Cell::take)
    }

    /// The time of the frame called back for since the last take, in ns of the monotonic clock.
    pub fn take_frame(&self) -> Option<i64> {
        FRAME.with(Cell::take)
    }
}

// ---------------------------------------------------------------------------------------------
// The input queue.

/// Whether every lease on an input queue has been dropped.
#[derive(Default)]
struct Gate {
    released: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    fn release(&self) {
        *self.released.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.changed.notify_all();
    }

    fn wait_released(&self) {
        let mut released = self.released.lock().unwrap_or_else(PoisonError::into_inner);
        while !*released {
            released = self
                .changed
                .wait(released)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// A lease on the activity's input queue: valid until dropped, because `onInputQueueDestroyed`
/// waits for that.
pub struct InputQueue {
    queue: NonNull<AInputQueue>,
    attached: bool,
    gate: Arc<Gate>,
}

// SAFETY: the queue is valid until the lease is dropped (above), and its calls may be made from
// the thread whose looper it is attached to, which is the thread that holds the lease.
unsafe impl Send for InputQueue {}

impl InputQueue {
    /// Attaches the queue to `looper`, the calling thread's, under `ident`: a poll then answers
    /// `Poll::Ready(ident)` when events wait.
    pub fn attach(&mut self, looper: &Looper, ident: i32) {
        if self.attached {
            // SAFETY: a live queue, attached.
            unsafe { AInputQueue_detachLooper(self.queue.as_ptr()) };
        }
        // SAFETY: a live queue and a live looper of this thread; no callback, so the looper's poll
        // answers the identifier.
        unsafe {
            AInputQueue_attachLooper(
                self.queue.as_ptr(),
                looper.looper.as_ptr(),
                ident,
                std::ptr::null(),
                std::ptr::null_mut(),
            )
        };
        self.attached = true;
    }

    /// Takes every waiting event, gives each to `handle`, and tells Android whether it was
    /// handled. An event the input method takes first is not given.
    pub fn drain(&mut self, mut handle: impl FnMut(&Input) -> bool) {
        self.drain_passed(|input, _| handle(input));
    }

    /// The same, with where a finger that moved was on its way, the earliest first. Android says the moves of all
    /// fingers in one event; here each is told of by itself, the gesture's first before the others, and the way of
    /// the first alone.
    pub fn drain_passed(&mut self, mut handle: impl FnMut(&Input, &[Passed]) -> bool) {
        let mut passed = Vec::new();
        let queue = self.queue.as_ptr();
        loop {
            let mut event = std::ptr::null_mut();
            // SAFETY: a live queue; the call fills `event` when it answers 0 or more.
            if unsafe { AInputQueue_getEvent(queue, &mut event) } < 0 || event.is_null() {
                return;
            }
            // SAFETY: an event just taken from the queue; a non-zero answer means the input method
            // has it and will finish it.
            if unsafe { AInputQueue_preDispatchEvent(queue, event) } != 0 {
                continue;
            }
            // SAFETY: an event taken and not yet finished.
            let input = unsafe { read_event(event) };
            // SAFETY: the same.
            unsafe { read_passed(event, &mut passed) };
            let mut handled = handle(&input, &passed);
            // SAFETY: the same.
            for other in unsafe { others_moved(event) } {
                handled |= handle(&other, &[]);
            }
            // SAFETY: finishes the event taken above, once.
            unsafe { AInputQueue_finishEvent(queue, event, c_int::from(handled)) };
        }
    }
}

impl Drop for InputQueue {
    fn drop(&mut self) {
        if self.attached {
            // SAFETY: a live queue, attached; the lease is not yet released.
            unsafe { AInputQueue_detachLooper(self.queue.as_ptr()) };
        }
        self.gate.release();
    }
}

/// Puts into `passed` where the event's first pointer was before, if it is a move.
///
/// # Safety
/// `event` is an event taken from a queue and not yet finished.
unsafe fn read_passed(event: *mut AInputEvent, passed: &mut Vec<Passed>) {
    passed.clear();
    // SAFETY: per the function's contract, for every call below; each is made on a motion event
    // with a pointer, and for its places before the last.
    unsafe {
        if AInputEvent_getType(event) == AINPUT_EVENT_TYPE_MOTION
            && AMotionEvent_getAction(event) & AMOTION_EVENT_ACTION_MASK == 2
            && AMotionEvent_getPointerCount(event) > 0
        {
            passed.extend((0..AMotionEvent_getHistorySize(event)).map(|i| Passed {
                x: AMotionEvent_getHistoricalX(event, 0, i),
                y: AMotionEvent_getHistoricalY(event, 0, i),
                at: uptime(AMotionEvent_getHistoricalEventTime(event, i)),
            }));
        }
    }
}

/// The moves of the fingers after the first, if the event is a move: [`read_event`] tells of the first.
///
/// # Safety
/// `event` is an event taken from a queue and not yet finished.
unsafe fn others_moved(event: *mut AInputEvent) -> Vec<Input> {
    // SAFETY: per the function's contract, for every call below; each index is below the pointer count.
    unsafe {
        if AInputEvent_getType(event) != AINPUT_EVENT_TYPE_MOTION
            || AMotionEvent_getAction(event) & AMOTION_EVENT_ACTION_MASK != 2
        {
            return Vec::new();
        }
        let pointers = AMotionEvent_getPointerCount(event);
        let one = |index| Input::Touch {
            phase: Phase::Move,
            pointer: AMotionEvent_getPointerId(event, index),
            pointers,
            x: AMotionEvent_getX(event, index),
            y: AMotionEvent_getY(event, index),
            at: uptime(AMotionEvent_getEventTime(event)),
        };
        (1..pointers).map(one).collect()
    }
}

/// An event's time: nanoseconds of the clock that goes on while the device is awake.
fn uptime(ns: i64) -> Duration {
    Duration::from_nanos(u64::try_from(ns).unwrap_or(0))
}

/// What an event says.
///
/// # Safety
/// `event` is an event taken from a queue and not yet finished.
unsafe fn read_event(event: *mut AInputEvent) -> Input {
    // SAFETY: per the function's contract, for every call below; the pointer index is below the
    // pointer count where it is used.
    unsafe {
        match AInputEvent_getType(event) {
            AINPUT_EVENT_TYPE_KEY => Input::Key {
                down: AKeyEvent_getAction(event) == AKEY_EVENT_ACTION_DOWN,
                code: AKeyEvent_getKeyCode(event),
            },
            AINPUT_EVENT_TYPE_MOTION => {
                let action = AMotionEvent_getAction(event);
                let pointers = AMotionEvent_getPointerCount(event);
                let index = ((action & AMOTION_EVENT_ACTION_POINTER_INDEX_MASK)
                    >> AMOTION_EVENT_ACTION_POINTER_INDEX_SHIFT)
                    as usize;
                if pointers == 0 {
                    return Input::Other(AINPUT_EVENT_TYPE_MOTION);
                }
                let index = index.min(pointers - 1);
                let phase = match action & AMOTION_EVENT_ACTION_MASK {
                    0 => Phase::Down,
                    1 => Phase::Up,
                    2 => Phase::Move,
                    3 => Phase::Cancel,
                    5 => Phase::PointerDown,
                    6 => Phase::PointerUp,
                    n => Phase::Other(n),
                };
                Input::Touch {
                    phase,
                    pointer: AMotionEvent_getPointerId(event, index),
                    pointers,
                    x: AMotionEvent_getX(event, index),
                    y: AMotionEvent_getY(event, index),
                    at: uptime(AMotionEvent_getEventTime(event)),
                }
            }
            other => Input::Other(other),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The entry point and the callbacks: each turns Android's call into a safe one of [`Life`]'s.

/// What the activity's `instance` points at: the app's [`Life`], and the gate of the input queue leased
/// out, if any.
struct Instance {
    life: Box<dyn Life>,
    queue_gate: Option<Arc<Gate>>,
}

/// The screen's density in dots per inch (`ACONFIGURATION_DENSITY_*`; 160 is one pixel to the
/// logical pixel), from the activity's configuration; 0 when it cannot be read.
fn density(assets: *mut AAssetManager) -> i32 {
    if assets.is_null() {
        return 0;
    }
    // SAFETY: no precondition; the answer is a new configuration of ours, or null.
    let Some(config) = NonNull::new(unsafe { AConfiguration_new() }) else {
        return 0;
    };
    // SAFETY: a configuration of ours, and the activity's asset manager, live while its callback
    // runs (this is called from onCreate); the configuration is deleted once, here.
    unsafe {
        AConfiguration_fromAssetManager(config.as_ptr(), assets);
        let density = AConfiguration_getDensity(config.as_ptr());
        AConfiguration_delete(config.as_ptr());
        density
    }
}

/// An activity's beginning: makes its [`Life`] by `make`, and has the activity's callbacks go there. What
/// `NativeActivity` calls in an app's library passes on to this ([`crate::activity`]; or an entry of the app's
/// own, whose name the manifest gives as the meta-data `android.app.func_name`).
///
/// # Safety
/// Called on the main thread with what Android gave the entry (`ANativeActivity_createFunc`,
/// `android/native_activity.h`), before the entry returns.
pub unsafe fn on_create(
    activity: *mut ANativeActivity,
    saved: *mut c_void,
    saved_len: usize,
    make: Make,
) {
    // SAFETY: per the function's contract.
    let Some(activity) = (unsafe { activity.as_mut() }) else {
        return;
    };
    let saved = match saved.is_null() {
        true => &[],
        // SAFETY: as many bytes as Android says, there for the length of this call.
        false => unsafe { std::slice::from_raw_parts(saved.cast::<u8>(), saved_len) },
    };
    // SAFETY: Android's path is null or a string that ends with a NUL, and lives as long as the activity.
    let files = (!activity.internalDataPath.is_null())
        .then(|| unsafe { CStr::from_ptr(activity.internalDataPath) });
    let life = make(Born {
        sdk: activity.sdkVersion,
        density: density(activity.assetManager),
        saved,
        files: files.and_then(|path| path.to_str().ok()).map(Path::new),
        java: Java {
            env: activity.env,
            activity: activity.clazz,
            call: PhantomData,
        },
    });
    let instance = Box::new(Instance {
        life,
        queue_gate: None,
    });
    activity.instance = Box::into_raw(instance).cast();
    // SAFETY: the table Android gave for this activity.
    let Some(callbacks) = (unsafe { activity.callbacks.as_mut() }) else {
        return;
    };
    callbacks.onStart = Some(on_start);
    callbacks.onResume = Some(on_resume);
    callbacks.onSaveInstanceState = Some(on_save_instance_state);
    callbacks.onPause = Some(on_pause);
    callbacks.onStop = Some(on_stop);
    callbacks.onDestroy = Some(on_destroy);
    callbacks.onWindowFocusChanged = Some(on_window_focus_changed);
    callbacks.onNativeWindowCreated = Some(on_native_window_created);
    callbacks.onNativeWindowResized = Some(on_native_window_resized);
    callbacks.onNativeWindowRedrawNeeded = Some(on_native_window_redraw_needed);
    callbacks.onNativeWindowDestroyed = Some(on_native_window_destroyed);
    callbacks.onInputQueueCreated = Some(on_input_queue_created);
    callbacks.onInputQueueDestroyed = Some(on_input_queue_destroyed);
    callbacks.onContentRectChanged = Some(on_content_rect_changed);
    callbacks.onConfigurationChanged = Some(on_configuration_changed);
    callbacks.onLowMemory = Some(on_low_memory);
}

/// The instance behind a callback's activity.
///
/// # Safety
/// Called from a callback, on the main thread, with the activity Android passed it.
unsafe fn instance<'a>(activity: *mut ANativeActivity) -> Option<&'a mut Instance> {
    // SAFETY: the activity is live for the callback; `instance` is ours (set in onCreate, taken
    // back in onDestroy), and only the main thread touches it, one callback at a time.
    unsafe { activity.as_ref()?.instance.cast::<Instance>().as_mut() }
}

macro_rules! lifecycle {
    ($name:ident, $event:expr) => {
        unsafe extern "C" fn $name(activity: *mut ANativeActivity) {
            // SAFETY: a callback's activity.
            if let Some(instance) = unsafe { instance(activity) } {
                instance.life.lifecycle($event);
            }
        }
    };
}

lifecycle!(on_start, Lifecycle::Start);
lifecycle!(on_resume, Lifecycle::Resume);
lifecycle!(on_pause, Lifecycle::Pause);
lifecycle!(on_stop, Lifecycle::Stop);
lifecycle!(on_configuration_changed, Lifecycle::ConfigurationChanged);
lifecycle!(on_low_memory, Lifecycle::LowMemory);

unsafe extern "C" fn on_save_instance_state(
    activity: *mut ANativeActivity,
    out_len: *mut usize,
) -> *mut c_void {
    let mut state = Vec::new();
    // SAFETY: a callback's activity.
    if let Some(instance) = unsafe { instance(activity) } {
        instance.life.lifecycle(Lifecycle::SaveInstanceState);
        state = instance.life.saved();
    }
    let given = match state.is_empty() {
        true => std::ptr::null_mut(),
        // SAFETY: C's own malloc, whose answer is null or that many bytes; Android frees them.
        false => unsafe { malloc(state.len()) },
    };
    let len = if given.is_null() { 0 } else { state.len() };
    // SAFETY: `len` bytes of the state, into the room just made for them, or none.
    unsafe { std::ptr::copy_nonoverlapping(state.as_ptr(), given.cast::<u8>(), len) };
    // SAFETY: Android passes where to write the state's length.
    if let Some(out) = unsafe { out_len.as_mut() } {
        *out = len;
    }
    given
}

unsafe extern "C" fn on_destroy(activity: *mut ANativeActivity) {
    // SAFETY: a callback's activity; its instance is taken back here, the last callback.
    let Some(activity) = (unsafe { activity.as_mut() }) else {
        return;
    };
    let instance =
        std::mem::replace(&mut activity.instance, std::ptr::null_mut()).cast::<Instance>();
    if instance.is_null() {
        return;
    }
    // SAFETY: made by Box::into_raw in onCreate, and taken back once.
    let instance = unsafe { Box::from_raw(instance) };
    instance.life.destroy();
}

unsafe extern "C" fn on_window_focus_changed(activity: *mut ANativeActivity, focused: c_int) {
    // SAFETY: a callback's activity.
    if let Some(instance) = unsafe { instance(activity) } {
        instance.life.focus(focused != 0);
    }
}

unsafe extern "C" fn on_native_window_created(
    activity: *mut ANativeActivity,
    window: *mut ANativeWindow,
) {
    // SAFETY: a callback's activity.
    if let (Some(instance), Some((window, asked))) = (unsafe { instance(activity) }, unsafe {
        Window::given(window)
    }) {
        if let Err(status) = asked {
            log(
                Priority::Error,
                &format!("the window refused four bytes a pixel: {status}"),
            );
        }
        instance.life.window_created(window);
    }
}

unsafe extern "C" fn on_native_window_resized(
    activity: *mut ANativeActivity,
    _window: *mut ANativeWindow,
) {
    // SAFETY: a callback's activity.
    if let Some(instance) = unsafe { instance(activity) } {
        instance.life.window_resized();
    }
}

unsafe extern "C" fn on_native_window_redraw_needed(
    activity: *mut ANativeActivity,
    _window: *mut ANativeWindow,
) {
    // SAFETY: a callback's activity.
    if let Some(instance) = unsafe { instance(activity) } {
        instance.life.redraw_needed();
    }
}

unsafe extern "C" fn on_native_window_destroyed(
    activity: *mut ANativeActivity,
    _window: *mut ANativeWindow,
) {
    // SAFETY: a callback's activity.
    if let Some(instance) = unsafe { instance(activity) } {
        instance.life.window_destroyed();
    }
}

unsafe extern "C" fn on_input_queue_created(
    activity: *mut ANativeActivity,
    queue: *mut AInputQueue,
) {
    // SAFETY: a callback's activity.
    let (Some(instance), Some(queue)) = (unsafe { instance(activity) }, NonNull::new(queue)) else {
        return;
    };
    let gate = Arc::new(Gate::default());
    instance.queue_gate = Some(gate.clone());
    instance.life.input_queue_created(InputQueue {
        queue,
        attached: false,
        gate,
    });
}

unsafe extern "C" fn on_input_queue_destroyed(
    activity: *mut ANativeActivity,
    _queue: *mut AInputQueue,
) {
    // SAFETY: a callback's activity.
    let Some(instance) = (unsafe { instance(activity) }) else {
        return;
    };
    instance.life.input_queue_destroyed();
    // The queue is Android's again only once no lease on it is left.
    if let Some(gate) = instance.queue_gate.take() {
        gate.wait_released();
    }
}

unsafe extern "C" fn on_content_rect_changed(activity: *mut ANativeActivity, rect: *const ARect) {
    // SAFETY: a callback's activity, and the rect it passes for the call.
    let (Some(instance), Some(rect)) = (unsafe { instance(activity) }, unsafe { rect.as_ref() })
    else {
        return;
    };
    instance
        .life
        .content_rect([rect.left, rect.top, rect.right, rect.bottom]);
}
