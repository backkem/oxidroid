//! The classes of `java.lang` that every binding needs, by hand: [`JString`], whose text crosses
//! as UTF-16, [`Throwable`], what an [`Error`] holds when Java threw, and [`JClass`], what a
//! generic method that takes `Class<T>` is given for its `T`.

use core::ops::Deref;

use crate::class::{Class, ClassCell, Is, Method};
use crate::refs::raw;
use crate::{Env, Error, Local, Object};

/// `java.lang.String`.
#[repr(transparent)]
pub struct JString(Object);

// SAFETY: `#[repr(transparent)]` over `Object`; its own cell; `java/lang/String`.
unsafe impl Class for JString {
    const NAME: &'static str = "java/lang/String";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(JString::NAME);
        &CELL
    }
}

// SAFETY: a `String` is itself.
unsafe impl Is<JString> for JString {}

impl Deref for JString {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl JString {
    /// A Java string of `text`, through UTF-16: any text, characters outside the Basic
    /// Multilingual Plane included (`NewStringUTF` would want modified UTF-8).
    pub fn new<'l>(env: &mut Env<'l>, text: &str) -> Result<Local<'l, JString>, Error<'l>> {
        let units: Vec<u16> = text.encode_utf16().collect();
        let len = i32::try_from(units.len()).map_err(|_| Error::Jni("a string too long"))?;
        // SAFETY: `units` is valid for `len` units.
        let s = unsafe { env.jni().new_string(units.as_ptr(), len) };
        env.check()?;
        // SAFETY: a new local reference to a `String`, of this frame.
        unsafe { Local::from_raw(env.jni(), s) }.ok_or(Error::Jni("NewString returned null"))
    }

    /// The text, through UTF-16; a lone surrogate becomes U+FFFD.
    pub fn to_rust<'l>(&self, env: &mut Env<'l>) -> Result<String, Error<'l>> {
        let s = raw(self);
        // SAFETY: `s` is a live reference to a `String`; the region read is its whole length,
        // into a buffer of that length.
        let units = unsafe {
            let len = env.jni().get_string_length(s);
            let mut units = vec![0u16; usize::try_from(len).unwrap_or(0)];
            env.jni().get_string_region(s, 0, len, units.as_mut_ptr());
            units
        };
        env.check()?;
        Ok(String::from_utf16_lossy(&units))
    }
}

/// `java.lang.Throwable`.
#[repr(transparent)]
pub struct Throwable(Object);

// SAFETY: `#[repr(transparent)]` over `Object`; its own cell; `java/lang/Throwable`.
unsafe impl Class for Throwable {
    const NAME: &'static str = "java/lang/Throwable";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Throwable::NAME);
        &CELL
    }
}

// SAFETY: a `Throwable` is itself.
unsafe impl Is<Throwable> for Throwable {}

impl Deref for Throwable {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Throwable {
    /// `String getMessage()`.
    pub fn get_message<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getMessage");
        env.call(self, &M, ())
    }
}

impl Object {
    /// `String toString()`.
    pub fn to_string<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("toString");
        env.call(self, &M, ())
    }
}

/// `java.lang.Class`: what a generic method that takes `Class<T>` is given for its `T`
/// ([`Env::class_object`]).
#[repr(transparent)]
pub struct JClass(Object);

// SAFETY: `#[repr(transparent)]` over `Object`; its own cell; `java/lang/Class`.
unsafe impl Class for JClass {
    const NAME: &'static str = "java/lang/Class";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(JClass::NAME);
        &CELL
    }
}

// SAFETY: a `Class` is itself.
unsafe impl Is<JClass> for JClass {}

impl Deref for JClass {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}
