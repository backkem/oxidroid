//! `android.net.Uri`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method, Object};

use crate::android::os::Parcelable;

/// `public abstract class android.net.Uri`: a URI, immutable; abstract, made by `parse`.
#[repr(transparent)]
pub struct Uri(Object);

// SAFETY: generated from `android/net/Uri.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Uri {
    const NAME: &'static str = "android/net/Uri";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Uri::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable` (`Comparable` has no
// bindings).
unsafe impl Is<Uri> for Uri {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for Uri {}

impl Deref for Uri {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Uri {
    /// This `Uri` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public static android.net.Uri parse(String uriString)`.
    pub fn parse<'l>(
        env: &mut Env<'l>,
        uri_string: Option<&JString>,
    ) -> Result<Option<Local<'l, Uri>>, Error<'l>> {
        static M: Method = Method::new("parse");
        env.call_static::<Uri, _, _>(&M, (uri_string,))
    }
}
