//! What crosses a call, by its Rust type: each type writes its part of the JNI signature and
//! gives its value, so a call's signature is never written by hand and cannot disagree with
//! what is passed.
//!
//! | Rust | Java | in a signature |
//! |---|---|---|
//! | `()` (returned) | `void` | `V` |
//! | `bool` | `boolean` | `Z` |
//! | `i32` | `int` | `I` |
//! | `i64` | `long` | `J` |
//! | `f32` | `float` | `F` |
//! | `&T`, `Option<&T>` (given) | `T`, or null | `L<T::NAME>;` |
//! | `Local<'l, T>`, `Option<Local<'l, T>>` (returned) | `T`, or null | `L<T::NAME>;` |
//! | [`Erased<B>`] (given) | a type variable whose bound is `B` | `L<B::NAME>;` |

use core::marker::PhantomData;

use crate::class::{Class, Is};
use crate::raw::{jboolean, jfloat, jint, jlong, jobject, jvalue};
use crate::refs::raw;
use crate::{Env, Error, Local, ObjectArray};

/// A signature being written, or one being compared with what was written before.
pub(crate) struct Sig<'a> {
    mode: Mode<'a>,
}

enum Mode<'a> {
    Write(String),
    Compare {
        expected: &'a str,
        at: usize,
        same: bool,
    },
}

impl<'a> Sig<'a> {
    pub(crate) fn write() -> Self {
        Self {
            mode: Mode::Write(String::new()),
        }
    }

    pub(crate) fn compare(expected: &'a str) -> Self {
        Self {
            mode: Mode::Compare {
                expected,
                at: 0,
                same: true,
            },
        }
    }

    fn push(&mut self, s: &str) {
        match &mut self.mode {
            Mode::Write(out) => out.push_str(s),
            Mode::Compare { expected, at, same } => {
                *same = *same && expected.get(*at..*at + s.len()) == Some(s);
                *at += s.len();
            }
        }
    }

    fn class<T: Class>(&mut self) {
        // An array class is named by its descriptor (`[B`), which is written as it is.
        if T::NAME.starts_with('[') {
            self.push(T::NAME);
        } else {
            self.push("L");
            self.push(T::NAME);
            self.push(";");
        }
    }

    pub(crate) fn array_of<T: Class>(&mut self) {
        self.push("[");
        self.class::<T>();
    }

    /// The signature written.
    pub(crate) fn written(self) -> String {
        match self.mode {
            Mode::Write(s) => s,
            Mode::Compare { .. } => String::new(),
        }
    }

    /// Whether it was the same as the one compared with, to its end.
    pub(crate) fn same(self) -> bool {
        match self.mode {
            Mode::Compare { expected, at, same } => same && at == expected.len(),
            Mode::Write(_) => false,
        }
    }

    /// `(<args>)<ret>`.
    pub(crate) fn method<A: Args, R: Seal>(&mut self) {
        self.push("(");
        <A as sealed::Args>::sig(self);
        self.push(")");
        R::sig(self);
    }
}

pub(crate) use sealed::Ret as Seal;

mod sealed {
    use super::*;

    /// A type that crosses as one argument.
    pub trait Value {
        fn sig(out: &mut Sig<'_>);
        fn value(&self) -> jvalue;
    }

    /// A tuple of values: what a method takes.
    pub trait Args {
        fn sig(out: &mut Sig<'_>);
        fn values(&self) -> [jvalue; 6];
    }

    /// A type that comes back from a call.
    pub trait Ret: Sized {
        type Raw: crate::raw::Returned;
        fn sig(out: &mut Sig<'_>);
    }

    /// The returned value, from its raw form: `None` for a null the type does not allow.
    pub trait From<'l>: Ret {
        /// # Safety
        /// `raw` is what a call of this frame on `jni`'s thread returned for this type's
        /// signature: a new local reference of the class, or null, for a reference.
        unsafe fn from_raw(jni: *mut crate::raw::JNIEnv, raw: Self::Raw) -> Option<Self>;
    }
}

/// A type that may be given to a call: see the module's table.
pub trait Arg: sealed::Value {}

/// A tuple of [`Arg`]s, up to six: what a method takes. Sealed: only the runtime's tuples are
/// `Args`, so a call's signature and its values are written from the same types.
///
/// A type of its own cannot be one, so it cannot write one signature and give another's values:
///
/// ```compile_fail,E0277
/// #![forbid(unsafe_code)]
/// pub struct Forged;
/// impl oxidroid_jni::sig::Args for Forged {}
/// ```
///
/// ```compile_fail,E0603
/// #![forbid(unsafe_code)]
/// fn sig_of_a_string(out: &mut oxidroid_jni::sig::Sig<'_>) {
///     <(&oxidroid_jni::JString,) as oxidroid_jni::sig::Args>::sig(out)
/// }
/// ```
pub trait Args: sealed::Args {}

impl<T: sealed::Args> Args for T {}

/// A type that a call may return in frame `'l`: see the module's table.
pub trait Ret<'l>: sealed::From<'l> {}

impl<'l, T: sealed::From<'l>> Ret<'l> for T {}
impl<T: sealed::Value> Arg for T {}

macro_rules! primitive {
    ($t:ty, $raw:ty, $sig:literal, $field:ident, $to:expr, $from:expr) => {
        impl sealed::Value for $t {
            fn sig(out: &mut Sig<'_>) {
                out.push($sig);
            }
            fn value(&self) -> jvalue {
                jvalue { $field: $to(*self) }
            }
        }
        impl sealed::Ret for $t {
            type Raw = $raw;
            fn sig(out: &mut Sig<'_>) {
                out.push($sig);
            }
        }
        impl sealed::From<'_> for $t {
            unsafe fn from_raw(_: *mut crate::raw::JNIEnv, raw: $raw) -> Option<Self> {
                Some($from(raw))
            }
        }
    };
}

fn to_z(v: bool) -> jboolean {
    jboolean::from(v)
}

fn from_z(r: jboolean) -> bool {
    r != 0
}

primitive!(
    i32,
    jint,
    "I",
    i,
    core::convert::identity,
    core::convert::identity
);
primitive!(
    i64,
    jlong,
    "J",
    j,
    core::convert::identity,
    core::convert::identity
);
primitive!(
    f32,
    jfloat,
    "F",
    f,
    core::convert::identity,
    core::convert::identity
);
primitive!(bool, jboolean, "Z", z, to_z, from_z);

impl sealed::Ret for () {
    type Raw = ();
    fn sig(out: &mut Sig<'_>) {
        out.push("V");
    }
}

impl sealed::From<'_> for () {
    unsafe fn from_raw(_: *mut crate::raw::JNIEnv, _: ()) -> Option<Self> {
        Some(())
    }
}

impl<T: Class> sealed::Value for &T {
    fn sig(out: &mut Sig<'_>) {
        out.class::<T>();
    }
    fn value(&self) -> jvalue {
        jvalue { l: raw(*self) }
    }
}

impl<T: Class> sealed::Value for Option<&T> {
    fn sig(out: &mut Sig<'_>) {
        out.class::<T>();
    }
    fn value(&self) -> jvalue {
        jvalue {
            l: self.map_or(jobject::NULL, raw),
        }
    }
}

impl<'l, T: Class> sealed::Ret for Option<Local<'l, T>> {
    type Raw = jobject;
    fn sig(out: &mut Sig<'_>) {
        out.class::<T>();
    }
}

impl<'l, T: Class> sealed::From<'l> for Option<Local<'l, T>> {
    unsafe fn from_raw(jni: *mut crate::raw::JNIEnv, raw: jobject) -> Option<Self> {
        // SAFETY: the caller's guarantee: a new local reference of `T`'s class, or null.
        Some(unsafe { Local::from_raw(crate::raw::Jni(jni), raw) })
    }
}

impl<'l, T: Class> sealed::Ret for Local<'l, T> {
    type Raw = jobject;
    fn sig(out: &mut Sig<'_>) {
        out.class::<T>();
    }
}

impl<'l, T: Class> sealed::From<'l> for Local<'l, T> {
    unsafe fn from_raw(jni: *mut crate::raw::JNIEnv, raw: jobject) -> Option<Self> {
        // SAFETY: as above; null is refused by `None`.
        unsafe { Local::from_raw(crate::raw::Jni(jni), raw) }
    }
}

/// An argument whose Java type is a type variable, erased to its bound `B` (`Object` when it has
/// none): the signature says `B`, the value is any `T` that is a `B`.
pub struct Erased<'a, B: Class> {
    raw: jobject,
    _b: PhantomData<&'a B>,
}

impl<'a, B: Class> Erased<'a, B> {
    /// `value`, given where Java's type is a variable bounded by `B`.
    pub fn new<T: Is<B>>(value: Option<&'a T>) -> Self {
        Self {
            raw: value.map_or(jobject::NULL, raw),
            _b: PhantomData,
        }
    }
}

impl<B: Class> sealed::Value for Erased<'_, B> {
    fn sig(out: &mut Sig<'_>) {
        out.class::<B>();
    }
    fn value(&self) -> jvalue {
        jvalue { l: self.raw }
    }
}

impl<T: Class> sealed::Value for &ObjectArray<'_, T> {
    fn sig(out: &mut Sig<'_>) {
        out.array_of::<T>();
    }
    fn value(&self) -> jvalue {
        jvalue { l: self.raw() }
    }
}

impl<T: Class> sealed::Value for Option<&ObjectArray<'_, T>> {
    fn sig(out: &mut Sig<'_>) {
        out.array_of::<T>();
    }
    fn value(&self) -> jvalue {
        jvalue {
            l: self.map_or(jobject::NULL, ObjectArray::raw),
        }
    }
}

macro_rules! args {
    ($($a:ident $i:tt),*) => {
        impl<$($a: Arg),*> sealed::Args for ($($a,)*) {
            fn sig(_out: &mut Sig<'_>) {
                $($a::sig(_out);)*
            }
            #[allow(unused_mut)]
            fn values(&self) -> [jvalue; 6] {
                let mut v = [jvalue { j: 0 }; 6];
                $(v[$i] = sealed::Value::value(&self.$i);)*
                v
            }
        }
    };
}

args!();
args!(A 0);
args!(A 0, B 1);
args!(A 0, B 1, C 2);
args!(A 0, B 1, C 2, D 3);
args!(A 0, B 1, C 2, D 3, E 4);
args!(A 0, B 1, C 2, D 3, E 4, F 5);

/// Calls `f` for the raw value of a return type `R`, of frame `'l`.
pub(crate) fn returned<'l, R: Ret<'l>>(
    env: &mut Env<'l>,
    raw: R::Raw,
) -> Result<Option<R>, Error<'l>> {
    env.check()?;
    // SAFETY: the call just made in this frame returned `raw` for `R`'s signature, and no
    // exception is pending.
    Ok(unsafe { <R as sealed::From<'l>>::from_raw(env.jni().0, raw) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::JString;

    fn of<A: sealed::Args, R: sealed::Ret>() -> String {
        let mut s = Sig::write();
        s.method::<A, R>();
        s.written()
    }

    #[test]
    fn an_array_of_objects_in_a_signature() {
        assert_eq!(
            of::<(&ObjectArray<'_, JString>, i32), ()>(),
            "([Ljava/lang/String;I)V"
        );
        assert_eq!(
            of::<(Option<&ObjectArray<'_, JString>>,), bool>(),
            "([Ljava/lang/String;)Z"
        );
        let mut s = Sig::compare("([Ljava/lang/String;I)V");
        s.method::<(&ObjectArray<'_, JString>, i32), ()>();
        assert!(s.same(), "compared as written");
    }

    /// `byte[]` is an object whose class is named by its descriptor, written as it is.
    #[test]
    fn a_byte_array_in_a_signature() {
        use crate::ByteArray;
        assert_eq!(
            of::<(Option<&JString>, Option<&ByteArray>), ()>(),
            "(Ljava/lang/String;[B)V"
        );
        assert_eq!(
            of::<(Option<&JString>,), Option<Local<'_, ByteArray>>>(),
            "(Ljava/lang/String;)[B"
        );
    }
}
