//! `java.io.File`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method, Object};

/// `public class java.io.File`: a path on the device's file system.
#[repr(transparent)]
pub struct File(Object);

// SAFETY: generated from `java/io/File.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for File {
    const NAME: &'static str = "java/io/File";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(File::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<File> for File {}

impl Deref for File {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl File {
    /// `public @NonNull String getPath()`.
    pub fn get_path<'l>(&self, env: &mut Env<'l>) -> Result<Local<'l, JString>, Error<'l>> {
        static M: Method = Method::new("getPath");
        env.call::<File, _, _>(self, &M, ())
    }
}
