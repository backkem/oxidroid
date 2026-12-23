//! The lists the stubs are written from.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// What a symbol names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Code.
    Function,
    /// Data.
    Variable,
}

/// A symbol of a library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    /// Its name.
    pub name: String,
    /// What it names.
    pub kind: Kind,
    /// The API level it is there from; 0 for one that has always been.
    pub since: u32,
}

/// One of Android's native libraries, as a linker sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Library {
    /// The name it is loaded by: `libandroid.so`.
    pub soname: String,
    /// Its symbols, sorted by name, each once.
    pub symbols: Vec<Symbol>,
}

/// A line of a list that is not understood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Malformed {
    /// The line, counted from 1.
    pub line: usize,
    /// What is wrong with it.
    pub why: &'static str,
}

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.why)
    }
}

impl core::error::Error for Malformed {}

impl Library {
    /// Reads a list: a symbol a line, `NAME [LEVEL] [var]`, in the order of the names' bytes; `#`
    /// begins a comment. `LEVEL` is the API level the symbol is there from, left out for one that has
    /// always been; `var` says that it names data.
    ///
    /// # Errors
    /// Names the first line that is not such a line, or is out of order.
    pub fn parse(soname: &str, text: &str) -> Result<Library, Malformed> {
        let mut symbols: Vec<Symbol> = Vec::new();
        for (at, line) in text.lines().enumerate() {
            let bad = |why| Malformed { line: at + 1, why };
            let line = line.split('#').next().unwrap_or_default();
            let mut words = line.split_whitespace();
            let Some(name) = words.next() else {
                continue;
            };
            let mut symbol = Symbol {
                name: name.to_owned(),
                kind: Kind::Function,
                since: 0,
            };
            for word in words {
                if word == "var" && symbol.kind == Kind::Function {
                    symbol.kind = Kind::Variable;
                } else if symbol.since == 0 && symbol.kind == Kind::Function {
                    symbol.since = word
                        .parse()
                        .map_err(|_| bad("neither an API level nor `var`"))?;
                } else {
                    return Err(bad("more than a name, a level and `var`"));
                }
            }
            if symbols.last().is_some_and(|last| last.name >= symbol.name) {
                return Err(bad("not after the name before it"));
            }
            symbols.push(symbol);
        }
        Ok(Library {
            soname: soname.to_owned(),
            symbols,
        })
    }

    /// The symbol of this name.
    pub fn symbol(&self, name: &str) -> Option<&Symbol> {
        let at = self
            .symbols
            .binary_search_by(|s| s.name.as_str().cmp(name))
            .ok()?;
        self.symbols.get(at)
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, Library};

    #[test]
    fn a_list_is_read() {
        let l = Library::parse(
            "libc.so",
            "# C's library\n\nabort\nenviron var # data\nmemfd_create 30\nx 31 var\n",
        )
        .unwrap();
        assert_eq!(l.symbols.len(), 4);
        assert_eq!(l.symbol("abort").unwrap().since, 0);
        assert_eq!(l.symbol("environ").unwrap().kind, Kind::Variable);
        assert_eq!(l.symbol("memfd_create").unwrap().since, 30);
        let x = l.symbol("x").unwrap();
        assert_eq!((x.kind, x.since), (Kind::Variable, 31));
        assert_eq!(l.symbol("absent"), None);
    }

    #[test]
    fn a_line_not_understood_is_named() {
        for (text, line) in [
            ("a\nb new\n", 2),
            ("a 30 31\n", 1),
            ("a var 30\n", 1),
            ("b\na\n", 2),
            ("a\na\n", 2),
        ] {
            assert_eq!(
                Library::parse("l.so", text).unwrap_err().line,
                line,
                "{text:?}"
            );
        }
    }
}
