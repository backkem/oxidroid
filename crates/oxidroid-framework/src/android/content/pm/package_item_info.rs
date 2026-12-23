//! `android.content.pm.PackageItemInfo`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Field, Is, JString, Local, Method, Object};

use crate::android::content::pm::PackageManager;
use crate::java::lang::CharSequence;

/// `public class android.content.pm.PackageItemInfo`: a package's item (an `ActivityInfo` among
/// them, across `ComponentInfo`, which has no bindings): its package and label.
#[repr(transparent)]
pub struct PackageItemInfo(Object);

// SAFETY: generated from `android/content/pm/PackageItemInfo.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for PackageItemInfo {
    const NAME: &'static str = "android/content/pm/PackageItemInfo";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(PackageItemInfo::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<PackageItemInfo> for PackageItemInfo {}

impl Deref for PackageItemInfo {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl PackageItemInfo {
    /// `public String packageName`.
    pub fn package_name_field<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static F: Field = Field::new("packageName");
        env.get_object_field::<PackageItemInfo, _>(self, &F)
    }

    /// `public @NonNull CharSequence loadLabel(@NonNull android.content.pm.PackageManager pm)`.
    pub fn load_label<'l>(
        &self,
        env: &mut Env<'l>,
        pm: &PackageManager,
    ) -> Result<Local<'l, CharSequence>, Error<'l>> {
        static M: Method = Method::new("loadLabel");
        env.call::<PackageItemInfo, _, _>(self, &M, (pm,))
    }
}
