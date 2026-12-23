//! What can go wrong in a call across JNI, as a value: never an exception left pending, never a
//! crash.

use core::fmt;

use crate::{Env, Local, Throwable};

/// Why a call did not give its value. An error of a frame (`'l`): a Java exception is a local
/// reference of it. Returned from a native method (`?` through it), each becomes a Java
/// exception again: the one thrown, or one that says the rest in words.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error<'l> {
    /// Java threw. The exception is no longer pending: it is here.
    Thrown(Local<'l, Throwable>),
    /// A class, method or field is not in this runtime (newer than its API level, or never
    /// there): what was asked, in words.
    Missing(String),
    /// A member added in an API level above the device's: refused before it is looked up, with
    /// the words that say which member, its level and the device's.
    Newer(String),
    /// Java gave null where its declaration promised a value: which call.
    Null(String),
    /// The Rust state a Java object forwards to is gone (closed, or released): which method.
    Closed(&'static str),
    /// No Rust factory was set for a class that Java made by name.
    NoFactory(&'static str),
    /// A value of another class than Rust's type says, where Java erased the type (a
    /// generic's type argument): what, in words.
    WrongType(String),
    /// An abstract class or an interface asked to make an instance.
    Abstract(String),
    /// The bindings disagree with the runtime or with themselves: what, in words. A defect of
    /// the generator's, caught before any call.
    Bindings(String),
    /// The runtime has no `JavaVM` yet: `oxidroid_jni::on_load` did not run.
    NotLoaded,
    /// A JNI function failed without an exception: which, and why.
    Jni(&'static str),
}

impl fmt::Display for Error<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Thrown(_) => write!(f, "Java threw an exception"),
            Self::Missing(what) => write!(f, "{what} is not in this runtime"),
            Self::Newer(what) => write!(f, "{what}"),
            Self::Null(call) => write!(f, "{call} returned null, which its declaration rules out"),
            Self::Closed(method) => {
                write!(f, "{method} was called after its Rust state was closed")
            }
            Self::NoFactory(class) => {
                write!(
                    f,
                    "no Rust factory is set for {}",
                    crate::class::dotted(class)
                )
            }
            Self::WrongType(what) => write!(f, "{what}"),
            Self::Abstract(class) => {
                write!(f, "{class} is abstract: it has no instances of its own")
            }
            Self::Bindings(what) => write!(f, "the bindings disagree with the runtime: {what}"),
            Self::NotLoaded => write!(f, "oxidroid_jni::on_load has not run: there is no JavaVM"),
            Self::Jni(what) => write!(f, "{what}"),
        }
    }
}

impl<'l> Error<'l> {
    /// The error in words, a Java exception's included (its `toString()`).
    pub fn describe(&self, env: &mut Env<'l>) -> String {
        match self {
            Self::Thrown(t) => match t.to_string(env) {
                Ok(Some(s)) => s.to_rust(env).unwrap_or_else(|e| e.to_string()),
                Ok(None) => "an exception whose toString() is null".into(),
                Err(e) => format!("an exception whose toString() failed: {e}"),
            },
            other => other.to_string(),
        }
    }

    /// The Java exception class that says this error, as a slashed name: what a native method
    /// throws for it.
    pub(crate) fn exception_class(&self) -> &'static core::ffi::CStr {
        match self {
            Self::Thrown(_) => c"java/lang/Throwable",
            Self::Missing(_) | Self::Newer(_) => c"java/lang/UnsupportedOperationException",
            Self::Null(_) => c"java/lang/NullPointerException",
            Self::WrongType(_) => c"java/lang/ClassCastException",
            Self::Abstract(_) => c"java/lang/InstantiationException",
            Self::Closed(_) | Self::NoFactory(_) | Self::Bindings(_) | Self::NotLoaded => {
                c"java/lang/IllegalStateException"
            }
            Self::Jni(_) => c"java/lang/RuntimeException",
        }
    }
}
