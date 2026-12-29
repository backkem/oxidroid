//! An APK looked at once more, from the file alone.

use std::collections::{BTreeMap, BTreeSet};

use oxidroid_apk::{Entry, Key, Signed, read, sign, write};
use oxidroid_link::LIBRARIES;
use oxidroid_link::built::Built;

use crate::error::Error;
use crate::notices;

/// What an APK was found to hold.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Checked {
    /// Its entries with their sizes, in the order they have in it.
    pub entries: Vec<(String, usize)>,
    /// The libraries of Android it is linked to.
    pub needs: Vec<String>,
    /// The build id of its library, which Android names with each frame of a crash.
    pub build_id: Option<String>,
    /// The fingerprint of the certificate it is signed with.
    pub fingerprint: String,
}

/// Checks an APK this crate built: every entry is one it writes and at its alignment; the library is
/// one Android's linker takes, for pages of 16 KiB, needs only libraries every app may use, and leaves no name
/// open that none of them has; every notice of its list is there; the signature is good.
///
/// # Errors
/// The first of these that does not hold.
pub fn check(apk: &[u8]) -> Result<Checked, Error> {
    let signed = Signed::check(apk)?;
    let mut checked = Checked {
        entries: Vec::new(),
        needs: Vec::new(),
        build_id: None,
        fingerprint: signed.fingerprint(),
    };
    let (mut library, mut with) = (None, BTreeMap::new());
    for entry in read(apk)? {
        checked
            .entries
            .push((entry.name.to_owned(), entry.data.len()));
        let align = match entry.name {
            "AndroidManifest.xml" | "resources.arsc" | "classes.dex" => 4,
            name if name.starts_with("res/") => 4,
            name if name.starts_with("lib/arm64-v8a/") => {
                let file = name.rsplit('/').next().unwrap_or(name);
                if library.replace(file).is_some() {
                    return Err(Error::new("two native libraries"));
                }
                let built = linked(file, entry.data)?;
                (checked.needs, checked.build_id) = (built.needed, built.build_id);
                16 * 1024
            }
            name if notices::is(name) => {
                with.insert(name, entry.data);
                4
            }
            other => return Err(Error::new(format!("an entry nobody asked for: {other}"))),
        };
        if entry.offset % align != 0 {
            let why = format!("{} is not at a multiple of {align}", entry.name);
            return Err(Error::new(why));
        }
    }
    if library.is_none() {
        return Err(Error::new("no native library"));
    }
    notices::check(&with)?;
    Ok(checked)
}

/// `apk`, which this crate built, signed with `key` in the place of whoever signed it: the same bytes as if it had been
/// built with that key. So the key of an app need never be where the app is built. The APK is checked as it came and as
/// it goes.
///
/// # Errors
/// It does not pass [`check`], or the key cannot sign.
pub fn sign_again(apk: &[u8], key: &Key) -> Result<(Vec<u8>, Checked), Error> {
    check(apk)?;
    let entries = read(apk)?;
    let entries: Vec<Entry> = entries
        .iter()
        .map(|entry| Entry {
            name: entry.name,
            data: entry.data,
        })
        .collect();
    let signed = sign(&write(&entries)?, key)?;
    let checked = check(&signed)?;
    if checked.fingerprint != key.fingerprint() {
        return Err(Error::new("signed with another key than was given"));
    }
    Ok((signed, checked))
}

/// What `file` says of itself, once it is found to be a library that Android loads.
fn linked(file: &str, bytes: &[u8]) -> Result<Built, Error> {
    let bad = |why: String| Error::new(format!("{file}: {why}"));
    let built = Built::read(bytes).map_err(|e| bad(e.to_string()))?;
    if built.soname.as_deref() != Some(file) {
        return Err(bad(format!("calls itself {:?}", built.soname)));
    }
    if let Some(align) = built.load_alignments.iter().find(|&&a| a < 16 * 1024) {
        return Err(bad(format!("a segment for pages of {align} bytes")));
    }
    let mut known = BTreeSet::new();
    for needed in &built.needed {
        let list = LIBRARIES.iter().find(|(name, _)| name == needed);
        let (name, list) =
            list.ok_or_else(|| bad(format!("needs {needed}, which is no app's to use")))?;
        let library = oxidroid_link::Library::parse(name, list).map_err(|e| bad(e.to_string()))?;
        known.extend(library.symbols.into_iter().map(|s| s.name));
    }
    if let Some(open) = built.undefined.iter().find(|s| !known.contains(*s)) {
        return Err(bad(format!(
            "wants {open}, which none of its libraries has"
        )));
    }
    Ok(built)
}
