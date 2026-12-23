//! The lists the stub libraries are written from, cut from Android's own symbol files (`*.map.txt`):
//! linker version scripts whose comments say from which API level a symbol is there and for whom.
//!
//! Taken: the symbols any app may use on 64-bit Arm, with the level each is there from. Left out: what
//! is for the system's own parts (`systemapi`, `apex`, `llndk`, `platform-only`, and the versions named
//! `_PRIVATE` and `_PLATFORM`), other processors' and C++ names.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use crate::{put, read, root};

/// The libraries an app here is linked against, by the names of their lists and symbol files.
const LIBRARIES: [&str; 9] = [
    "libaaudio",
    "libandroid",
    "libc",
    "libcamera2ndk",
    "libdl",
    "liblog",
    "libm",
    "libmediandk",
    "libnativewindow",
];

/// The first API level of 64-bit Arm: what is no newer has always been there.
const FIRST: u32 = 21;

pub fn run(dir: &Path, check: bool) -> Result<String, String> {
    let mut said = String::new();
    for library in LIBRARIES {
        let from = format!("{library}.map.txt");
        let symbols = cut(&read(&dir.join(&from))?).map_err(|e| format!("{from}: {e}"))?;
        let mut text = format!(
            "# {library}.so's symbols for an app: NAME [LEVEL] [var]. Cut from {from} by `cargo xtask symbols`.\n"
        );
        for (name, s) in &symbols {
            text.push_str(name);
            if s.since > 0 {
                let _ = write!(text, " {}", s.since);
            }
            text.push_str(if s.data { " var\n" } else { "\n" });
        }
        oxidroid_link::Library::parse(library, &text).map_err(|e| format!("{from}: {e}"))?;
        let to = root().join(format!("crates/oxidroid-link/symbols/{library}.txt"));
        put(&to, &text, check)?;
        let _ = writeln!(said, "{library}: {} symbols", symbols.len());
    }
    Ok(said)
}

#[derive(Debug, Default, PartialEq)]
struct Symbol {
    since: u32,
    data: bool,
}

/// What a line's comment says.
#[derive(Clone, Copy, Debug, Default)]
struct Tags {
    since: Option<u32>,
    data: bool,
    /// Not for an app, or not for this processor.
    out: bool,
}

fn tags(comment: &str) -> Result<Tags, String> {
    let mut all = Tags::default();
    let (mut processors, mut ours) = (false, false);
    let mut own = false;
    for tag in comment.split_whitespace() {
        match tag {
            "var" => all.data = true,
            "arm64" => (processors, ours) = (true, true),
            "arm" | "x86" | "x86_64" | "riscv64" => processors = true,
            "systemapi" | "apex" | "llndk" | "platform-only" => all.out = true,
            _ => {
                let of_ours = tag.strip_prefix("introduced-arm64=");
                let level = of_ours.or_else(|| tag.strip_prefix("introduced="));
                if let Some(level) = level.filter(|_| of_ours.is_some() || !own) {
                    own = of_ours.is_some();
                    all.since = Some(number(level)?);
                }
            }
        }
    }
    all.out |= processors && !ours;
    Ok(all)
}

/// An API level, by its number or the name it had while it was made.
fn number(level: &str) -> Result<u32, String> {
    Ok(match level {
        "Tiramisu" => 33,
        "UpsideDownCake" => 34,
        "VanillaIceCream" => 35,
        _ => level
            .parse()
            .map_err(|_| format!("`{level}` is no API level"))?,
    })
}

fn cut(text: &str) -> Result<BTreeMap<String, Symbol>, String> {
    let mut symbols = BTreeMap::new();
    // The version the lines are in, whether they are its global ones, and how deep in C++ names.
    let mut version: Option<Tags> = None;
    let mut global = false;
    let mut cpp = false;
    for line in text.lines() {
        let (code, comment) = line.split_once('#').unwrap_or((line, ""));
        let code = code.trim();
        if code.is_empty() {
            continue;
        }
        let said = tags(comment)?;
        if let Some(name) = code.strip_suffix('{') {
            if version.is_some() {
                cpp = true;
                continue;
            }
            let name = name.trim();
            let theirs = name.ends_with("_PRIVATE") || name.ends_with("_PLATFORM");
            version = Some(Tags {
                out: said.out || theirs,
                ..said
            });
            // A version's symbols are global until it says otherwise.
            global = true;
        } else if code.starts_with('}') {
            if cpp {
                cpp = false;
            } else {
                version = None;
            }
        } else if let Some(which) = code.strip_suffix(':') {
            global = which == "global";
        } else {
            let of = version.ok_or("a symbol in no version")?;
            let name = code
                .strip_suffix(';')
                .ok_or(format!("`{code}` has no end"))?;
            if of.out || said.out || !global || cpp || name.contains('*') {
                continue;
            }
            let since = said.since.or(of.since).unwrap_or(0);
            let symbol = Symbol {
                since: if since > FIRST { since } else { 0 },
                data: said.data,
            };
            // In two versions: there from the older.
            let last: &mut Symbol = symbols.entry(name.trim().to_owned()).or_insert(Symbol {
                since: symbol.since,
                data: symbol.data,
            });
            last.since = last.since.min(symbol.since);
        }
    }
    Ok(symbols)
}

#[cfg(test)]
mod tests {
    use super::{Symbol, cut};

    #[test]
    fn what_an_app_may_use_is_taken() {
        let text = "
LIBX {
  global:
    always;
    data; # var
    later; # introduced=26
    named; # introduced=UpsideDownCake
    ours; # introduced=21 introduced-arm64=24 introduced-x86=23
    elsewhere; # arm x86
    here; # arm64 riscv64
    theirs; # systemapi introduced=31
    vendors; # llndk
    twice; # introduced=30
  local:
    *;
};
LIBX_N { # introduced=24
  global:
    of_n;
    twice;
    newer; # introduced=36
    extern \"C++\" {
      ns::hidden*;
    };
} LIBX;
LIBX_PLATFORM {
    secret;
} LIBX;
";
        let have = cut(text).unwrap();
        let want = [
            ("always", 0, false),
            ("data", 0, true),
            ("here", 0, false),
            ("later", 26, false),
            ("named", 34, false),
            ("newer", 36, false),
            ("of_n", 24, false),
            ("ours", 24, false),
            ("twice", 24, false),
        ];
        assert_eq!(have.len(), want.len(), "{have:?}");
        for (name, since, data) in want {
            assert_eq!(have.get(name), Some(&Symbol { since, data }), "{name}");
        }
    }
}
