//! The repository's own errands, `cargo xtask <errand>`:
//!
//! ```text
//! cargo xtask symbols DIR [--check]   the lists of crates/oxidroid-link/symbols, from the symbol files in DIR
//! cargo xtask platform DIR [--check]  crates/oxidroid-apk/data/platform.txt, from the framework's resources in DIR
//! cargo xtask check [WORDS]           no script here, no path of a machine, none of the words in the file WORDS; the licences are there, and
//!                                     LINEAGE.md names what is neither Rust, a manifest nor prose
//! cargo xtask package DIR [WORDS]     this folder as a repository of its own in DIR, checked, with one commit
//! cargo xtask next DIR MESSAGE [WORDS]  this folder's state, checked, as the next commit of the checkout DIR, with the
//!                                     message in the file MESSAGE
//! ```
//!
//! What a file of `DIR` is, where it comes from and its licence: `LINEAGE.md`. Nothing is fetched.

mod check;
mod package;
mod platform;
mod symbols;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask symbols|platform DIR [--check], check [WORDS], package DIR [WORDS], or next DIR MESSAGE [WORDS]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args.as_slice() {
        ["symbols", dir] => symbols::run(Path::new(dir), false),
        ["symbols", dir, "--check"] => symbols::run(Path::new(dir), true),
        ["platform", dir] => platform::run(Path::new(dir), false),
        ["platform", dir, "--check"] => platform::run(Path::new(dir), true),
        ["check"] => check::run(&root(), None),
        ["check", words] => check::run(&root(), Some(Path::new(words))),
        ["package", dir] => package::run(Path::new(dir), None, None),
        ["package", dir, words] => package::run(Path::new(dir), None, Some(Path::new(words))),
        ["next", dir, message] => package::run(Path::new(dir), Some(Path::new(message)), None),
        ["next", dir, message, words] => package::run(
            Path::new(dir),
            Some(Path::new(message)),
            Some(Path::new(words)),
        ),
        _ => Err(USAGE.to_owned()),
    };
    match done {
        Ok(said) => {
            println!("{said}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("xtask: {why}");
            ExitCode::FAILURE
        }
    }
}

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes `text` to `path`, or with `check` says whether it is there already.
fn put(path: &Path, text: &str, check: bool) -> Result<(), String> {
    if !check {
        return std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()));
    }
    if read(path)?.replace("\r\n", "\n") == text {
        return Ok(());
    }
    Err(format!("{} is not what its source gives", path.display()))
}
