//! The licences and notices that go along with an app, in the APK as files of `assets/notices/`.
//!
//! A package that an app is made of names them in its `Cargo.toml`, `notices = ["NOTICE"]` under
//! `package.metadata.oxidroid`, and so does the app itself. A list of them is always there, empty if nothing asks for one:
//! so an APK tells by itself whether one is missing.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use crate::error::Error;

/// Where they are in an APK.
const DIR: &str = "assets/notices/";
/// Which there are, `<package>/<file>`, one a line.
const LIST: &str = "assets/notices/list.txt";

/// What a package says under `notices`.
#[derive(Clone, Debug)]
pub(crate) struct Named {
    pub(crate) package: String,
    pub(crate) dir: PathBuf,
    pub(crate) files: Value,
}

/// The files `all` name, and the list of them, by the names they have in the APK.
pub(crate) fn files(all: &[Named]) -> Result<BTreeMap<String, Vec<u8>>, Error> {
    let mut files = BTreeMap::new();
    for Named {
        package,
        dir,
        files: named,
    } in all
    {
        let bad = || {
            let why = "`notices` is a list of files: `notices = [\"NOTICE\"]`";
            Error::new(format!("{package}: {why}"))
        };
        for file in named.as_array().ok_or_else(bad)? {
            let path = dir.join(file.as_str().ok_or_else(bad)?);
            let name = path.file_name().ok_or_else(bad)?.to_string_lossy();
            let bytes = fs::read(&path).map_err(Error::with(&path))?;
            if bytes.is_empty() {
                return Err(Error::at(&path, "a notice with nothing in it"));
            }
            let name = format!("{package}/{name}");
            let before = files.insert(format!("{DIR}{name}"), bytes.clone());
            if before.is_some_and(|before| before != bytes) {
                return Err(Error::new(format!("two notices are named {name}")));
            }
        }
    }
    let list = files.keys().filter_map(|name| name.strip_prefix(DIR));
    let list: String = list.map(|name| format!("{name}\n")).collect();
    files.insert(LIST.to_owned(), list.into_bytes());
    Ok(files)
}

/// Whether an entry of an APK is one of them.
pub(crate) fn is(name: &str) -> bool {
    name.starts_with(DIR)
}

/// Whether `entries`, those of an APK that are notices, are what their list says.
pub(crate) fn check(entries: &BTreeMap<&str, &[u8]>) -> Result<(), Error> {
    let list = entries.get(LIST).ok_or_else(|| {
        let why = "its notices are missing: it has no list of them";
        Error::new(format!("{why}, {LIST}"))
    })?;
    let list = String::from_utf8_lossy(list);
    let listed: BTreeSet<&str> = list.lines().collect();
    let there = entries.iter().filter(|(_, bytes)| !bytes.is_empty());
    let there: BTreeSet<&str> = there
        .filter_map(|(name, _)| name.strip_prefix(DIR))
        .collect();
    if let Some(name) = listed.difference(&there).next() {
        return Err(Error::new(format!("the notice {name} is missing")));
    }
    let more = entries.keys().filter(|name| **name != LIST);
    let mut more = more.filter(|name| !listed.contains(name.strip_prefix(DIR).unwrap_or(name)));
    match more.next() {
        Some(name) => Err(Error::new(format!("an entry nobody asked for: {name}"))),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_apk_tells_of_a_notice_it_is_without() {
        let why = |entries: &[(&'static str, &'static [u8])]| {
            let entries = entries.iter().copied().collect();
            check(&entries).err().map(|e| e.to_string())
        };
        let (list, notice) = (
            (LIST, &b"bindings/NOTICE\n"[..]),
            "assets/notices/bindings/NOTICE",
        );
        assert_eq!(why(&[(LIST, b"")]), None);
        assert_eq!(why(&[list, (notice, b"theirs")]), None);
        for (entries, said) in [
            (&[][..], "it has no list of them"),
            (&[list], "the notice bindings/NOTICE is missing"),
            (
                &[list, (notice, b"")],
                "the notice bindings/NOTICE is missing",
            ),
            (&[(LIST, b""), (notice, b"theirs")], "nobody asked for"),
        ] {
            let why = why(entries).unwrap();
            assert!(why.contains(said), "{why}");
        }
    }
}
