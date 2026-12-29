//! Builds an Android app written in Rust: from its Cargo package to a signed APK, with nothing but Rust's own
//! tools. No SDK, no NDK, no Java.
//!
//! An app is a package whose library is a `cdylib`, with an `AndroidManifest.xml` beside its `Cargo.toml`, and
//! a directory `res` if it has resources. What differs is said in the package's `Cargo.toml`:
//!
//! ```toml
//! [package.metadata.oxidroid]
//! manifest = "AndroidManifest.xml"
//! resources = "res"
//! notices = ["NOTICE"]
//! ```
//!
//! [`App::find`] reads that, and [`App::build`] does the work:
//!
//! 1. the libraries of Android that Rust links against, written from lists of their symbols as of the
//!    app's least Android (`oxidroid-link`): a call newer than that does not link;
//! 2. the app's library, by cargo, linked by the linker Rust brings, with no path of this machine in it;
//! 3. the classes that hand Android's calls to Rust, for the bindings the app depends on. A package of
//!    bindings names their list in its own `Cargo.toml`: `forwarders` under `package.metadata.oxidroid`;
//! 4. the licences and notices that go along: the files that the app, and each package it is made of, names in its
//!    `Cargo.toml` as `notices`, as `assets/notices/<package>/<file>`, and the list of them, `assets/notices/list.txt`;
//! 5. the manifest and the resources in their binary form, everything in one aligned zip, and its signature
//!    (`oxidroid-apk`);
//! 6. [`check`], over what came out.
//!
//! The same sources and the same key give the same APK, byte for byte, as far as rustc gives the same library.
//! [`sign_again`] puts another key's signature on it, where that key is and the sources are not.
//!
//! The program of the same name does this from the command line; [`command`] and [`build`] are what it does, for a program that
//! does more.

mod app;
mod check;
mod command;
mod error;
mod keys;
mod library;
mod notices;

pub use app::{App, Made, Settings};
pub use check::{Checked, check, sign_again};
pub use command::{Built, USAGE, build, command};
pub use error::Error;
pub use keys::{key, key_of_this_machine, make_key, updates};
