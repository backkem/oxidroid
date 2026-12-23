//! The app's library: cargo, told how to link for Android with nothing of Android's here.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead as _, BufReader, IsTerminal as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use oxidroid_link::{EMPTY_ARCHIVE, LIBRARIES, Library};
use serde_json::Value;

use crate::error::Error;

/// What the app is built for: a 64-bit ARM phone.
pub(crate) const TARGET: &str = "aarch64-linux-android";

/// A directory that a build names by another name, so that no app tells where it was built.
pub(crate) type Alias = (PathBuf, String);

/// Writes the stub libraries of Android `level` below `target`; their directory.
pub(crate) fn stubs(target: &Path, level: u32) -> Result<PathBuf, Error> {
    let dir = target.join("oxidroid").join(format!("android-{level}"));
    fs::create_dir_all(&dir).map_err(Error::with(&dir))?;
    let put = |name: &str, bytes: &[u8]| {
        let path = dir.join(name);
        // Left as it is if it is the same: what was linked against it is up to date.
        if fs::read(&path).is_ok_and(|old| old == bytes) {
            return Ok(());
        }
        fs::write(&path, bytes).map_err(Error::with(&path))
    };
    for (name, list) in LIBRARIES {
        let library = Library::parse(name, list).map_err(|e| Error::new(format!("{name}: {e}")))?;
        put(name, &library.stub(level))?;
    }
    // Rust's own unwinder asks for it; what it wants of it, Android's libc has.
    put("libunwind.a", EMPTY_ARCHIVE)?;
    Ok(dir)
}

/// What to build: the package, and whatever else cargo is to be told.
pub(crate) struct Build<'a> {
    pub(crate) manifest: &'a Path,
    pub(crate) package: &'a str,
    pub(crate) library: &'a str,
    /// The app's least Android, whose stubs these are.
    pub(crate) level: u32,
    pub(crate) stubs: &'a Path,
    pub(crate) aliases: &'a [Alias],
    pub(crate) debug: bool,
    pub(crate) more: &'a [String],
}

impl Build<'_> {
    /// Builds the library; its file.
    pub(crate) fn run(&self) -> Result<PathBuf, Error> {
        installed()?;
        for name in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"] {
            if std::env::var_os(name).is_some_and(|v| !v.is_empty()) {
                let why = format!(
                    "{name} is set, and would take the place of what links the app: unset it"
                );
                return Err(Error::new(why));
            }
        }
        let mut flags: Vec<String> = vec!["-Clinker-flavor=ld.lld".into()];
        flags.push(format!("-Lnative={}", self.stubs.display()));
        for flag in [
            &format!("-soname=lib{}.so", self.library),
            "--hash-style=gnu",
            "--no-undefined",
            // Android names it with each frame of a crash, and it finds the library that has the names.
            "--build-id=sha1",
            "-znoexecstack",
            // The largest page a phone's kernel has.
            "-zmax-page-size=16384",
        ] {
            flags.push(format!("-Clink-arg={flag}"));
        }
        for (path, alias) in self.aliases {
            flags.push(format!("--remap-path-prefix={}={alias}", path.display()));
        }
        // JSON's strings and lists are TOML's too.
        let flags = Value::from(flags);

        let mut cargo = cargo();
        cargo.args(["build", "--target", TARGET, "--lib"]);
        // What rustc says comes through here, to be passed on and read.
        let plain = !std::io::stderr().is_terminal();
        let form = if plain {
            "json"
        } else {
            "json-diagnostic-rendered-ansi"
        };
        cargo.args(["--message-format", form]);
        cargo.arg("--manifest-path").arg(self.manifest);
        cargo.args(["--package", self.package]);
        let profile = if self.debug { "dev" } else { "release" };
        cargo.args(["--profile", profile]);
        // The names are kept for whoever reads a crash; the app has a copy without them (`stripped`).
        cargo.args(["--config", &format!("profile.{profile}.strip=\"none\"")]);
        cargo.args(["--config", &format!("target.{TARGET}.linker=\"rust-lld\"")]);
        cargo.args(["--config", &format!("target.{TARGET}.rustflags={flags}")]);
        cargo.args(self.more);
        let cannot = |e| Error::new(format!("cargo does not start: {e}"));
        let mut cargo = cargo.stdout(Stdio::piped()).spawn().map_err(cannot)?;
        let mut wrong = String::new();
        let mut built = None;
        // The last of its name that is a library for the system to load.
        let file = format!("lib{}.so", self.library);
        let said = cargo.stdout.take().map(BufReader::new);
        for line in said.into_iter().flat_map(BufReader::lines) {
            let line = line.map_err(cannot)?;
            let Ok(said) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if let Some(words) = said.pointer("/message/rendered").and_then(Value::as_str) {
                eprint!("{words}");
                wrong.push_str(words);
            }
            let files = said.get("filenames").and_then(Value::as_array);
            let files = files.into_iter().flatten().filter_map(Value::as_str);
            let found = files.map(PathBuf::from).find(|f| f.ends_with(&file));
            built = found.or(built);
        }
        if !cargo.wait().map_err(cannot)?.success() {
            let why = "the library was not built; cargo says why above".to_owned();
            return Err(Error::new(unknown(&wrong, self.level).unwrap_or(why)));
        }
        built.ok_or_else(|| {
            let why = "is no `cdylib`: `crate-type = [\"cdylib\"]` under `[lib]`";
            Error::new(format!("the library of {} {why}", self.package))
        })
    }
}

/// Whether rustc has its own libraries for Android.
fn installed() -> Result<(), Error> {
    match libraries(&["--target", TARGET]) {
        Some(dir) if !dir.is_dir() => Err(Error::new(format!(
            "Rust's libraries for Android are not installed: `rustup target add {TARGET}`"
        ))),
        _ => Ok(()),
    }
}

/// Where rustc has its own libraries, for this machine or for the target it is told. Without an answer, cargo says what
/// is wrong.
fn libraries(target: &[&str]) -> Option<PathBuf> {
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let mut rustc = Command::new(rustc);
    let said = rustc.args(["--print", "target-libdir"]).args(target);
    let dir = String::from_utf8(said.output().ok()?.stdout).ok()?;
    Some(PathBuf::from(dir.trim())).filter(|dir| !dir.as_os_str().is_empty())
}

/// A copy of `library` without its table of names and what debuggers read, which Android asks for neither: made by the tool
/// that rustc brings for its own use.
pub(crate) fn stripped(library: &Path) -> Result<Vec<u8>, Error> {
    let copy = library.with_extension("stripped");
    let tool = format!("rust-objcopy{}", std::env::consts::EXE_SUFFIX);
    // In `lib/rustlib/<this machine>/bin`; and on Linux it wants the LLVM that is in `lib`.
    let (tool, llvm) = libraries(&[])
        .and_then(|dir| {
            let tool = dir.parent()?.join("bin").join(tool);
            Some((tool, dir.ancestors().nth(3)?.to_owned()))
        })
        .ok_or_else(|| Error::new("rustc does not say where it is installed"))?;
    let mut objcopy = Command::new(&tool);
    if cfg!(target_os = "linux") {
        objcopy.env("LD_LIBRARY_PATH", llvm);
    }
    let said = objcopy.arg("--strip-all").arg(library).arg(&copy).output();
    let said = said.map_err(Error::with(&tool))?;
    if !said.status.success() {
        let why = String::from_utf8_lossy(&said.stderr);
        return Err(Error::at(&tool, why.trim()));
    }
    fs::read(&copy).map_err(Error::with(&copy))
}

/// What the linker's words mean where it found no function: one that is newer than `level`, or in none of the
/// libraries an app may use.
fn unknown(words: &str, level: u32) -> Option<String> {
    const LINKERS: &str = "undefined symbol: ";
    let all: Vec<Library> = LIBRARIES
        .iter()
        .filter_map(|(name, list)| Library::parse(name, list).ok())
        .collect();
    let mut told: BTreeMap<&str, String> = BTreeMap::new();
    for line in words.lines() {
        let Some((_, rest)) = line.split_once(LINKERS) else {
            continue;
        };
        let name = rest
            .split(|c: char| c.is_whitespace() || c == '\u{1b}')
            .next()?;
        let found = all.iter().find_map(|l| Some((l, l.symbol(name)?)));
        let what = match found {
            Some((library, symbol)) if symbol.since > level => format!(
                "`{name}` is in {} since Android's API {}, and the app's least is {level}: say \
                 `android:minSdkVersion=\"{}\"`, or look for it at run time with `dlsym`",
                library.soname, symbol.since, symbol.since
            ),
            Some((library, _)) => format!(
                "`{name}` is in {}, which nothing links to: `#[link(name = \"{}\")]`",
                library.soname,
                library
                    .soname
                    .trim_start_matches("lib")
                    .trim_end_matches(".so")
            ),
            None => format!("`{name}` is in none of the libraries of Android that an app may use"),
        };
        told.insert(name, what);
    }
    (!told.is_empty()).then(|| told.into_values().collect::<Vec<_>>().join("\n"))
}

/// The cargo that runs this, or the one on the path.
pub(crate) fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

/// Which of `aliases` is still in `bytes`, by its path with either slash.
pub(crate) fn told<'a>(bytes: &[u8], aliases: &'a [Alias]) -> Option<&'a Path> {
    let paths = aliases.iter().map(|(path, _)| path.as_path());
    paths.into_iter().find(|path| {
        let text = path.to_string_lossy();
        let forms = [
            text.replace('\\', "/"),
            text.replace('/', "\\"),
            text.into_owned(),
        ];
        forms.iter().any(|form| {
            let form = form.as_bytes();
            !form.is_empty() && bytes.windows(form.len()).any(|at| at == form)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::{told, unknown};

    /// The linker's words as `rust-lld` 22 has them.
    #[test]
    fn a_function_the_linker_did_not_find_is_explained() {
        let said = |name: &str, level| {
            let words = format!("rust-lld: error: undefined symbol: {name}\n>>> referenced by x");
            unknown(&words, level).unwrap()
        };
        let newer = said("ANativeWindow_setFrameRate", 28);
        assert!(
            newer.contains("libnativewindow.so since Android's API 30"),
            "{newer}"
        );
        assert!(newer.contains("android:minSdkVersion=\"30\""), "{newer}");
        let unlinked = said("ANativeWindow_setFrameRate", 30);
        assert!(
            unlinked.contains("#[link(name = \"nativewindow\")]"),
            "{unlinked}"
        );
        assert!(said("no_such_thing", 30).contains("in none of the libraries"));
        assert_eq!(unknown("error: mismatched types", 30), None);
    }

    #[test]
    fn a_path_is_found_with_either_slash() {
        let aliases = [("/some/where".into(), "/app".to_owned())];
        for text in ["../some/where/x..", "..\\some\\where\\x.."] {
            assert_eq!(told(text.as_bytes(), &aliases), Some(&*aliases[0].0));
        }
        assert_eq!(told(b"/app/x", &aliases), None);
    }
}
