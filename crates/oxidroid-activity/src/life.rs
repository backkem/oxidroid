//! What Android tells an activity, as safe calls: each callback of `NativeActivity` is
//! one of [`Life`]'s, on the app's main thread, which none may keep waiting
//! longer than it says.

use std::ffi::c_void;
use std::marker::PhantomData;
use std::path::Path;

use crate::ffi::InputQueue;
use crate::window::Window;

/// An activity as Java has it, for a runtime that calls Java (`oxidroid-jni`). Only the entry makes one, from what
/// Android gave it, and it lasts for that call, on the main thread: so whoever is handed one may trust it.
#[derive(Clone, Copy, Debug)]
pub struct Java<'a> {
    pub(crate) env: *mut c_void,
    pub(crate) activity: *mut c_void,
    pub(crate) call: PhantomData<&'a ()>,
}

impl Java<'_> {
    /// The main thread's `JNIEnv`, which lasts as long as the thread does.
    pub fn env(&self) -> *mut c_void {
        self.env
    }

    /// The `NativeActivity`, a reference that lasts until [`Life::destroy`] returns. Kept for another thread, or
    /// longer, it is a global reference of the keeper's own.
    pub fn activity(&self) -> *mut c_void {
        self.activity
    }
}

/// What an activity is made with.
#[derive(Clone, Copy, Debug)]
pub struct Born<'a> {
    /// The system's version, as its API level.
    pub sdk: i32,
    /// The screen's dots per inch; 0 when it cannot be read.
    pub density: i32,
    /// What [`Life::saved`] gave when Android ended the activity out of sight; else empty.
    pub saved: &'a [u8],
    /// The app's own directory: nobody else reads it, and Android keeps it while the app is installed.
    pub files: Option<&'a Path>,
    /// The activity as Java has it.
    pub java: Java<'a>,
}

/// Makes what an activity's callbacks are given to.
pub type Make = fn(Born<'_>) -> Box<dyn Life>;

/// A callback of the activity's life that carries nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lifecycle {
    /// `onStart`.
    Start,
    /// `onResume`.
    Resume,
    /// `onPause`.
    Pause,
    /// `onStop`.
    Stop,
    /// `onSaveInstanceState`: [`Life::saved`] is asked next.
    SaveInstanceState,
    /// `onConfigurationChanged`.
    ConfigurationChanged,
    /// `onLowMemory`.
    LowMemory,
}

/// One activity, from its `onCreate` to its `onDestroy`.
///
/// What an app may leave alone does nothing here: the callbacks that only tell it something. The others have no
/// body, because an app that ignores one is at fault, each in the way it says.
pub trait Life {
    /// `onNativeWindowCreated`: there is something to draw into, and nothing is on the screen before it is drawn.
    fn window_created(&self, window: Window);

    /// `onNativeWindowResized`: what is on the screen has the old size until it is drawn again.
    fn window_resized(&self);

    /// `onNativeWindowRedrawNeeded`: returns once the frame is drawn, for Android shows the window after it,
    /// whatever is in it.
    fn redraw_needed(&self);

    /// `onNativeWindowDestroyed`: returns once the window is let go. Android takes the surface back after it, and a
    /// thread that still draws draws into what is gone.
    fn window_destroyed(&self);

    /// `onInputQueueCreated`: touches and keys come here. Android holds an app that does not take them off the
    /// queue for hung, and offers the user to close it: one that wants none drains them all the same.
    fn input_queue_created(&self, queue: InputQueue);

    /// `onInputQueueDestroyed`: returns once the queue is let go. Android frees it after this, and a thread that
    /// still reads it reads what is gone.
    fn input_queue_destroyed(&self);

    /// `onDestroy`: returns once whatever runs for the activity has ended. A thread left over goes on beside
    /// the next activity's, in the same process.
    fn destroy(self: Box<Self>);

    /// A callback of the activity's life that carries nothing.
    fn lifecycle(&self, event: Lifecycle) {
        let _ = event;
    }

    /// What Android is to keep and give the next activity made in this one's place ([`Born::saved`]).
    fn saved(&self) -> Vec<u8> {
        Vec::new()
    }

    /// `onWindowFocusChanged`.
    fn focus(&self, focused: bool) {
        let _ = focused;
    }

    /// `onContentRectChanged`: left, top, right, bottom of what no bar or keyboard covers.
    fn content_rect(&self, rect: [i32; 4]) {
        let _ = rect;
    }
}
