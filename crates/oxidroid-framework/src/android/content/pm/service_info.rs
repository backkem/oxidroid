//! `android.content.pm.ServiceInfo`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is};

use crate::android::content::pm::PackageItemInfo;
use crate::android::os::Parcelable;

/// `public class android.content.pm.ServiceInfo`, a `PackageItemInfo` across an ancestor with no
/// bindings (`ComponentInfo`): what the manifest says of a service; here its foreground service
/// types.
#[repr(transparent)]
pub struct ServiceInfo(PackageItemInfo);

// SAFETY: generated from `android/content/pm/ServiceInfo.class`: `#[repr(transparent)]` over
// `PackageItemInfo`, its nearest bound superclass; its own cell.
unsafe impl Class for ServiceInfo {
    const NAME: &'static str = "android/content/pm/ServiceInfo";
    type Super = PackageItemInfo;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ServiceInfo::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself, its bound ancestor `PackageItemInfo` and its interface
// `Parcelable`.
unsafe impl Is<ServiceInfo> for ServiceInfo {}
// SAFETY: as above.
unsafe impl Is<PackageItemInfo> for ServiceInfo {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for ServiceInfo {}

impl Deref for ServiceInfo {
    type Target = PackageItemInfo;
    fn deref(&self) -> &PackageItemInfo {
        &self.0
    }
}

impl ServiceInfo {
    /// `public static final int FOREGROUND_SERVICE_TYPE_SPECIAL_USE = 1073741824`.
    pub const FOREGROUND_SERVICE_TYPE_SPECIAL_USE: i32 = 1073741824;
    /// `public static final int FOREGROUND_SERVICE_TYPE_PHONE_CALL = 4`.
    pub const FOREGROUND_SERVICE_TYPE_PHONE_CALL: i32 = 4;
    /// `public static final int FOREGROUND_SERVICE_TYPE_MICROPHONE = 128`.
    pub const FOREGROUND_SERVICE_TYPE_MICROPHONE: i32 = 128;

    /// This `ServiceInfo` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }
}
