//! `android.os.PersistableBundle`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, JString, Local, Method, Object};

use crate::android::os::Parcelable;

/// `public final class android.os.PersistableBundle`: a `Bundle` of plain values that can be kept
/// across a reboot, as a sibling (both extend `BaseBundle`, which has no bindings).
#[repr(transparent)]
pub struct PersistableBundle(Object);

// SAFETY: generated from `android/os/PersistableBundle.class`: `#[repr(transparent)]` over
// `Object`, its nearest bound superclass; its own cell.
unsafe impl Class for PersistableBundle {
    const NAME: &'static str = "android/os/PersistableBundle";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(PersistableBundle::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable` (`Cloneable` has no bindings).
unsafe impl Is<PersistableBundle> for PersistableBundle {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for PersistableBundle {}

impl Deref for PersistableBundle {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl PersistableBundle {
    /// This `PersistableBundle` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public PersistableBundle()`.
    pub fn new<'l>(env: &mut Env<'l>) -> Result<Local<'l, PersistableBundle>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<PersistableBundle, _>(&M, ())
    }

    /// `public @Nullable String getString(@Nullable String key)`.
    pub fn get_string<'l>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getString");
        env.call::<PersistableBundle, _, _>(self, &M, (key,))
    }

    /// `public void putString(@Nullable String key, @Nullable String value)`.
    pub fn put_string<'l>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
        value: Option<&JString>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("putString");
        env.call::<PersistableBundle, _, _>(self, &M, (key, value))
    }
}
