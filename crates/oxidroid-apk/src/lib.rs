//! An APK's own formats, written and read back with no tool of Android's: the manifest and the resources in
//! their binary form, the zip that holds them, and the signature.
//!
//! - [`Resources`] turns `AndroidManifest.xml` and the files of a `res` directory into what an APK holds.
//! - [`write`](fn@write) puts entries into a zip that a phone maps as it is, and [`read`] reads one back.
//! - `Key` and `sign` (the feature `sign`) sign it; `Signed` checks a signature. A key comes from PEM, or
//!   from the store `keytool` makes (`pkcs12`); one of RSA, of whose timing `Key`'s documentation speaks,
//!   needs the feature `rsa`.
//!
//! Nothing here reads a file, a clock or a source of chance: what is needed of them is handed in. The same
//! input gives the same bytes, the signature's among them.
//!
//! ```
//! use oxidroid_apk::{Entry, Resources, read, write};
//!
//! let mut resources = Resources::new();
//! let words = "<resources><string name='name'>Hello</string></resources>";
//! resources.add("values/words.xml", words.into())?;
//! let packed = resources.pack(
//!     "<manifest xmlns:android='http://schemas.android.com/apk/res/android' package='org.example.hello'>
//!          <uses-sdk android:minSdkVersion='34' android:targetSdkVersion='37'/>
//!          <application android:label='@string/name' android:hasCode='false'/>
//!      </manifest>",
//! )?;
//! assert_eq!((packed.about.package.as_str(), packed.about.min_sdk), ("org.example.hello", 34));
//!
//! let apk = write(&[
//!     Entry { name: "AndroidManifest.xml", data: &packed.manifest },
//!     Entry { name: "resources.arsc", data: &packed.table },
//! ])?;
//! assert_eq!(read(&apk)?[1].name, "resources.arsc");
//! # Ok::<(), oxidroid_apk::Error>(())
//! ```
//!
//! The four attributes by which `aapt2` says which SDK an app was compiled against (`compileSdkVersion`,
//! `compileSdkVersionCodename`, `platformBuildVersionCode`, `platformBuildVersionName`) are left out: here it was
//! compiled against none.
#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

mod bytes;
mod error;
#[cfg(feature = "sign")]
mod key;
mod manifest;
#[cfg(feature = "pkcs12")]
mod pkcs12;
mod platform;
mod pool;
#[cfg(feature = "sign")]
mod signature;
mod table;
mod value;
mod xml;
mod zip;

pub use error::Error;
#[cfg(feature = "sign")]
pub use key::{Key, fingerprint};
pub use manifest::{About, Packed};
#[cfg(feature = "sign")]
pub use signature::{Signed, sign};
pub use table::Resources;
pub use zip::{Entry, Read, read, write};
