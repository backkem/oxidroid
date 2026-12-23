//! `android.telecom.CallException`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Throwable};

use crate::android::os::Parcelable;

/// `public final class android.telecom.CallException`, a `Throwable` across two ancestors with no
/// bindings (`RuntimeException`, `Exception`): why Telecom refused a request of a call.
#[repr(transparent)]
pub struct CallException(Throwable);

// SAFETY: generated from `android/telecom/CallException.class`: `#[repr(transparent)]` over
// `Throwable`, its nearest bound superclass; its own cell.
unsafe impl Class for CallException {
    const NAME: &'static str = "android/telecom/CallException";
    type Super = Throwable;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(CallException::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself, its bound ancestor `Throwable` and its interface
// `Parcelable`.
unsafe impl Is<CallException> for CallException {}
// SAFETY: as above.
unsafe impl Is<Throwable> for CallException {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for CallException {}

impl Deref for CallException {
    type Target = Throwable;
    fn deref(&self) -> &Throwable {
        &self.0
    }
}

impl CallException {
    /// `public static final int CODE_ERROR_UNKNOWN = 1`.
    pub const CODE_ERROR_UNKNOWN: i32 = 1;
    /// `public static final int CODE_CANNOT_HOLD_CURRENT_ACTIVE_CALL = 2`.
    pub const CODE_CANNOT_HOLD_CURRENT_ACTIVE_CALL: i32 = 2;
    /// `public static final int CODE_CALL_IS_NOT_BEING_TRACKED = 3`.
    pub const CODE_CALL_IS_NOT_BEING_TRACKED: i32 = 3;
    /// `public static final int CODE_CALL_CANNOT_BE_SET_TO_ACTIVE = 4`.
    pub const CODE_CALL_CANNOT_BE_SET_TO_ACTIVE: i32 = 4;
    /// `public static final int CODE_CALL_NOT_PERMITTED_AT_PRESENT_TIME = 5`.
    pub const CODE_CALL_NOT_PERMITTED_AT_PRESENT_TIME: i32 = 5;
    /// `public static final int CODE_OPERATION_TIMED_OUT = 6`.
    pub const CODE_OPERATION_TIMED_OUT: i32 = 6;

    /// This `CallException` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public int getCode()`.
    pub fn get_code<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getCode");
        env.call::<CallException, _, _>(self, &M, ())
    }
}
