//! `java.io.InputStream`.

use core::ops::Deref;

use oxidroid_jni::{ByteArray, Class, ClassCell, Env, Error, Is, Method, Object};

/// `public abstract class java.io.InputStream`: bytes read one after the other.
#[repr(transparent)]
pub struct InputStream(Object);

// SAFETY: generated from `java/io/InputStream.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for InputStream {
    const NAME: &'static str = "java/io/InputStream";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(InputStream::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<InputStream> for InputStream {}

impl Deref for InputStream {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl InputStream {
    /// `public int read(byte[] b) throws java.io.IOException`: how many bytes were read, -1 at the
    /// end.
    pub fn read<'l>(&self, env: &mut Env<'l>, b: Option<&ByteArray>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("read");
        env.call::<InputStream, _, _>(self, &M, (b,))
    }

    /// `public void close() throws java.io.IOException`.
    pub fn close<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("close");
        env.call::<InputStream, _, _>(self, &M, ())
    }
}
