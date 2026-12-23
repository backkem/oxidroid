//! Java's arrays: of objects (`T[]`), made in Rust to be given to Java, what a method that takes
//! an array is called with (made and filled here only); and of bytes (`byte[]`, [`ByteArray`]),
//! an object of its own, made from Rust's bytes and read back. Arrays of the other primitives
//! wait for a binding that needs them.

use core::fmt;
use core::marker::PhantomData;

use core::ops::Deref;

use crate::class::{Class, ClassCell, Is};
use crate::raw::{Jni, jobject};
use crate::refs::raw;
use crate::{Env, Error, Local, Object};

/// A Java array of `T` (`T[]`): a local reference of the frame `'l`, deleted when dropped. Its
/// elements are `T`s or null; its length is fixed when it is made.
///
/// ```no_run
/// # fn f<'l>(env: &mut oxidroid_jni::Env<'l>) -> Result<(), oxidroid_jni::Error<'l>> {
/// let a = oxidroid_jni::JString::new(env, "a")?;
/// let b = oxidroid_jni::JString::new(env, "b")?;
/// let both = oxidroid_jni::ObjectArray::<oxidroid_jni::JString>::of(env, &[&*a, &*b])?; // a String[] of two
/// # Ok(()) }
/// ```
pub struct ObjectArray<'l, T: Class> {
    raw: jobject,
    jni: Jni,
    len: i32,
    _frame: PhantomData<&'l ()>,
    _t: PhantomData<fn() -> T>,
}

impl<'l, T: Class> ObjectArray<'l, T> {
    /// A new array of `len` nulls.
    pub fn new(env: &mut Env<'l>, len: usize) -> Result<Self, Error<'l>> {
        let len = i32::try_from(len).map_err(|_| Error::Jni("an array too long"))?;
        let class = env.class::<T>()?.class.0;
        // SAFETY: `class` is a live (global) reference to a class; `len` is not negative.
        let raw = unsafe { env.jni().new_object_array(len, class, jobject::NULL) };
        env.check()?;
        if raw.is_null() {
            return Err(Error::Jni("NewObjectArray returned null"));
        }
        Ok(Self {
            raw,
            jni: env.jni(),
            len,
            _frame: PhantomData,
            _t: PhantomData,
        })
    }

    /// A new array of `items`, in order.
    pub fn of<U: Is<T>>(env: &mut Env<'l>, items: &[&U]) -> Result<Self, Error<'l>> {
        let array = Self::new(env, items.len())?;
        for (i, item) in items.iter().enumerate() {
            array.set(env, i, Some(*item))?;
        }
        Ok(array)
    }

    /// Its length.
    pub fn len(&self) -> usize {
        usize::try_from(self.len).unwrap_or(0)
    }

    /// The reference, for a call's argument.
    pub(crate) fn raw(&self) -> jobject {
        self.raw
    }

    /// Whether it has no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Sets the element at `index` to `value` (null for `None`). An index past its end is Java's
    /// `ArrayIndexOutOfBoundsException`, refused here before Java is asked.
    pub fn set<U: Is<T>>(
        &self,
        env: &mut Env<'l>,
        index: usize,
        value: Option<&U>,
    ) -> Result<(), Error<'l>> {
        let i = i32::try_from(index)
            .ok()
            .filter(|i| *i < self.len)
            .ok_or(Error::Jni("an index past the array's end"))?;
        let v = value.map_or(jobject::NULL, raw);
        // SAFETY: `self.raw` is a live local reference to a `T[]` of this thread; `i` is within
        // it; `v` is null or a `U`, which is a `T` (`Is`'s contract), so no `ArrayStoreException`.
        unsafe { env.jni().set_object_array_element(self.raw, i, v) };
        env.check()
    }
}

impl<T: Class> Drop for ObjectArray<'_, T> {
    fn drop(&mut self) {
        // SAFETY: `jni` is this thread's environment (the array is a local reference, which
        // never leaves its thread: `ObjectArray` is not `Send`, through `Jni`'s pointer), and
        // the reference is deleted once, here.
        unsafe { self.jni.delete_local_ref(self.raw) }
    }
}

impl<T: Class> fmt::Debug for ObjectArray<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ObjectArray<{}>[{}]",
            crate::class::dotted(T::NAME),
            self.len
        )
    }
}

/// `byte[]`: Java's array of bytes, a reference like any object's, made from Rust's bytes and
/// read back into them. What an intent's byte extra (`putExtra(String, byte[])`,
/// `getByteArrayExtra`) is.
#[repr(transparent)]
pub struct ByteArray(Object);

// SAFETY: `#[repr(transparent)]` over `Object`; its own cell; `[B`, an array class, whose
// descriptor the signatures write as it is and which `FindClass` makes (`vm::load_class`).
unsafe impl Class for ByteArray {
    const NAME: &'static str = "[B";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ByteArray::NAME);
        &CELL
    }
}

// SAFETY: a `byte[]` is itself.
unsafe impl Is<ByteArray> for ByteArray {}

impl Deref for ByteArray {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ByteArray {
    /// A new `byte[]` holding `bytes`.
    pub fn new<'l>(env: &mut Env<'l>, bytes: &[u8]) -> Result<Local<'l, ByteArray>, Error<'l>> {
        let len = i32::try_from(bytes.len()).map_err(|_| Error::Jni("an array too long"))?;
        let jni = env.jni();
        // SAFETY: `len` is not negative; no exception is pending.
        let a = unsafe { jni.new_byte_array(len) };
        env.check()?;
        if a.is_null() {
            return Err(Error::Jni("NewByteArray returned null"));
        }
        // SAFETY: `a` is a new `byte[]` of `len` bytes; `bytes` is valid for `len` bytes, read
        // as Java's signed bytes of the same bits.
        unsafe { jni.set_byte_array_region(a, 0, len, bytes.as_ptr().cast()) };
        // SAFETY: a new local reference to a `byte[]`, of this frame.
        let local =
            unsafe { Local::from_raw(jni, a) }.ok_or(Error::Jni("NewByteArray returned null"))?;
        env.check()?;
        Ok(local)
    }

    /// Its bytes.
    pub fn to_vec<'l>(&self, env: &mut Env<'l>) -> Result<Vec<u8>, Error<'l>> {
        let a = raw(self);
        let jni = env.jni();
        // SAFETY: `a` is a live reference to a `byte[]`; the region read is its whole length,
        // into a buffer of that length, written as bytes of the same bits.
        let bytes = unsafe {
            let len = jni.get_array_length(a);
            let mut bytes = vec![0u8; usize::try_from(len).unwrap_or(0)];
            jni.get_byte_array_region(a, 0, len, bytes.as_mut_ptr().cast());
            bytes
        };
        env.check()?;
        Ok(bytes)
    }
}
