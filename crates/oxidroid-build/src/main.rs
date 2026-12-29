//! `oxidroid-build`: an Android app from its Cargo package, signed and checked.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use oxidroid_build::{
    App, Checked, Error, Settings, check, key, key_of_this_machine, make_key, sign_again, updates,
};

const USAGE: &str = "\
usage: oxidroid-build build [--manifest-path FILE] [-p PACKAGE] [--key FILE] [--out FILE] [--debug]
                            [-- CARGO'S OWN ...]
       oxidroid-build sign APK --key FILE --out FILE
       oxidroid-build check APK
       oxidroid-build key new FILE NAME
       oxidroid-build key show FILE

build  builds the app, signs it and checks it. Without --key it is signed with a key of this machine,
       good for trying it and for nothing else. An APK that is there already is
       written over only if it was signed by the same key. Beside it goes its library with all its names,
       which reads the trace of a crash; the one in the APK is without them.
sign   signs an APK that `build` made with another key, in the place of the one it has: for a key that is kept
       elsewhere than where the app is built. The bytes are those that `build` with that key gives.
check  looks an APK over that `build` made.
key    makes a key and its certificate, for NAME; or says whose a key is.

A key is a PEM file, or a store made by keytool, which opens by the password in OXIDROID_KEY_PASSWORD.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args.as_slice() {
        ["build", rest @ ..] => match Asked::read(rest) {
            Some(asked) => asked.build().map_err(|e| e.to_string()),
            None => Err(USAGE.to_owned()),
        },
        ["sign", apk, "--key", file, "--out", out] => {
            signed(Path::new(apk), Path::new(file), Path::new(out)).map_err(|e| e.to_string())
        }
        ["check", apk] => fs::read(apk)
            .map_err(|e| format!("{apk}: {e}"))
            .and_then(|bytes| check(&bytes).map_err(|e| format!("{apk}: {e}")))
            .map(|checked| say(&checked)),
        ["key", "new", file, name] => make_key(Path::new(file), name)
            .map(|key| {
                println!("{file}: a new key, {}", key.fingerprint());
                println!("Keep it safe: an app signed with it is updated with no other.");
            })
            .map_err(|e| e.to_string()),
        ["key", "show", file] => key(Path::new(file), password().as_deref())
            .map(|key| println!("{}", key.fingerprint()))
            .map_err(|e| e.to_string()),
        _ => Err(USAGE.to_owned()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn password() -> Option<String> {
    std::env::var("OXIDROID_KEY_PASSWORD").ok()
}

/// Signs the APK `apk` with the key in `file`, and writes it to `out`.
fn signed(apk: &Path, file: &Path, out: &Path) -> Result<(), Error> {
    let key = key(file, password().as_deref())?;
    let bytes = fs::read(apk).map_err(|e| Error::at(apk, e))?;
    if let Ok(before) = fs::read(out) {
        updates(&before, &key).map_err(|e| Error::at(out, e))?;
    }
    let (bytes, checked) = sign_again(&bytes, &key).map_err(|e| Error::at(apk, e))?;
    fs::write(out, &bytes).map_err(|e| Error::at(out, e))?;
    say(&checked);
    println!("{}: {} bytes", out.display(), bytes.len());
    Ok(())
}

/// What `build` was asked for.
struct Asked<'a> {
    manifest: &'a Path,
    package: Option<&'a str>,
    key: Option<&'a Path>,
    out: Option<PathBuf>,
    settings: Settings,
}

impl<'a> Asked<'a> {
    fn read(mut args: &'a [&'a str]) -> Option<Asked<'a>> {
        let mut asked = Asked {
            manifest: Path::new("Cargo.toml"),
            package: None,
            key: None,
            out: None,
            settings: Settings::default(),
        };
        loop {
            args = match args {
                [] => return Some(asked),
                ["--", rest @ ..] => {
                    asked.settings.cargo = rest.iter().map(|&a| a.to_owned()).collect();
                    return Some(asked);
                }
                ["--debug", rest @ ..] => {
                    asked.settings.debug = true;
                    rest
                }
                ["--manifest-path", file, rest @ ..] => {
                    asked.manifest = Path::new(file);
                    rest
                }
                ["-p" | "--package", name, rest @ ..] => {
                    asked.package = Some(name);
                    rest
                }
                ["--key", file, rest @ ..] => {
                    asked.key = Some(Path::new(file));
                    rest
                }
                ["--out", file, rest @ ..] => {
                    asked.out = Some(PathBuf::from(file));
                    rest
                }
                _ => return None,
            };
        }
    }

    fn build(self) -> Result<(), Error> {
        // What cargo is told of the network and the lock file holds for finding the package too.
        let more = self.settings.cargo.iter().map(String::as_str);
        let more = more.filter(|a| matches!(*a, "--offline" | "--locked" | "--frozen"));
        let app = App::find(self.manifest, self.package, &more.collect::<Vec<_>>())?;
        let key = match self.key {
            Some(file) => key(file, password().as_deref())?,
            None => {
                let (path, key, new) = key_of_this_machine()?;
                let new = if new { ", made now" } else { "" };
                println!(
                    "signed with this machine's own key, {}{new}",
                    path.display()
                );
                key
            }
        };
        let out = self.out.unwrap_or_else(|| app.apk_path());
        if let Ok(before) = fs::read(&out) {
            updates(&before, &key).map_err(|e| Error::at(&out, e))?;
        }
        let made = app.build(&self.settings, &key)?;
        if let Some(dir) = out.parent() {
            fs::create_dir_all(dir).map_err(|e| Error::at(dir, e))?;
        }
        fs::write(&out, &made.apk).map_err(|e| Error::at(&out, e))?;
        let names = out.with_extension("so");
        fs::write(&names, &made.library).map_err(|e| Error::at(&names, e))?;
        say(&made.checked);
        println!(
            "{}: its library with all its names, to read a crash by",
            names.display()
        );
        println!("{}: {} bytes", out.display(), made.apk.len());
        Ok(())
    }
}

/// Prints what an APK holds.
fn say(checked: &Checked) {
    for (name, size) in &checked.entries {
        println!("{size:>10}  {name}");
    }
    println!("needs {}", checked.needs.join(", "));
    if let Some(id) = &checked.build_id {
        println!("build id {id}");
    }
    println!("signed by {}", checked.fingerprint);
}
