//! `android.window.BackEvent`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

/// `public final class android.window.BackEvent`: how far the finger is that makes the way back.
#[repr(transparent)]
pub struct BackEvent(Object);

// SAFETY: generated from `android/window/BackEvent.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for BackEvent {
    const NAME: &'static str = "android/window/BackEvent";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(BackEvent::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<BackEvent> for BackEvent {}

impl Deref for BackEvent {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl BackEvent {
    /// `public static final int EDGE_LEFT = 0`.
    pub const EDGE_LEFT: i32 = 0;
    /// `public static final int EDGE_RIGHT = 1`.
    pub const EDGE_RIGHT: i32 = 1;

    /// `public @FloatRange(from=0, to=1) float getProgress()`: from 0 to 1.
    pub fn get_progress<'l>(&self, env: &mut Env<'l>) -> Result<f32, Error<'l>> {
        static M: Method = Method::new("getProgress");
        env.call::<BackEvent, _, _>(self, &M, ())
    }

    /// `public int getSwipeEdge()`.
    pub fn get_swipe_edge<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getSwipeEdge");
        env.call::<BackEvent, _, _>(self, &M, ())
    }
}
