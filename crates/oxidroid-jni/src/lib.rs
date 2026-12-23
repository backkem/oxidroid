//! A small runtime for typed bindings to Java over JNI: what generated bindings call, written by
//! hand once, holding every `unsafe` the bindings need but two claims (a class's identity, and a
//! native method's arguments), which the generator makes and says.
//!
//! - **References know where they may go.** A [`Local`] lives in one frame on one thread; a
//!   [`Global`] anywhere. A class is a Rust type seen only behind a reference (`&Leaf`); up the
//!   tree by `Deref`, with no call into Java; down and across by [`Env::cast`], which asks.
//! - **Classes are found through the app's class loader**, kept by [`on_load`], on any thread;
//!   classes, methods and fields are looked up once ([`Method`], [`Field`]) and kept.
//! - **Exceptions are `Result`, null is `Option`.** No exception is ever left pending: each is
//!   taken into an [`Error`], and a native method's `Err` becomes Java's exception again.
//! - **Panics stop at every native entry** ([`native`]), as a `RuntimeException`.
//! - **Threads of Rust's** are attached and detached by [`attach`].
//! - **Rust state behind a Java object** ([`handle`]): a number, not a pointer, so a call after
//!   closing is refused in words, and the state is dropped once.
//! - **An answer by callback is a future** ([`answer`]).
//! - **Arrays of objects** are made here to be given to Java ([`ObjectArray`]).
//!
//! A call's JNI signature is written from its Rust types ([`sig`]), never by hand.

// The sealed traits (`sig::Arg`, `sig::Args`, `sig::Ret`, `FieldValue`, `native::Primitive`) have
// supertraits in private modules whose items use the crate's private types (`Sig`, `jvalue`):
// that is what seals them. Code outside can neither name nor implement them.
#![allow(private_interfaces, private_bounds)]

mod answer;
mod array;
mod class;
mod env;
mod error;
pub mod handle;
mod lang;
pub mod level;
pub mod native;
pub mod raw;
mod refs;
pub mod sig;
mod vm;

pub use answer::{Answer, Answerer, answer};
pub use array::{ByteArray, ObjectArray};
pub use class::{Class, ClassCell, Constructor, Field, Is, Method, lookups};
pub use env::{Env, FieldValue};
pub use error::Error;
pub use lang::{JClass, JString, Throwable};
pub use level::{Level, device_level};
pub use refs::{Global, Local, Object, up};
pub use vm::{AttachError, attach, is_attached, is_loaded, on_load};
