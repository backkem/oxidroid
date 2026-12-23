//! `android.telecom.CallEndpoint`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::os::Parcelable;
use crate::java::lang::CharSequence;

/// `public final class android.telecom.CallEndpoint`: where a call's audio goes: the earpiece, the
/// speaker, a wired headset, a Bluetooth device.
#[repr(transparent)]
pub struct CallEndpoint(Object);

// SAFETY: generated from `android/telecom/CallEndpoint.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for CallEndpoint {
    const NAME: &'static str = "android/telecom/CallEndpoint";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(CallEndpoint::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<CallEndpoint> for CallEndpoint {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for CallEndpoint {}

impl Deref for CallEndpoint {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl CallEndpoint {
    /// `public static final int TYPE_UNKNOWN = -1`.
    pub const TYPE_UNKNOWN: i32 = -1;
    /// `public static final int TYPE_EARPIECE = 1`.
    pub const TYPE_EARPIECE: i32 = 1;
    /// `public static final int TYPE_BLUETOOTH = 2`.
    pub const TYPE_BLUETOOTH: i32 = 2;
    /// `public static final int TYPE_WIRED_HEADSET = 3`.
    pub const TYPE_WIRED_HEADSET: i32 = 3;
    /// `public static final int TYPE_SPEAKER = 4`.
    pub const TYPE_SPEAKER: i32 = 4;
    /// `public static final int TYPE_STREAMING = 5`.
    pub const TYPE_STREAMING: i32 = 5;

    /// This `CallEndpoint` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public @NonNull CharSequence getEndpointName()`.
    pub fn get_endpoint_name<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Local<'l, CharSequence>, Error<'l>> {
        static M: Method = Method::new("getEndpointName");
        env.call::<CallEndpoint, _, _>(self, &M, ())
    }

    /// `public int getEndpointType()`.
    pub fn get_endpoint_type<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getEndpointType");
        env.call::<CallEndpoint, _, _>(self, &M, ())
    }
}
