//! `java.util.function.Consumer<T>`: a callee's answer that Java hands over: Rust calls it once.

use core::marker::PhantomData;
use core::ops::Deref;

use oxidroid_jni::sig::Erased;
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

/// `public interface java.util.function.Consumer<T>`. Java erases `T` to `Object`; here it is a
/// type, and what Java hands Rust as one is checked.
#[repr(transparent)]
pub struct Consumer<T: Class>(Object, PhantomData<fn() -> T>);

// SAFETY: generated from `java/util/function/Consumer.class`: `#[repr(transparent)]` over `Object`
// (the marker is zero-sized); one cell for every `T`, as Java has one class.
unsafe impl<T: Class> Class for Consumer<T> {
    const NAME: &'static str = "java/util/function/Consumer";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new("java/util/function/Consumer");
        &CELL
    }
}

// SAFETY: itself (Java has no type arguments at run time).
unsafe impl<T: Class> Is<Consumer<T>> for Consumer<T> {}

impl<T: Class> Deref for Consumer<T> {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl<T: Class> Consumer<T> {
    /// `void accept(T t)`.
    pub fn accept<'l>(&self, env: &mut Env<'l>, t: Option<&T>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("accept");
        env.call::<Self, _, _>(self, &M, (Erased::<Object>::new(t),))
    }
}
