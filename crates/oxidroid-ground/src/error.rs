//! What went wrong, in words.

use std::fmt;
use std::path::Path;

/// Why there is no phone, or no run on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(String);

impl Error {
    pub(crate) fn new(why: impl Into<String>) -> Error {
        Error(why.into())
    }

    pub(crate) fn at(path: &Path, why: impl fmt::Display) -> Error {
        Error(format!("{}: {why}", path.display()))
    }

    pub(crate) fn with<E: fmt::Display>(path: &Path) -> impl Fn(E) -> Error {
        move |why| Error::at(path, why)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl From<oxidroid_build::Error> for Error {
    fn from(why: oxidroid_build::Error) -> Error {
        Error(why.to_string())
    }
}
