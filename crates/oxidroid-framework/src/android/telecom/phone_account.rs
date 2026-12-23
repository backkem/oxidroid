//! `android.telecom.PhoneAccount`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is, Object};

use crate::android::os::Parcelable;

/// `public final class android.telecom.PhoneAccount`: an app's account with Telecom, under which
/// its calls are placed and received.
#[repr(transparent)]
pub struct PhoneAccount(Object);

// SAFETY: generated from `android/telecom/PhoneAccount.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for PhoneAccount {
    const NAME: &'static str = "android/telecom/PhoneAccount";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(PhoneAccount::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<PhoneAccount> for PhoneAccount {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for PhoneAccount {}

impl Deref for PhoneAccount {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl PhoneAccount {
    /// `public static final int CAPABILITY_SUPPORTS_TRANSACTIONAL_OPERATIONS = 262144`.
    pub const CAPABILITY_SUPPORTS_TRANSACTIONAL_OPERATIONS: i32 = 262144;

    /// This `PhoneAccount` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }
}
