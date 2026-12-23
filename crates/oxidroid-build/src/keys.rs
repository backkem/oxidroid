//! The key an app is signed with, as a file.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use oxidroid_apk::{Key, Signed};

use crate::error::Error;

/// Reads a key: PEM, as [`make_key`] writes it, or with the feature `pkcs12` the store `keytool` makes, which
/// opens by a password.
///
/// # Errors
/// The file cannot be read, holds no such key, or wants a password.
pub fn key(path: &Path, password: Option<&str>) -> Result<Key, Error> {
    let at = Error::with(path);
    let bytes = fs::read(path).map_err(|e| {
        let hint = match e.kind() {
            ErrorKind::NotFound => ": make one with `oxidroid-build key new`",
            _ => "",
        };
        Error::at(path, format!("the key cannot be read, {e}{hint}"))
    })?;
    if let Ok(text) = str::from_utf8(&bytes)
        && text.contains("-----BEGIN ")
    {
        return Key::from_pem(text).map_err(at);
    }
    if !cfg!(feature = "pkcs12") {
        return Err(Error::with(path)(
            "no PEM, and this is built without `pkcs12`",
        ));
    }
    let password =
        password.ok_or_else(|| Error::with(path)("no PEM file; if it is a store that keytool made, put its password in OXIDROID_KEY_PASSWORD"))?;
    #[cfg(feature = "pkcs12")]
    return Key::from_pkcs12(&bytes, password).map_err(at);
    #[cfg(not(feature = "pkcs12"))]
    Err(Error::new(password))
}

/// Whether a phone that has the app of `before`, an APK, takes one signed by `key` in its place: Android refuses an
/// update by another key.
///
/// # Errors
/// It does not. An APK that cannot be read says nothing against it.
pub fn updates(before: &[u8], key: &Key) -> Result<(), Error> {
    let was = match Signed::check(before) {
        Ok(signed) if signed.fingerprint() != key.fingerprint() => signed.fingerprint(),
        _ => return Ok(()),
    };
    Err(Error::new(format!(
        "signed by another key, {was}, and this one is {}: a phone that has that app refuses this one in its \
         place. Sign with the same key; or, if no phone has it, put it aside",
        key.fingerprint()
    )))
}

/// Makes a key for `name` and writes it to a new file, which on Unix only its owner can read. There is no
/// password on it, and no second one like it: an app signed by it is updated by nothing else.
///
/// # Errors
/// There is a file already, or it cannot be written.
pub fn make_key(path: &Path, name: &str) -> Result<Key, Error> {
    let mut random = [0; 48];
    getrandom::fill(&mut random).map_err(|e| Error::new(format!("no random bytes: {e}")))?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_err(|_| Error::new("the clock is before 1970"))?;
    let key = Key::make(name, now.as_secs(), &random)?;
    let mut how = OpenOptions::new();
    how.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut how, 0o600);
    let text = key.to_pem()?;
    how.open(path)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .map_err(Error::with(path))?;
    Ok(key)
}

/// The key for apps that are only tried: `.oxidroid/tried.pem` in the home directory, made when it is first
/// wanted. Says whether it was made now.
///
/// # Errors
/// There is no home directory, or the key cannot be read or written there.
pub fn key_of_this_machine() -> Result<(PathBuf, Key, bool), Error> {
    let home = std::env::home_dir().ok_or_else(|| Error::new("no home directory"))?;
    let dir = home.join(".oxidroid");
    let path = dir.join("tried.pem");
    if path.exists() {
        let key = key(&path, None)?;
        return Ok((path, key, false));
    }
    fs::create_dir_all(&dir).map_err(Error::with(&dir))?;
    let key = make_key(&path, "Tried with oxidroid")?;
    Ok((path, key, true))
}
