//! `oxidroid-bindgen`: typed JNI bindings to Android's framework, written as `RULES.md`
//! says for the classes a bind list names, from a model of the API's facts cut
//! once from the signature files of Android's own source tree, at the release tags of each level.
//!
//! ```text
//! oxidroid-bindgen write [--model <model.txt>] --list <bind.list> <dir>
//! oxidroid-bindgen check [--model <model.txt>] --list <bind.list> <dir>
//! oxidroid-bindgen model [--inputs <inputs.txt>] --files <dir> --list <bind.list> [--check]
//!                       [<model.txt>]
//! oxidroid-bindgen declared [--inputs <inputs.txt>] --files <dir> --list <bind.list> [--check]
//!                       [<declared.txt>]
//! ```
//!
//! `write` writes the bound part of a crate's `src/` (every file but `lib.rs`) into `<dir>`;
//! `check` writes nothing and says, file by file, whether `<dir>` holds exactly what it would write,
//! and the first line that differs. Each file goes through `rustfmt` (edition 2024), which lays
//! the code out; comments are wrapped here. Both read the model, by default the one checked in
//! beside the crate (`data/model.txt`). `model` cuts the model for the list from the full inputs in
//! `<dir>`, those `data/inputs.txt` names by URL and SHA-256, and writes it, or with `--check`
//! writes nothing and names the first line where it differs from the one there. `declared` cuts the
//! same model, finds in `<dir>` the file of Android's source tree that declares each of its classes,
//! and writes which it is and the licence its header states (`data/declared.txt`, `src/declared.rs`);
//! the other commands refuse a class that file lacks (`--declared <declared.txt>` names another).
//! The inputs are data: nothing is fetched.
//!
//! `data/model.txt`, and what is written from it, is made from files of the Android Open Source Project, and so is under the
//! Apache License 2.0, with the `NOTICE` beside this crate. The generator is under that or the MIT licence, as you choose.

mod cut;
mod declared;
mod emit;
mod form;
mod inputs;
mod levels;
mod list;
mod model;
mod sha256;
mod signature;
mod text;

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

/// The model checked in beside the crate.
const MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/model.txt");

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("oxidroid-bindgen: {e}");
            ExitCode::from(2)
        }
    }
}

/// What the model is cut from, checked in beside it.
const INPUTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/inputs.txt");

/// Where each class is declared, checked in beside them.
const DECLARED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/declared.txt");

/// The parsed command line.
struct Args {
    command: String,
    inputs: PathBuf,
    files: Option<PathBuf>,
    list: PathBuf,
    model: PathBuf,
    declared: PathBuf,
    check: bool,
    path: Option<PathBuf>,
}

fn args(raw: Vec<String>) -> Result<Args, String> {
    let mut it = raw.into_iter();
    let command = it
        .next()
        .ok_or("no command: write, check, model or declared")?;
    let (mut inputs, mut files, mut list, mut model, mut path) = (None, None, None, None, None);
    let (mut declared, mut check) = (None, false);
    while let Some(a) = it.next() {
        let mut value = || it.next().ok_or(format!("{a} wants a value"));
        match a.as_str() {
            "--inputs" => inputs = Some(PathBuf::from(value()?)),
            "--files" => files = Some(PathBuf::from(value()?)),
            "--list" => list = Some(PathBuf::from(value()?)),
            "--model" => model = Some(PathBuf::from(value()?)),
            "--declared" => declared = Some(PathBuf::from(value()?)),
            "--check" => check = true,
            _ if path.is_none() && !a.starts_with("--") => path = Some(PathBuf::from(a)),
            _ => return Err(format!("`{a}` is not understood")),
        }
    }
    Ok(Args {
        command,
        inputs: inputs.unwrap_or_else(|| PathBuf::from(INPUTS)),
        files,
        list: list.ok_or("no --list")?,
        model: model.unwrap_or_else(|| PathBuf::from(MODEL)),
        declared: declared.unwrap_or_else(|| PathBuf::from(DECLARED)),
        check,
        path,
    })
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The model and the list, every class of both declared in a file under Apache's licence.
fn inputs(
    model: &Path,
    list: &Path,
    declared: &Path,
) -> Result<(model::Model, list::List), String> {
    let m = form::read(&read(model)?).map_err(|e| format!("{}: {e}", model.display()))?;
    let l = list::List::parse(&read(list)?)?;
    declared::Declared::parse(&read(declared)?)?.covers(&m, &l)?;
    Ok((m, l))
}

/// Every file the model and the list give, formatted.
fn generate(m: &model::Model, l: &list::List) -> Result<BTreeMap<String, String>, String> {
    let generator = emit::Gen::new(m, l)?;
    let mut files = BTreeMap::new();
    for (path, text) in generator.files()? {
        files.insert(path, rustfmt(&text)?);
    }
    files.insert("forwarders.txt".into(), generator.forwarders()?);
    Ok(files)
}

/// The model cut from the full inputs in `dir` for the list.
fn cut_model(
    a: &Args,
    inputs: &inputs::Inputs,
    dir: &Path,
    list: &list::List,
) -> Result<model::Model, String> {
    let fetched = |f: &inputs::File| -> Result<(String, u64), String> {
        let path = dir.join(&f.name);
        let text = read(&path)?;
        if sha256::hex(text.as_bytes()) != f.sha256 {
            return Err(format!(
                "{}: not the file the inputs name (its SHA-256 differs)",
                path.display()
            ));
        }
        let bytes = text.len() as u64;
        Ok((text, bytes))
    };
    let mut texts = levels::Texts::default();
    let (mut sources, mut licences) = (Vec::new(), Vec::new());
    for i in &inputs.api {
        let (text, bytes) = fetched(&i.file)?;
        signature::parse(&text, texts.at(i.level)).map_err(|e| format!("{}: {e}", i.file.name))?;
        sources.push(model::Source {
            level: Some(i.level),
            name: i.file.name.clone(),
            bytes,
            sha256: i.file.sha256.clone(),
            url: i.file.url.clone(),
        });
    }
    for f in &inputs.licences {
        let says = inputs::licence(&fetched(f)?.0).map_err(|e| format!("{}: {e}", f.url))?;
        licences.push(model::Licence {
            sha256: f.sha256.clone(),
            url: f.url.clone(),
            says: says.into(),
        });
    }
    // What is written by hand is of every level; a class a text has is the text's.
    for name in &inputs.by_hand {
        let text = read(&a.inputs.with_file_name(name))?;
        for api in texts.all() {
            signature::parse(&text, api).map_err(|e| format!("{name}: {e}"))?;
        }
        let (sha256, url) = (sha256::hex(text.as_bytes()), format!("data/{name}"));
        sources.push(model::Source {
            level: None,
            name: name.clone(),
            bytes: text.len() as u64,
            sha256: sha256.clone(),
            url: url.clone(),
        });
        licences.push(model::Licence {
            sha256,
            url,
            says: "this project's own, written by hand from no file of Android's".into(),
        });
    }
    cut::cut(&texts, list, sources, licences)
}

/// Writes `text` to `to`, or with `--check` says whether it is what is there.
fn put(a: &Args, to: &Path, text: &str) -> Result<bool, String> {
    if !a.check {
        std::fs::write(to, text).map_err(|e| format!("{}: {e}", to.display()))?;
        println!("wrote {}: {} lines", to.display(), text.lines().count());
        return Ok(true);
    }
    Ok(match first_difference(&read(to)?, text) {
        None => {
            println!(
                "PASS: {} is the cut, {} lines",
                to.display(),
                text.lines().count()
            );
            true
        }
        Some((n, h, w)) => {
            println!(
                "FAIL: {} differs from the cut at line {n}\n    has: {h}\n    cut: {w}",
                to.display()
            );
            false
        }
    })
}

/// Each file of `files` against `dir`: a line per file, and whether all are the same.
fn compare(files: &BTreeMap<String, String>, dir: &Path) -> (bool, String) {
    let mut same = true;
    let mut out = String::new();
    for (path, text) in files {
        let have = std::fs::read_to_string(dir.join(path)).unwrap_or_default();
        match first_difference(&have, text) {
            None => out.push_str(&format!(
                "  {path}: the same, {} lines\n",
                text.lines().count()
            )),
            Some((n, h, w)) => {
                same = false;
                out.push_str(&format!(
                    "  {path}: differs at line {n}\n    has:    {h}\n    writes: {w}\n"
                ));
            }
        }
    }
    out.push_str(&format!(
        "{}: {} files\n",
        if same { "PASS" } else { "FAIL" },
        files.len()
    ));
    (same, out)
}

fn run(raw: Vec<String>) -> Result<bool, String> {
    let a = args(raw)?;
    match a.command.as_str() {
        "write" => {
            let dir = a.path.as_ref().ok_or("no directory")?;
            let (m, l) = inputs(&a.model, &a.list, &a.declared)?;
            for (path, text) in &generate(&m, &l)? {
                let to = dir.join(path);
                if let Some(parent) = to.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("{}: {e}", parent.display()))?;
                }
                std::fs::write(&to, text).map_err(|e| format!("{}: {e}", to.display()))?;
                println!("wrote {path}");
            }
            Ok(true)
        }
        "check" => {
            let dir = a.path.as_ref().ok_or("no directory")?;
            let (m, l) = inputs(&a.model, &a.list, &a.declared)?;
            let (same, report) = compare(&generate(&m, &l)?, dir);
            print!("{report}");
            Ok(same)
        }
        "model" | "declared" => {
            let dir = a.files.as_ref().ok_or("no --files")?;
            let inputs = inputs::Inputs::parse(&read(&a.inputs)?)?;
            let l = list::List::parse(&read(&a.list)?)?;
            let m = cut_model(&a, &inputs, dir, &l)?;
            let (to, text) = if a.command == "model" {
                declared::Declared::parse(&read(&a.declared)?)?.covers(&m, &l)?;
                (Path::new(MODEL), form::write(&m))
            } else {
                let declared = declared::Declared::of(&m, &inputs, dir)?;
                (Path::new(DECLARED), declared.write())
            };
            put(&a, a.path.as_deref().unwrap_or(to), &text)
        }
        other => Err(format!(
            "`{other}` is not a command: write, check, model or declared"
        )),
    }
}

fn first_difference(have: &str, want: &str) -> Option<(usize, String, String)> {
    let (mut h, mut w) = (have.lines(), want.lines());
    for n in 1.. {
        match (h.next(), w.next()) {
            (None, None) => return None,
            (a, b) if a == b => continue,
            (a, b) => {
                let show =
                    |x: Option<&str>| x.map(str::to_string).unwrap_or_else(|| "(the end)".into());
                return Some((n, show(a), show(b)));
            }
        }
    }
    None
}

/// `text` through `rustfmt --edition 2024`.
fn rustfmt(text: &str) -> Result<String, String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout", "--quiet"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("rustfmt: {e}"))?;
    child
        .stdin
        .take()
        .ok_or("rustfmt: no input")?
        .write_all(text.as_bytes())
        .map_err(|e| format!("rustfmt: {e}"))?;
    let out = child
        .wait_with_output()
        .map_err(|e| format!("rustfmt: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "rustfmt refused what was written:\n{}\n--- the text ---\n{text}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("rustfmt: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `oxidroid-framework/src` is what the model in `data/` gives, byte for byte.
    #[test]
    fn the_framework_back_byte_for_byte() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let (m, l) = inputs(
            Path::new(MODEL),
            &here.join("../oxidroid-framework/bind.list"),
            Path::new(DECLARED),
        )
        .unwrap();
        let (same, report) = compare(
            &generate(&m, &l).unwrap(),
            &here.join("../oxidroid-framework/src"),
        );
        assert!(same, "{report}");
    }
}
