//! `android.os.Bundle`, and `android.os.Parcelable` and `android.os.IBinder` (type identities
//! only).

use core::ops::Deref;

use oxidroid_jni::{
    Class, ClassCell, Constructor, Env, Error, Field, Is, JString, Local, Method, Object,
};

use crate::android::os::PersistableBundle;

/// `public final class android.os.Bundle`: keys and their values, as Android hands them between
/// components (an intent's extras, an activity's saved state). Most of its members are
/// `BaseBundle`'s, which has no bindings: they are here.
#[repr(transparent)]
pub struct Bundle(Object);

// SAFETY: generated from `android/os/Bundle.class`: `#[repr(transparent)]` over `Object`, its
// nearest bound superclass; its own cell.
unsafe impl Class for Bundle {
    const NAME: &'static str = "android/os/Bundle";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Bundle::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable` (`Cloneable` has no bindings).
unsafe impl Is<Bundle> for Bundle {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for Bundle {}

impl Deref for Bundle {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Bundle {
    /// This `Bundle` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public Bundle()`.
    pub fn new<'l>(env: &mut Env<'l>) -> Result<Local<'l, Bundle>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<Bundle, _>(&M, ())
    }

    /// `public Bundle(android.os.Bundle b)`.
    pub fn new_bundle<'l>(
        env: &mut Env<'l>,
        b: Option<&Bundle>,
    ) -> Result<Local<'l, Bundle>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<Bundle, _>(&M, (b,))
    }

    /// `public static final android.os.Bundle EMPTY`.
    pub fn empty_field<'l>(env: &mut Env<'l>) -> Result<Option<Local<'l, Bundle>>, Error<'l>> {
        static F: Field = Field::new("EMPTY");
        env.get_static_object_field::<Bundle, _>(&F)
    }

    /// `public int size()`.
    pub fn size<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("size");
        env.call::<Bundle, _, _>(self, &M, ())
    }

    /// `public boolean containsKey(String key)`.
    pub fn contains_key<'l>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("containsKey");
        env.call::<Bundle, _, _>(self, &M, (key,))
    }

    /// `public @Nullable String getString(@Nullable String key)`.
    pub fn get_string<'l>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getString");
        env.call::<Bundle, _, _>(self, &M, (key,))
    }

    /// `public String getString(@Nullable String key, String defaultValue)`.
    pub fn get_string_string_string<'l>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
        default_value: Option<&JString>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getString");
        env.call::<Bundle, _, _>(self, &M, (key, default_value))
    }

    /// `public void putString(@Nullable String key, @Nullable String value)`.
    pub fn put_string<'l>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
        value: Option<&JString>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("putString");
        env.call::<Bundle, _, _>(self, &M, (key, value))
    }

    /// `public int getInt(String key)`.
    pub fn get_int<'l>(&self, env: &mut Env<'l>, key: Option<&JString>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getInt");
        env.call::<Bundle, _, _>(self, &M, (key,))
    }

    /// `public int getInt(String key, int defaultValue)`.
    pub fn get_int_string_int<'l>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
        default_value: i32,
    ) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getInt");
        env.call::<Bundle, _, _>(self, &M, (key, default_value))
    }

    /// `public void putInt(@Nullable String key, int value)`.
    pub fn put_int<'l>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
        value: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("putInt");
        env.call::<Bundle, _, _>(self, &M, (key, value))
    }

    /// `public void putAll(android.os.PersistableBundle bundle)`.
    pub fn put_all<'l>(
        &self,
        env: &mut Env<'l>,
        bundle: Option<&PersistableBundle>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("putAll");
        env.call::<Bundle, _, _>(self, &M, (bundle,))
    }

    /// `public void putAll(android.os.Bundle bundle)`.
    pub fn put_all_bundle<'l>(
        &self,
        env: &mut Env<'l>,
        bundle: Option<&Bundle>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("putAll");
        env.call::<Bundle, _, _>(self, &M, (bundle,))
    }

    /// `public @Nullable android.os.Bundle getBundle(@Nullable String key)`.
    pub fn get_bundle<'l>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
    ) -> Result<Option<Local<'l, Bundle>>, Error<'l>> {
        static M: Method = Method::new("getBundle");
        env.call::<Bundle, _, _>(self, &M, (key,))
    }

    /// `public void putParcelable(@Nullable String key, @Nullable android.os.Parcelable value)`.
    pub fn put_parcelable<'l>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
        value: Option<&Parcelable>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("putParcelable");
        env.call::<Bundle, _, _>(self, &M, (key, value))
    }

    /// `public @Deprecated @Nullable <T extends android.os.Parcelable> T getParcelable(@Nullable
    /// String key)`. What Java returns is checked to be a `T`.
    pub fn get_parcelable<'l, T: Is<Parcelable>>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
    ) -> Result<Option<Local<'l, T>>, Error<'l>> {
        static M: Method = Method::new("getParcelable");
        let value: Option<Local<'l, Parcelable>> = env.call::<Bundle, _, _>(self, &M, (key,))?;
        env.checked::<T, Parcelable>(value, "android.os.Bundle.getParcelable")
    }

    /// `public @Nullable <T> T getParcelable(@Nullable String key, @NonNull Class<T> valueClass)`.
    /// `T`'s class is given by Rust's type; what Java returns is checked to be a `T`.
    pub fn get_parcelable_string_class<'l, T: Class>(
        &self,
        env: &mut Env<'l>,
        key: Option<&JString>,
    ) -> Result<Option<Local<'l, T>>, Error<'l>> {
        static M: Method = Method::new("getParcelable");
        let value_class = env.class_object::<T>()?;
        let value: Option<Local<'l, Object>> =
            env.call::<Bundle, _, _>(self, &M, (key, &*value_class))?;
        env.checked::<T, Object>(value, "android.os.Bundle.getParcelable")
    }
}

/// `public interface android.os.Parcelable`: what can be written to a `Parcel` and read back; a
/// type identity here, what a `Bundle` holds by `putParcelable`.
#[repr(transparent)]
pub struct Parcelable(Object);

// SAFETY: generated from `android/os/Parcelable.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Parcelable {
    const NAME: &'static str = "android/os/Parcelable";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Parcelable::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Parcelable> for Parcelable {}

impl Deref for Parcelable {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

/// `public interface android.os.IBinder`: what a client is given when it binds to a service; none
/// here.
#[repr(transparent)]
pub struct IBinder(Object);

// SAFETY: generated from `android/os/IBinder.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for IBinder {
    const NAME: &'static str = "android/os/IBinder";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(IBinder::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<IBinder> for IBinder {}

impl Deref for IBinder {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}
