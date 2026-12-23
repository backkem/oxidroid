//! What a linker needs to build a library for Android on a machine that has none of Android's own:
//! for each of its native libraries a *stub*, a shared library that names itself and its symbols and
//! holds no code.
//!
//! A linker takes from a shared library only its name and which symbols are in it. Both are facts
//! that can be listed, so the stubs are written from lists ([`Library::parse`], the files of
//! `symbols/`) and nothing of Android's is copied or shipped. On a phone the dynamic linker finds the
//! real library by the same name.
//!
//! - [`Library::stub`] writes one, with the symbols an app may count on from its least API level: a
//!   function newer than that, or one that is in no list, fails the build and not the app's start.
//! - [`built::Built`] reads a library that was built, for the checks before it is packed.
//!
//! Symbols carry no versions here: the dynamic linker then takes a library's default one, which is
//! what the lists mean.
//!
//! ```
//! use oxidroid_link::Library;
//! let log = Library::parse("liblog.so", "__android_log_call_aborter 30\n__android_log_write\n")?;
//! let stub = log.stub(26);
//! let read = oxidroid_link::built::Built::read(&stub).unwrap();
//! assert_eq!(read.soname.as_deref(), Some("liblog.so"));
//! assert!(read.exported.contains("__android_log_write"));
//! assert!(!read.exported.contains("__android_log_call_aborter"));
//! # Ok::<(), oxidroid_link::Malformed>(())
//! ```

#![no_std]

extern crate alloc;

pub mod built;
mod elf;
mod list;

pub use elf::EMPTY_ARCHIVE;
pub use list::{Kind, Library, Malformed, Symbol};

/// Every library an app can be linked against here, by the name it is loaded by, with its list
/// ([`Library::parse`]).
///
/// The lists are cut from Android 17's own symbol files: `LINEAGE.md`, at the repository's root.
pub const LIBRARIES: [(&str, &str); 9] = [
    ("libaaudio.so", include_str!("../symbols/libaaudio.txt")),
    ("libandroid.so", include_str!("../symbols/libandroid.txt")),
    ("libc.so", include_str!("../symbols/libc.txt")),
    (
        "libcamera2ndk.so",
        include_str!("../symbols/libcamera2ndk.txt"),
    ),
    ("libdl.so", include_str!("../symbols/libdl.txt")),
    ("liblog.so", include_str!("../symbols/liblog.txt")),
    ("libm.so", include_str!("../symbols/libm.txt")),
    ("libmediandk.so", include_str!("../symbols/libmediandk.txt")),
    (
        "libnativewindow.so",
        include_str!("../symbols/libnativewindow.txt"),
    ),
];

#[cfg(test)]
mod tests {
    use super::{LIBRARIES, Library};

    #[test]
    fn every_list_is_one() {
        for (soname, text) in LIBRARIES {
            let library = Library::parse(soname, text).unwrap();
            assert!(library.symbols.len() > 10, "{soname}");
        }
    }

    /// What Rust's own `std` leaves for these to define is in them, from the least level the tool takes.
    #[test]
    fn the_unwinder_is_libcs() {
        let (_, text) = LIBRARIES[2];
        let libc = Library::parse("libc.so", text).unwrap();
        assert_eq!(libc.symbol("_Unwind_RaiseException").unwrap().since, 30);
    }
}
