//! `android.view.KeyEvent`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

use crate::android::os::Parcelable;

/// `public class android.view.KeyEvent`: a key, where one was pressed for it.
#[repr(transparent)]
pub struct KeyEvent(Object);

// SAFETY: generated from `android/view/KeyEvent.class`: `#[repr(transparent)]` over `Object`, its
// nearest bound superclass; its own cell.
unsafe impl Class for KeyEvent {
    const NAME: &'static str = "android/view/KeyEvent";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(KeyEvent::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<KeyEvent> for KeyEvent {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for KeyEvent {}

impl Deref for KeyEvent {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl KeyEvent {
    /// `public static final int ACTION_DOWN = 0`.
    pub const ACTION_DOWN: i32 = 0;

    /// This `KeyEvent` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public final int getAction()`.
    pub fn get_action<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getAction");
        env.call::<KeyEvent, _, _>(self, &M, ())
    }
}
