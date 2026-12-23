//! What is wrong, and where.

use alloc::string::{String, ToString};
use core::fmt;

/// Something of an app that cannot be packed, or is not what it should be: in words, with the file and the
/// line where there are any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    /// The file it is in, by the name it was given with; empty for none.
    pub file: String,
    /// The line there, from 1; 0 for none.
    pub line: u32,
    /// What it is.
    pub why: String,
}

impl Error {
    pub(crate) fn new(why: impl Into<String>) -> Error {
        Error {
            file: String::new(),
            line: 0,
            why: why.into(),
        }
    }

    pub(crate) fn at(line: u32, why: impl Into<String>) -> Error {
        Error {
            line,
            ..Error::new(why)
        }
    }

    pub(crate) fn within(self, file: &str) -> Error {
        Error {
            file: file.to_string(),
            ..self
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.file.is_empty() {
            f.write_str(&self.file)?;
            if self.line > 0 {
                write!(f, ":{}", self.line)?;
            }
            f.write_str(": ")?;
        } else if self.line > 0 {
            write!(f, "line {}: ", self.line)?;
        }
        f.write_str(&self.why)
    }
}

impl core::error::Error for Error {}
