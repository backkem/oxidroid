//! `android.content.ContentResolver`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method, Object, ObjectArray};

use crate::android::database::Cursor;
use crate::android::net::Uri;
use crate::java::io::InputStream;

/// `public abstract class android.content.ContentResolver`: what `Context.getContentResolver`
/// gives: the way to what other apps hand over by a `content` URI.
#[repr(transparent)]
pub struct ContentResolver(Object);

// SAFETY: generated from `android/content/ContentResolver.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for ContentResolver {
    const NAME: &'static str = "android/content/ContentResolver";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ContentResolver::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ContentResolver> for ContentResolver {}

impl Deref for ContentResolver {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ContentResolver {
    /// `public final @Nullable java.io.InputStream openInputStream(@NonNull android.net.Uri uri)
    /// throws java.io.FileNotFoundException`: it throws where the app that has it does not give it,
    /// or is gone.
    pub fn open_input_stream<'l>(
        &self,
        env: &mut Env<'l>,
        uri: &Uri,
    ) -> Result<Option<Local<'l, InputStream>>, Error<'l>> {
        static M: Method = Method::new("openInputStream");
        env.call::<ContentResolver, _, _>(self, &M, (uri,))
    }

    /// `public final @Nullable android.database.Cursor query(@NonNull @RequiresPermission.Read
    /// android.net.Uri uri, @Nullable String[] projection, @Nullable String selection, @Nullable
    /// String[] selectionArgs, @Nullable String sortOrder)`: what that app says of it; for a file
    /// its name and its size (`android.provider.OpenableColumns`: `_display_name`, `_size`). Null
    /// where it says nothing.
    pub fn query<'l>(
        &self,
        env: &mut Env<'l>,
        uri: &Uri,
        projection: Option<&[&JString]>,
        selection: Option<&JString>,
        selection_args: Option<&[&JString]>,
        sort_order: Option<&JString>,
    ) -> Result<Option<Local<'l, Cursor>>, Error<'l>> {
        static M: Method = Method::new("query");
        let projection = match projection {
            Some(a) => Some(ObjectArray::<JString>::of(env, a)?),
            None => None,
        };
        let selection_args = match selection_args {
            Some(a) => Some(ObjectArray::<JString>::of(env, a)?),
            None => None,
        };
        env.call::<ContentResolver, _, _>(
            self,
            &M,
            (
                uri,
                projection.as_ref(),
                selection,
                selection_args.as_ref(),
                sort_order,
            ),
        )
    }
}
