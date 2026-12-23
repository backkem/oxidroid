//! What a native method's body runs in: the entry that bindings' exported functions call. It
//! makes the frame's [`Env`], views the arguments, catches a panic and turns an [`Error`] back
//! into a Java exception, so nothing unwinds into Java and nothing is left half done.

use std::any::Any;
use std::ffi::CString;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::OnceLock;

use crate::class::Class;
use crate::raw::{JNIEnv, Jni, jboolean, jint, jlong, jobject};
use crate::refs::{raw, view};
use crate::{Env, Error, Local};

/// A primitive result of a native method, as Java takes it.
pub trait Primitive: sealed::Primitive {}
impl Primitive for () {}
impl Primitive for bool {}
impl Primitive for i32 {}
impl Primitive for i64 {}

mod sealed {
    pub trait Primitive: Copy {
        type Raw;
        const DEFAULT: Self::Raw;
        fn raw(self) -> Self::Raw;
    }
    impl Primitive for () {
        type Raw = ();
        const DEFAULT: () = ();
        fn raw(self) {}
    }
    impl Primitive for bool {
        type Raw = super::jboolean;
        const DEFAULT: super::jboolean = 0;
        fn raw(self) -> super::jboolean {
            super::jboolean::from(self)
        }
    }
    impl Primitive for i32 {
        type Raw = super::jint;
        const DEFAULT: super::jint = 0;
        fn raw(self) -> super::jint {
            self
        }
    }
    impl Primitive for i64 {
        type Raw = super::jlong;
        const DEFAULT: super::jlong = 0;
        fn raw(self) -> super::jlong {
            self
        }
    }
}

/// The body of a native method that returns a primitive (or nothing). An error or a panic
/// becomes the pending exception, and Java ignores the value returned with it.
///
/// # Safety
/// `env` is the `JNIEnv*` this native method was called with, on this thread.
pub unsafe fn call<R: Primitive>(
    env: *mut JNIEnv,
    f: impl for<'l> FnOnce(&mut Env<'l>) -> Result<R, Error<'l>>,
) -> <R as sealed::Primitive>::Raw {
    catch(Jni(env), f).map_or(<R as sealed::Primitive>::DEFAULT, sealed::Primitive::raw)
}

/// The body of a native method that returns a reference: the local reference returned is
/// given to Java; `None` is null.
///
/// # Safety
/// As [`call`].
pub unsafe fn object<T: Class>(
    env: *mut JNIEnv,
    f: impl for<'l> FnOnce(&mut Env<'l>) -> Result<Option<Local<'l, T>>, Error<'l>>,
) -> jobject {
    catch(Jni(env), |env| {
        f(env).map(|o| o.map_or(jobject::NULL, Local::into_raw))
    })
    .unwrap_or(jobject::NULL)
}

/// The body of a `void` method of an interface Rust implements (a listener, a receiver of an
/// answer, Telecom's callbacks): an error or a panic is not thrown into the caller, which for
/// these is Android's main thread with nothing to catch, where it would end the app. It is made
/// the Java exception [`call`] would throw, described to the log (`ExceptionDescribe`: its stack
/// names the native method), cleared, and said to the hook [`on_callback_error`] sets, with
/// `callback`'s name (`java.util.function.Consumer.accept`). A method with a result, and an
/// override of a class's method, keep [`call`]'s rule: there is no answer to make up for them.
///
/// # Safety
/// As [`call`].
pub unsafe fn callback(
    env: *mut JNIEnv,
    callback: &'static str,
    f: impl for<'l> FnOnce(&mut Env<'l>) -> Result<(), Error<'l>>,
) {
    let jni = Jni(env);
    // SAFETY: as in `catch`.
    let mut env = unsafe { Env::new(jni) };
    let words = match catch_unwind(AssertUnwindSafe(|| f(&mut env))) {
        Ok(Ok(())) => return,
        Ok(Err(e)) => {
            let words = e.describe(&mut env);
            raise(&mut env, e);
            words
        }
        Err(payload) => {
            let words = format!("Rust panicked: {}", panic_words(&*payload));
            throw_new(jni, c"java/lang/RuntimeException", &words);
            words
        }
    };
    // SAFETY: this thread's environment; the exception raised above is pending, and is printed
    // and cleared before Java sees the call return.
    unsafe {
        if jni.exception_check() {
            jni.exception_describe();
            jni.exception_clear();
        }
    }
    if let Some(hook) = HOOK.get() {
        // A hook that panics is said nowhere: nothing unwinds into Java.
        let _ = catch_unwind(|| hook(callback, &words));
    }
}

/// What the app is told when a `void` callback of an interface it implements fails
/// ([`callback`]): the callback's name and the error's words. One hook for every callback, set
/// once (later calls are refused: `false`); with none, the log is all.
pub fn on_callback_error(hook: fn(&str, &str)) -> bool {
    HOOK.set(hook).is_ok()
}

static HOOK: OnceLock<fn(&str, &str)> = OnceLock::new();

/// `this` of an instance native method, as its class.
///
/// # Safety
/// `this` is the reference the native method of class `T` (or of a subclass) was called with.
pub unsafe fn this<T: Class>(this: &jobject) -> &T {
    // SAFETY: the caller's guarantee; Java never calls an instance method on null.
    unsafe { view(this) }
}

/// A reference argument of a native method, as its declared class; `None` for null.
///
/// # Safety
/// `arg` is a reference argument the native method was called with, declared of class `T` (or a
/// type variable bounded by `T`).
pub unsafe fn arg<T: Class>(arg: &jobject) -> Option<&T> {
    // SAFETY: the caller's guarantee.
    (!arg.is_null()).then(|| unsafe { view(arg) })
}

/// Runs `f` in the frame of this native call; on an error or a panic, makes it the pending
/// exception and gives `None`.
pub(crate) fn catch<R>(
    jni: Jni,
    f: impl for<'l> FnOnce(&mut Env<'l>) -> Result<R, Error<'l>>,
) -> Option<R> {
    // SAFETY: `jni` is this thread's environment (the callers' guarantee), and the frame is this
    // native call's, which `f` (generic over its lifetime) cannot outlive.
    let mut env = unsafe { Env::new(jni) };
    match catch_unwind(AssertUnwindSafe(|| f(&mut env))) {
        Ok(Ok(v)) => Some(v),
        Ok(Err(e)) => {
            raise(&mut env, e);
            None
        }
        Err(payload) => {
            throw_new(
                jni,
                c"java/lang/RuntimeException",
                &format!("Rust panicked: {}", panic_words(&*payload)),
            );
            None
        }
    }
}

/// What a panic said, if it said it as a string.
fn panic_words(payload: &(dyn Any + Send)) -> &str {
    payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied())
        .unwrap_or("a panic with no message")
}

/// Makes `e` the pending exception.
fn raise(env: &mut Env<'_>, e: Error<'_>) {
    let jni = env.jni();
    match e {
        Error::Thrown(t) => {
            // SAFETY: `t` is a live `Throwable`; no exception is pending (the runtime takes each).
            unsafe { jni.throw(raw(&*t)) };
        }
        other => throw_new(jni, other.exception_class(), &other.to_string()),
    }
}

/// Throws a new `class` (slashed) with `message`; whatever was pending is replaced.
fn throw_new(jni: Jni, class: &core::ffi::CStr, message: &str) {
    let message = CString::new(mutf8(message)).unwrap_or_default();
    // SAFETY: this thread's environment; the pending exception, if any, is cleared first so the
    // class can be looked up; `class` is a system class, which every loader sees.
    unsafe {
        if jni.exception_check() {
            jni.exception_clear();
        }
        let c = jni.find_class(class.as_ptr());
        if !c.is_null() {
            jni.throw_new(c, message.as_ptr());
            jni.delete_local_ref(c);
        }
    }
}

/// `s` in modified UTF-8, what `ThrowNew` reads: a character outside the Basic Multilingual
/// Plane as its two surrogates, three bytes each; U+0000 as two bytes.
fn mutf8(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for ch in s.chars() {
        if ch == '\0' {
            out.extend([0xc0, 0x80]);
        } else if (ch as u32) < 0x10000 {
            out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
        } else {
            for unit in ch.encode_utf16(&mut [0; 2]) {
                let u = u32::from(*unit);
                out.extend([
                    0xe0 | (u >> 12) as u8,
                    0x80 | ((u >> 6) & 0x3f) as u8,
                    0x80 | (u & 0x3f) as u8,
                ]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{mutf8, panic_words};

    /// What `callback` says of a panic: its message, as `String` or `&str`, or that it had none.
    #[test]
    fn a_panic_is_said_in_its_own_words() {
        let words = |p: Box<dyn std::any::Any + Send>| panic_words(&*p).to_owned();
        assert_eq!(words(Box::new(String::from("asked to"))), "asked to");
        assert_eq!(words(Box::new("plain")), "plain");
        assert_eq!(words(Box::new(7_u8)), "a panic with no message");
    }

    #[test]
    fn modified_utf8_splits_what_is_outside_the_bmp_and_nul() {
        assert_eq!(mutf8("a\u{e9}"), "a\u{e9}".as_bytes());
        assert_eq!(mutf8("\0"), [0xc0, 0x80]);
        // U+1D11E: the surrogates D834 DD1E, three bytes each.
        assert_eq!(mutf8("\u{1d11e}"), [0xed, 0xa0, 0xb4, 0xed, 0xb4, 0x9e]);
    }
}
