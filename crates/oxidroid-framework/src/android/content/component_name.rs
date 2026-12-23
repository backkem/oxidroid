//! `android.content.ComponentName`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, JString, Local, Method, Object};

use crate::android::content::Context;
use crate::android::os::Parcelable;

/// `public final class android.content.ComponentName`: the package and class of a component: what
/// `startForegroundService` says it started, and whose a phone account is.
#[repr(transparent)]
pub struct ComponentName(Object);

// SAFETY: generated from `android/content/ComponentName.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for ComponentName {
    const NAME: &'static str = "android/content/ComponentName";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ComponentName::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable` (its other interfaces have no
// bindings).
unsafe impl Is<ComponentName> for ComponentName {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for ComponentName {}

impl Deref for ComponentName {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ComponentName {
    /// This `ComponentName` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public ComponentName(@NonNull android.content.Context pkg, @NonNull String cls)`.
    pub fn new<'l>(
        env: &mut Env<'l>,
        pkg: &Context,
        cls: &JString,
    ) -> Result<Local<'l, ComponentName>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<ComponentName, _>(&M, (pkg, cls))
    }

    /// `public @NonNull String getClassName()`.
    pub fn get_class_name<'l>(&self, env: &mut Env<'l>) -> Result<Local<'l, JString>, Error<'l>> {
        static M: Method = Method::new("getClassName");
        env.call::<ComponentName, _, _>(self, &M, ())
    }
}
