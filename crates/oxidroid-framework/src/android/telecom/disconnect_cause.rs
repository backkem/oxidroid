//! `android.telecom.DisconnectCause`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, JString, Local, Method, Object};

use crate::android::os::Parcelable;
use crate::java::lang::CharSequence;

/// `public final class android.telecom.DisconnectCause`: why a call ended, as Telecom and the app
/// say it to each other and to the user.
#[repr(transparent)]
pub struct DisconnectCause(Object);

// SAFETY: generated from `android/telecom/DisconnectCause.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for DisconnectCause {
    const NAME: &'static str = "android/telecom/DisconnectCause";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(DisconnectCause::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<DisconnectCause> for DisconnectCause {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for DisconnectCause {}

impl Deref for DisconnectCause {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl DisconnectCause {
    /// `public static final int ERROR = 1`.
    pub const ERROR: i32 = 1;
    /// `public static final int LOCAL = 2`.
    pub const LOCAL: i32 = 2;
    /// `public static final int REMOTE = 3`.
    pub const REMOTE: i32 = 3;
    /// `public static final int CANCELED = 4`.
    pub const CANCELED: i32 = 4;
    /// `public static final int MISSED = 5`.
    pub const MISSED: i32 = 5;
    /// `public static final int REJECTED = 6`.
    pub const REJECTED: i32 = 6;
    /// `public static final int BUSY = 7`.
    pub const BUSY: i32 = 7;
    /// `public static final int OTHER = 9`.
    pub const OTHER: i32 = 9;

    /// This `DisconnectCause` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public DisconnectCause(int code)`.
    pub fn new<'l>(env: &mut Env<'l>, code: i32) -> Result<Local<'l, DisconnectCause>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<DisconnectCause, _>(&M, (code,))
    }

    /// `public DisconnectCause(int code, CharSequence label, CharSequence description, String
    /// reason)`.
    pub fn new_int_char_sequence_char_sequence_string<'l>(
        env: &mut Env<'l>,
        code: i32,
        label: Option<&CharSequence>,
        description: Option<&CharSequence>,
        reason: Option<&JString>,
    ) -> Result<Local<'l, DisconnectCause>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<DisconnectCause, _>(&M, (code, label, description, reason))
    }

    /// `public int getCode()`.
    pub fn get_code<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getCode");
        env.call::<DisconnectCause, _, _>(self, &M, ())
    }

    /// `public String getReason()`.
    pub fn get_reason<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getReason");
        env.call::<DisconnectCause, _, _>(self, &M, ())
    }
}
