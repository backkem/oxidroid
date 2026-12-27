//! `android.view.ActionMode`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

/// `public abstract class android.view.ActionMode`: what can be done with something for as long as
/// it is chosen: here a bubble of Android's own with its items.
#[repr(transparent)]
pub struct ActionMode(Object);

// SAFETY: generated from `android/view/ActionMode.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for ActionMode {
    const NAME: &'static str = "android/view/ActionMode";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ActionMode::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ActionMode> for ActionMode {}

impl Deref for ActionMode {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ActionMode {
    /// `public static final int TYPE_FLOATING = 1`.
    pub const TYPE_FLOATING: i32 = 1;

    /// `public abstract void finish()`.
    pub fn finish<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("finish");
        env.call::<ActionMode, _, _>(self, &M, ())
    }

    /// `public abstract void invalidate()`: its items are asked for again.
    pub fn invalidate<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("invalidate");
        env.call::<ActionMode, _, _>(self, &M, ())
    }
}
