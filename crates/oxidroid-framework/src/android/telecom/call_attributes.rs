//! `android.telecom.CallAttributes`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is, Object};

use crate::android::os::Parcelable;

/// `public final class android.telecom.CallAttributes`: what a call is, before Telecom has it: its
/// account, direction, name, address and type.
#[repr(transparent)]
pub struct CallAttributes(Object);

// SAFETY: generated from `android/telecom/CallAttributes.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for CallAttributes {
    const NAME: &'static str = "android/telecom/CallAttributes";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(CallAttributes::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<CallAttributes> for CallAttributes {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for CallAttributes {}

impl Deref for CallAttributes {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl CallAttributes {
    /// `public static final int DIRECTION_INCOMING = 1`.
    pub const DIRECTION_INCOMING: i32 = 1;
    /// `public static final int DIRECTION_OUTGOING = 2`.
    pub const DIRECTION_OUTGOING: i32 = 2;
    /// `public static final int AUDIO_CALL = 1`.
    pub const AUDIO_CALL: i32 = 1;
    /// `public static final int SUPPORTS_SET_INACTIVE = 2`.
    pub const SUPPORTS_SET_INACTIVE: i32 = 2;

    /// This `CallAttributes` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }
}
