//! `java.util.List<E>`, and `java.util.concurrent.Executor` (a type identity only).

use core::marker::PhantomData;
use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

/// `public interface java.util.List<E>`: an ordered collection, here as Telecom gives one: read by
/// `size` and `get`. Java erases `E` to `Object`; here it is a type, and what Java hands Rust as
/// one is checked.
#[repr(transparent)]
pub struct List<E: Class>(Object, PhantomData<fn() -> E>);

// SAFETY: generated from `java/util/List.class`: `#[repr(transparent)]` over `Object` (the marker
// is zero-sized); one cell for every `E`, as Java has one class.
unsafe impl<E: Class> Class for List<E> {
    const NAME: &'static str = "java/util/List";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new("java/util/List");
        &CELL
    }
}

// SAFETY: itself (Java has no type arguments at run time).
unsafe impl<E: Class> Is<List<E>> for List<E> {}

impl<E: Class> Deref for List<E> {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl<E: Class> List<E> {
    /// `int size()`.
    pub fn size<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("size");
        env.call::<Self, _, _>(self, &M, ())
    }

    /// `E get(int index)`. What Java returns is checked to be a `E`.
    pub fn get<'l>(
        &self,
        env: &mut Env<'l>,
        index: i32,
    ) -> Result<Option<Local<'l, E>>, Error<'l>> {
        static M: Method = Method::new("get");
        let value: Option<Local<'l, Object>> = env.call::<Self, _, _>(self, &M, (index,))?;
        env.checked::<E, Object>(value, "java.util.List.get")
    }
}

/// `public interface java.util.concurrent.Executor`: runs what it is given, on a thread of its own
/// choosing; `Context.getMainExecutor` gives the main thread's.
#[repr(transparent)]
pub struct Executor(Object);

// SAFETY: generated from `java/util/concurrent/Executor.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for Executor {
    const NAME: &'static str = "java/util/concurrent/Executor";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Executor::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Executor> for Executor {}

impl Deref for Executor {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}
