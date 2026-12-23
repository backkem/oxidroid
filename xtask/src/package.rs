//! This folder as a repository of its own, with one commit that holds it whole. It goes to a directory, and nowhere else.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

const MESSAGE: &str = "\
Oxidroid: Android development in pure Rust

No Java, no Kotlin, no Gradle, no NDK: libraries for an app, the tool that builds, packs, signs and
checks one, and two apps to begin from. LINEAGE.md says what it was made from.

Initial public commit.
";

/// Makes `dir`, which is not there yet or empty, that repository. The commit is by whom git says commits here are by, and
/// names whom those before it name beside their authors.
pub fn run(dir: &Path, words: Option<&Path>) -> Result<String, String> {
    let root = crate::root();
    let changed = git(&root, &["status", "--porcelain", "--", "."])?;
    if !changed.is_empty() {
        return Err(format!("not everything here is committed:\n{changed}"));
    }
    if dir.read_dir().is_ok_and(|mut held| held.next().is_some()) {
        return Err(format!("{}: there is something in it", dir.display()));
    }
    let bad = |e| format!("{}: {e}", dir.display());
    std::fs::create_dir_all(dir).map_err(bad)?;
    for name in git(&root, &["ls-files", "-z"])?.split_terminator('\0') {
        let to = dir.join(name);
        std::fs::create_dir_all(to.parent().unwrap_or(dir)).map_err(bad)?;
        std::fs::copy(root.join(name), &to).map_err(|e| format!("{name}: {e}"))?;
    }
    let scanned = crate::check::run(dir, words)?;

    let who = |what| git(&root, &["config", what]);
    git(dir, &["init", "--quiet", "--initial-branch=main"])?;
    git(dir, &["config", "user.name", &who("user.name")?])?;
    git(dir, &["config", "user.email", &who("user.email")?])?;
    // Whatever this machine's git would leave out.
    git(dir, &["add", "--all", "--force"])?;
    let with = "--format=%(trailers:key=Co-Authored-By,unfold,separator=%x0A)";
    let with = git(&root, &["log", with, "--", "."])?;
    let with: BTreeSet<&str> = with.lines().filter(|line| !line.is_empty()).collect();
    let with: Vec<&str> = with.into_iter().collect();
    let message = format!("{MESSAGE}\n{}", with.join("\n"));
    git(dir, &["commit", "--quiet", "--message", &message])?;
    let (here, there) = (tree(&root, "HEAD:./")?, tree(dir, "HEAD^{tree}")?);
    if here != there {
        return Err(format!(
            "the commit holds {there}, and this folder is {here}"
        ));
    }
    let commit = git(dir, &["log", "--format=%H by %an <%ae>"])?;
    let at = dir.display();
    Ok(format!(
        "{scanned}\n{at}: one commit, {commit}, tree {there}"
    ))
}

fn tree(dir: &Path, of: &str) -> Result<String, String> {
    git(dir, &["rev-parse", of])
}

/// What git says in `dir`.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let said = Command::new("git").arg("-C").arg(dir).args(args).output();
    let said = said.map_err(|e| format!("git does not start: {e}"))?;
    if said.status.success() {
        return Ok(String::from_utf8_lossy(&said.stdout).trim_end().to_owned());
    }
    let why = String::from_utf8_lossy(&said.stderr);
    Err(format!("git {}: {}", args.join(" "), why.trim()))
}
