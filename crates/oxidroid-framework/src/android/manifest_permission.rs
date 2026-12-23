//! `android.Manifest.permission`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is, Object};

/// `public static final class android.Manifest.permission`: the permissions' names, as a manifest
/// and `checkSelfPermission` write them.
#[repr(transparent)]
pub struct ManifestPermission(Object);

// SAFETY: generated from `android/Manifest$permission.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for ManifestPermission {
    const NAME: &'static str = "android/Manifest$permission";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ManifestPermission::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ManifestPermission> for ManifestPermission {}

impl Deref for ManifestPermission {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ManifestPermission {
    /// `public static final String POST_NOTIFICATIONS = "android.permission.POST_NOTIFICATIONS"`.
    pub const POST_NOTIFICATIONS: &'static str = "android.permission.POST_NOTIFICATIONS";
    /// `public static final String RECORD_AUDIO = "android.permission.RECORD_AUDIO"`.
    pub const RECORD_AUDIO: &'static str = "android.permission.RECORD_AUDIO";
    /// `public static final String CAMERA = "android.permission.CAMERA"`.
    pub const CAMERA: &'static str = "android.permission.CAMERA";
}
