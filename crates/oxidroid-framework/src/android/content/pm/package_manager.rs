//! `android.content.pm.PackageManager`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::content::Intent;
use crate::android::content::pm::{PackageManagerResolveInfoFlags, ResolveInfo};
use crate::java::util::List;

/// `public abstract class android.content.pm.PackageManager`: the installed packages and their
/// permissions; here what `checkSelfPermission` answers.
#[repr(transparent)]
pub struct PackageManager(Object);

// SAFETY: generated from `android/content/pm/PackageManager.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for PackageManager {
    const NAME: &'static str = "android/content/pm/PackageManager";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(PackageManager::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<PackageManager> for PackageManager {}

impl Deref for PackageManager {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl PackageManager {
    /// `public static final int PERMISSION_GRANTED = 0`.
    pub const PERMISSION_GRANTED: i32 = 0;

    /// `public @NonNull java.util.List<android.content.pm.ResolveInfo>
    /// queryBroadcastReceivers(@NonNull android.content.Intent intent, @NonNull
    /// android.content.pm.PackageManager.ResolveInfoFlags flags)`: the receivers that would take a
    /// broadcast.
    pub fn query_broadcast_receivers<'l>(
        &self,
        env: &mut Env<'l>,
        intent: &Intent,
        flags: &PackageManagerResolveInfoFlags,
    ) -> Result<Local<'l, List<ResolveInfo>>, Error<'l>> {
        static M: Method = Method::new("queryBroadcastReceivers");
        env.call::<PackageManager, _, _>(self, &M, (intent, flags))
    }
}
