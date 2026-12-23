//! `android.net.NetworkCapabilities`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

use crate::android::os::Parcelable;

/// `public final class android.net.NetworkCapabilities`: what a network is made of and can do.
#[repr(transparent)]
pub struct NetworkCapabilities(Object);

// SAFETY: generated from `android/net/NetworkCapabilities.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for NetworkCapabilities {
    const NAME: &'static str = "android/net/NetworkCapabilities";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(NetworkCapabilities::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<NetworkCapabilities> for NetworkCapabilities {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for NetworkCapabilities {}

impl Deref for NetworkCapabilities {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl NetworkCapabilities {
    /// `public static final int TRANSPORT_CELLULAR = 0`.
    pub const TRANSPORT_CELLULAR: i32 = 0;
    /// `public static final int TRANSPORT_ETHERNET = 3`.
    pub const TRANSPORT_ETHERNET: i32 = 3;
    /// `public static final int TRANSPORT_VPN = 4`.
    pub const TRANSPORT_VPN: i32 = 4;
    /// `public static final int TRANSPORT_WIFI = 1`.
    pub const TRANSPORT_WIFI: i32 = 1;

    /// This `NetworkCapabilities` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public boolean hasTransport(int transportType)`.
    pub fn has_transport<'l>(
        &self,
        env: &mut Env<'l>,
        transport_type: i32,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("hasTransport");
        env.call::<NetworkCapabilities, _, _>(self, &M, (transport_type,))
    }
}
