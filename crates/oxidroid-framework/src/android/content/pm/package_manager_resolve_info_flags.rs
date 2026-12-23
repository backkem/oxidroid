//! `android.content.pm.PackageManager.ResolveInfoFlags`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

/// `public static final class android.content.pm.PackageManager.ResolveInfoFlags`: what
/// `queryBroadcastReceivers` is asked to fill in.
#[repr(transparent)]
pub struct PackageManagerResolveInfoFlags(Object);

// SAFETY: generated from `android/content/pm/PackageManager$ResolveInfoFlags.class`:
// `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for PackageManagerResolveInfoFlags {
    const NAME: &'static str = "android/content/pm/PackageManager$ResolveInfoFlags";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(PackageManagerResolveInfoFlags::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<PackageManagerResolveInfoFlags> for PackageManagerResolveInfoFlags {}

impl Deref for PackageManagerResolveInfoFlags {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl PackageManagerResolveInfoFlags {
    /// `public static @NonNull android.content.pm.PackageManager.ResolveInfoFlags of(long value)`.
    pub fn of<'l>(
        env: &mut Env<'l>,
        value: i64,
    ) -> Result<Local<'l, PackageManagerResolveInfoFlags>, Error<'l>> {
        static M: Method = Method::new("of");
        env.call_static::<PackageManagerResolveInfoFlags, _, _>(&M, (value,))
    }
}
