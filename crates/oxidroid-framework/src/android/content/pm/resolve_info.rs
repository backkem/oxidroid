//! `android.content.pm.ResolveInfo`, and `android.content.pm.ActivityInfo` (a type identity only).

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Field, Is, Local, Object};

use crate::android::content::pm::PackageItemInfo;
use crate::android::os::Parcelable;

/// `public class android.content.pm.ResolveInfo`: a component that would take an intent.
#[repr(transparent)]
pub struct ResolveInfo(Object);

// SAFETY: generated from `android/content/pm/ResolveInfo.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for ResolveInfo {
    const NAME: &'static str = "android/content/pm/ResolveInfo";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ResolveInfo::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<ResolveInfo> for ResolveInfo {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for ResolveInfo {}

impl Deref for ResolveInfo {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ResolveInfo {
    /// This `ResolveInfo` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public android.content.pm.ActivityInfo activityInfo`.
    pub fn activity_info_field<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, ActivityInfo>>, Error<'l>> {
        static F: Field = Field::new("activityInfo");
        env.get_object_field::<ResolveInfo, _>(self, &F)
    }
}

/// `public class android.content.pm.ActivityInfo`, a `PackageItemInfo` across an ancestor with no
/// bindings (`ComponentInfo`): a component that takes intents, as the manifest says it: a receiver
/// here; a `PackageItemInfo`.
#[repr(transparent)]
pub struct ActivityInfo(PackageItemInfo);

// SAFETY: generated from `android/content/pm/ActivityInfo.class`: `#[repr(transparent)]` over
// `PackageItemInfo`, its nearest bound superclass; its own cell.
unsafe impl Class for ActivityInfo {
    const NAME: &'static str = "android/content/pm/ActivityInfo";
    type Super = PackageItemInfo;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ActivityInfo::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself, its bound ancestor `PackageItemInfo` and its interface
// `Parcelable`.
unsafe impl Is<ActivityInfo> for ActivityInfo {}
// SAFETY: as above.
unsafe impl Is<PackageItemInfo> for ActivityInfo {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for ActivityInfo {}

impl Deref for ActivityInfo {
    type Target = PackageItemInfo;
    fn deref(&self) -> &PackageItemInfo {
        &self.0
    }
}
