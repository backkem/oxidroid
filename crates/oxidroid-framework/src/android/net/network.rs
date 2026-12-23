//! `android.net.Network`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is, Object};

use crate::android::os::Parcelable;

/// `public class android.net.Network`: one of the phone's networks.
#[repr(transparent)]
pub struct Network(Object);

// SAFETY: generated from `android/net/Network.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Network {
    const NAME: &'static str = "android/net/Network";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Network::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<Network> for Network {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for Network {}

impl Deref for Network {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Network {
    /// This `Network` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }
}
