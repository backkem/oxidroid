//! Where each class of a model is declared, and the licence stated there: `data/declared.txt`, the
//! evidence that what the bindings are made from is under Apache's licence. The signature files a
//! model is cut from state none themselves.
//!
//! It is written by `oxidroid-bindgen declared` from files of Android's source tree that lie
//! outside this repository, at the revisions `data/inputs.txt` names for the highest level. Of a
//! file three things are looked at: its header, whether it declares the class, and whether the
//! names of the class's members in the model occur in its code (one that does not would come from
//! another file, whose header would count). Nothing is taken from it but its SHA-256.
//!
//! ```text
//! file SHA256 URL
//!   states Apache-2.0 | nothing
//!   build-file SHA256 URL Apache-2.0      only where the file states nothing
//!   declares CLASS                        one line each, by binary name
//! ```
//!
//! [`Declared::covers`] refuses a class it lacks; reading refuses any other licence.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::inputs::{Inputs, TREE, source_tree};
use crate::list::List;
use crate::model::{Class, Model, dotted};
use crate::sha256;

/// The one licence there is, by its SPDX name.
const APACHE: &str = "Apache-2.0";

/// The header of a file under it, after the copyright line, in the words the licence itself gives
/// for the purpose; a header that says less, more or something else is refused.
const HEADER: &str = "Licensed under the Apache License, Version 2.0 (the \"License\"); you may \
    not use this file except in compliance with the License. You may obtain a copy of the License \
    at http://www.apache.org/licenses/LICENSE-2.0 Unless required by applicable law or agreed to \
    in writing, software distributed under the License is distributed on an \"AS IS\" BASIS, \
    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the License for \
    the specific language governing permissions and limitations under the License.";

/// Whose files they are.
const HOLDER: &str = "The Android Open Source Project";

/// The head of the data file.
const HEAD: &str = "\
# Where each class of `model.txt` is declared in Android's source tree, at the highest level, and
# the licence stated there. Written by `oxidroid-bindgen declared`; `src/declared.rs` says how.
#
#   file SHA256 URL             the file that declares the classes below it
#   states Apache-2.0           its header is the one Apache's licence gives for the purpose
#   states nothing              it has no header that names a licence, and
#   build-file SHA256 URL Apache-2.0   the build file of its directory names this licence, alone
#   declares CLASS              a class the file declares, by its binary name
";

/// A file and its classes.
#[derive(Debug, Clone, PartialEq, Eq)]
struct File {
    sha256: String,
    /// Where the file has no header that names a licence: the build file that does, its SHA-256
    /// and URL.
    build_file: Option<(String, String)>,
    classes: BTreeSet<String>,
}

/// The files that declare a model's classes, by URL.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Declared {
    files: BTreeMap<String, File>,
}

/// The resource classes Android's build writes: from which file, how an item of it is written, and
/// the build file of its directory. A name of the item is put for `@`.
struct Resource {
    class: &'static str,
    path: &'static str,
    item: &'static str,
    build_file: &'static str,
}

const RESOURCES: [Resource; 2] = [
    Resource {
        class: "android/Manifest$permission",
        path: "core/res/AndroidManifest.xml",
        item: "<permission android:name=\"android.permission.@\"",
        build_file: "core/res/Android.bp",
    },
    Resource {
        class: "android/R$drawable",
        path: "core/res/res/values/public-final.xml",
        item: "<public type=\"drawable\" name=\"@\"",
        build_file: "core/res/Android.bp",
    },
];

/// The project the resource classes are of.
const FRAMEWORK: &str = "frameworks/base";

/// Whether a class is one of `java.*`, which `data/java.txt` holds and no file of Android's gave.
fn by_hand(class: &str) -> bool {
    class.starts_with("java/") || class.starts_with("java.")
}

impl Declared {
    /// Finds and looks at the file of every class of `model` under `dir`, where a file lies as
    /// `platform/<project>/<revision>/<path>`.
    pub fn of(model: &Model, inputs: &Inputs, dir: &Path) -> Result<Declared, String> {
        let roots = roots(inputs)?;
        let mut declared = Declared::default();
        for (binary, class) in model.classes.values().map(|c| (&c.binary, c)) {
            if by_hand(binary) {
                continue;
            }
            let (url, at) = find(binary, &roots, dir)?;
            let text = read(&at)?;
            let looked = look(binary, class, &text);
            let states = looked.map_err(|e| format!("{binary}: {url} {e}"))?;
            let build_file = match (states, resource(binary)) {
                (true, _) => None,
                (false, None) => {
                    return Err(format!(
                        "{binary}: {url} has no header that states a licence"
                    ));
                }
                (false, Some(r)) => {
                    let (url, at) = beside(&url, &at, r)?;
                    let text = read(&at)?;
                    build_file(&text).map_err(|e| format!("{binary}: {url} {e}"))?;
                    Some((sha256::hex(text.as_bytes()), url))
                }
            };
            declared
                .files
                .entry(url)
                .or_insert_with(|| File {
                    sha256: sha256::hex(text.as_bytes()),
                    build_file,
                    classes: BTreeSet::new(),
                })
                .classes
                .insert(binary.clone());
        }
        Ok(declared)
    }

    /// The data file's text.
    pub fn write(&self) -> String {
        let mut out = String::from(HEAD);
        for (url, f) in &self.files {
            out.push_str(&format!("file {} {url}\n", f.sha256));
            match &f.build_file {
                None => out.push_str(&format!("  states {APACHE}\n")),
                Some((sha256, url)) => out.push_str(&format!(
                    "  states nothing\n  build-file {sha256} {url} {APACHE}\n"
                )),
            }
            for c in &f.classes {
                out.push_str(&format!("  declares {c}\n"));
            }
        }
        out
    }

    /// Reads the data file. A file outside the source tree is refused, and one that states another
    /// licence.
    pub fn parse(text: &str) -> Result<Declared, String> {
        let mut d = Declared::default();
        let mut now: Option<String> = None;
        // Whether the file being read has its licence, stated by itself or by a build file.
        let mut stated = true;
        for (n, line) in text.lines().enumerate() {
            let at = |e: String| format!("declared, line {}: {e}", n + 1);
            let w: Vec<&str> = line.split_whitespace().collect();
            if let ["file", sha256, url] = w.as_slice() {
                source_tree(url).map_err(at)?;
                if !stated {
                    return Err(at("no licence is given for the file before it".into()));
                }
                let file = File {
                    sha256: sha256.to_string(),
                    build_file: None,
                    classes: BTreeSet::new(),
                };
                if d.files.insert(url.to_string(), file).is_some() {
                    return Err(at(format!("{url} is there twice")));
                }
                (now, stated) = (Some(url.to_string()), false);
                continue;
            }
            let file = now.as_ref().and_then(|u| d.files.get_mut(u));
            match (w.as_slice(), file) {
                ([], _) => {}
                ([first, ..], _) if first.starts_with('#') => {}
                (["states", "nothing"], Some(_)) => {}
                (["states", APACHE], Some(_)) => stated = true,
                (["build-file", sha256, url, APACHE], Some(f)) => {
                    source_tree(url).map_err(at)?;
                    f.build_file = Some((sha256.to_string(), url.to_string()));
                    stated = true;
                }
                (["states", other @ ..] | ["build-file", _, _, other @ ..], Some(_)) => {
                    return Err(at(format!(
                        "`{}`, where the bindings are under {APACHE} alone: take what its classes \
                         are for out of `bind.list`",
                        other.join(" ")
                    )));
                }
                (["declares", class], Some(f)) if stated => {
                    f.classes.insert(class.to_string());
                }
                _ => return Err(at(format!("`{line}` is not understood"))),
            }
        }
        if !stated {
            return Err("declared: no licence is given for the last file".into());
        }
        Ok(d)
    }

    /// Refuses, in words, a model or a list with a class whose declaring file is not here.
    pub fn covers(&self, model: &Model, list: &List) -> Result<(), String> {
        let have: BTreeSet<String> = self
            .files
            .values()
            .flat_map(|f| f.classes.iter().map(|c| dotted(c)))
            .collect();
        let listed = list
            .classes
            .iter()
            .flat_map(|c| std::iter::once(&c.name).chain(c.identities.iter().map(|i| &i.name)))
            .chain(list.identities.iter().map(|i| &i.name));
        for class in listed.chain(model.classes.keys()) {
            if !by_hand(class) && !have.contains(class) {
                return Err(format!(
                    "{class}: `data/declared.txt` does not say which file declares it, so the \
                     licence of its bindings is not known. Fetch that file of Android's source \
                     tree, outside this repository, and run `oxidroid-bindgen declared` ({})",
                    crate::declared::HOW
                ));
            }
        }
        Ok(())
    }
}

/// How files are laid out for the command.
const HOW: &str = "`--files <dir>`, the file at `<dir>/platform/<project>/<revision>/<path>`, its \
    revision the one `data/inputs.txt` names for the project at the highest level";

/// The projects and revisions of the highest level's signature files.
fn roots(inputs: &Inputs) -> Result<Vec<(String, String)>, String> {
    let top = inputs.api.iter().map(|a| a.level).max();
    let mut out = Vec::new();
    for a in inputs.api.iter().filter(|a| Some(a.level) == top) {
        let (project, revision) = source_tree(&a.file.url)?;
        out.push((project.to_string(), revision.to_string()));
    }
    Ok(out)
}

fn resource(binary: &str) -> Option<&'static Resource> {
    RESOURCES.iter().find(|r| r.class == binary)
}

/// The URL of a class's file, and where it lies under `dir`: exactly one.
fn find(binary: &str, roots: &[(String, String)], dir: &Path) -> Result<(String, PathBuf), String> {
    let outer = binary.split('$').next().unwrap_or(binary);
    let mut found = Vec::new();
    for (project, revision) in roots {
        let root = dir.join("platform").join(project).join(revision);
        let paths = match resource(binary) {
            Some(r) if project == FRAMEWORK && root.join(r.path).is_file() => vec![r.path.into()],
            Some(_) => Vec::new(),
            None => ending_in(&root, &format!("/{outer}.java"))?,
        };
        for path in paths {
            let url = format!("{TREE}{project}/+/{revision}/{path}");
            source_tree(&url)?;
            found.push((url, root.join(path)));
        }
    }
    match found.len() {
        0 => Err(format!(
            "{binary}: the file that declares it is not there: {HOW}"
        )),
        1 => Ok(found.remove(0)),
        _ => Err(format!(
            "{binary}: more than one file could declare it: {}",
            found
                .iter()
                .map(|f| f.0.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// The paths under `root`, written with `/`, that end in `end`.
fn ending_in(root: &Path, end: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut dirs = vec![(root.to_path_buf(), String::new())];
    while let Some((dir, prefix)) = dirs.pop() {
        if !dir.is_dir() {
            continue;
        }
        let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
            let path = format!("{prefix}/{}", entry.file_name().to_string_lossy());
            if entry.path().is_dir() {
                dirs.push((entry.path(), path));
            } else if path.ends_with(end) {
                out.push(path.trim_start_matches('/').to_string());
            }
        }
    }
    out.sort();
    Ok(out)
}

/// The build file of a resource's directory: its URL and where it lies, beside the file at `at`.
fn beside(url: &str, at: &Path, r: &Resource) -> Result<(String, PathBuf), String> {
    let root = url.strip_suffix(r.path).ok_or("not a resource's file")?;
    let up = r.path.split('/').count();
    let dir = at.ancestors().nth(up).ok_or("not a resource's file")?;
    Ok((format!("{root}{}", r.build_file), dir.join(r.build_file)))
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Looks at a file: whether its header states Apache's licence (or nothing); that it declares the
/// class; that the names of the class's members occur in its code.
fn look(binary: &str, class: &Class, text: &str) -> Result<bool, String> {
    let names = class.members.keys().filter(|k| !k.starts_with("<init>"));
    let mut names = names.map(|k| k.split('(').next().unwrap_or(k));
    let foreign = |n: &str| {
        format!(
            "does not name `{n}`, which the model has on the class: it comes from another file, \
             whose licence is not looked at"
        )
    };
    if let Some(r) = resource(binary) {
        if let Some(n) = names.find(|n| !text.contains(&r.item.replace('@', n))) {
            return Err(foreign(n));
        }
        return header(&between(text, "<!--", "-->"));
    }
    let words = code(text);
    let (package, path) = binary.rsplit_once('/').unwrap_or(("", binary));
    let of_package = words.iter().position(|w| w == "package").is_some_and(|p| {
        words[p + 1..].starts_with(&package.split('/').map(String::from).collect::<Vec<_>>())
    });
    let kinds = ["class", "interface", "enum", "record"];
    let declares = |name: &str| {
        words
            .windows(2)
            .any(|w| kinds.contains(&w[0].as_str()) && w[1] == name)
    };
    if !of_package || !path.split('$').all(declares) {
        return Err("does not declare it".into());
    }
    let have: BTreeSet<&str> = words.iter().map(String::as_str).collect();
    if let Some(n) = names.find(|n| !have.contains(n)) {
        return Err(foreign(n));
    }
    header(&between(text, "/*", "*/"))
}

/// The words of the comment a file opens with, or none: what stands before it may only be space or
/// XML's own first line.
fn between(text: &str, open: &str, close: &str) -> String {
    let start = text.trim_start();
    let start = match start.strip_prefix("<?xml") {
        Some(rest) => rest.split_once("?>").map_or("", |r| r.1).trim_start(),
        None => start,
    };
    let comment = start.strip_prefix(open).and_then(|r| r.split_once(close));
    comment.map_or(String::new(), |c| {
        c.0.split_whitespace()
            .map(|w| {
                w.trim_start_matches("/*")
                    .trim_end_matches("*/")
                    .trim_start_matches('*')
            })
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    })
}

/// Whether a header states Apache's licence: the copyright line of Android's project (before it at
/// most the file's own name) and [`HEADER`], and no word more. One that states nothing of a
/// licence is `false`; any other is refused.
fn header(words: &str) -> Result<bool, String> {
    let of_a_licence = ["licen", "copyright", "public domain", "spdx"];
    let lower = words.to_ascii_lowercase();
    if !of_a_licence.iter().any(|w| lower.contains(w)) {
        return Ok(false);
    }
    let copyright = words.strip_suffix(HEADER).map(str::trim).and_then(|c| {
        let c = match c.split_once(' ') {
            Some((name, rest)) if name.starts_with("//") => rest,
            _ => c,
        };
        let years = c.strip_prefix("Copyright ")?.strip_suffix(HOLDER)?;
        let years = years.trim_start_matches("(C)").trim_start_matches("(c)");
        years
            .chars()
            .all(|c| c.is_ascii_digit() || " ,-".contains(c))
            .then_some(())
    });
    match copyright {
        Some(()) => Ok(true),
        None => Err(format!(
            "has a header that is not the one of {APACHE}, so the licence of its bindings is in \
             question: `{words}`"
        )),
    }
}

/// The identifiers of Java's text in order, without its comments, strings and characters.
fn code(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(r) = rest.strip_prefix("//") {
            rest = r.split_once('\n').map_or("", |r| r.1);
        } else if let Some(r) = rest.strip_prefix("/*") {
            rest = r.split_once("*/").map_or("", |r| r.1);
        } else if c == '"' || c == '\'' {
            let mut chars = rest[1..].char_indices();
            let mut end = rest.len();
            while let Some((i, d)) = chars.next() {
                if d == '\\' {
                    chars.next();
                } else if d == c || d == '\n' {
                    end = i + 2;
                    break;
                }
            }
            rest = &rest[end..];
        } else if c.is_alphanumeric() || c == '_' {
            let end = rest
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            out.push(rest[..end].to_string());
            rest = &rest[end..];
        } else {
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// A build file whose package has one licence by default, declared in it with one kind: Apache's.
fn build_file(text: &str) -> Result<(), String> {
    let quoted = |after: &str, from: &str| -> Vec<String> {
        let list = from.split_once(after).and_then(|r| r.1.split_once('['));
        let list = list.and_then(|r| r.1.split_once(']')).map_or("", |r| r.0);
        list.split('"')
            .skip(1)
            .step_by(2)
            .map(String::from)
            .collect()
    };
    let named = quoted("default_applicable_licenses:", text);
    let kinds = match named.as_slice() {
        [name] => text
            .split("\nlicense {")
            .skip(1)
            .map(|l| l.split_once("\n}").map_or(l, |l| l.0))
            .find(|l| l.contains(&format!("name: \"{name}\"")))
            .map_or_else(Vec::new, |l| quoted("license_kinds:", l)),
        _ => Vec::new(),
    };
    if kinds != [format!("SPDX-license-identifier-{APACHE}")] {
        return Err(format!(
            "does not give its package {APACHE} alone, but {named:?} of the kinds {kinds:?}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const REV: &str = "008444ab4b0b846a884dcbe6de97d8d5cd4e7451";

    fn here(name: &str) -> String {
        read(&Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap()
    }

    fn refused<T>(r: Result<T, String>, words: &str) {
        let e = r.map(|_| ()).unwrap_err();
        assert!(e.contains(words), "`{e}` lacks `{words}`");
    }

    fn model(classes: &str) -> Model {
        crate::form::read(&format!(
            "oxidroid-bindgen model 2\nlicence 00 data/x theirs\n{classes}"
        ))
        .unwrap()
    }

    /// A Java file: the licence's own header over `body`.
    fn java(body: &str) -> String {
        format!("/*\n * Copyright (C) 2006 {HOLDER}\n *\n * {HEADER}\n */\n\n{body}\n")
    }

    /// The file checked in is what the command writes, of the inputs checked in, and holds every
    /// class of the model and of the list checked in.
    #[test]
    fn the_file_checked_in_covers_the_model_and_the_list() {
        let text = here("data/declared.txt");
        let d = Declared::parse(&text).unwrap();
        assert_eq!(d.write(), text);
        let list = List::parse(&here("../oxidroid-framework/bind.list")).unwrap();
        let m = crate::form::read(&here("data/model.txt")).unwrap();
        d.covers(&m, &list).unwrap();
        let roots = roots(&Inputs::parse(&here("data/inputs.txt")).unwrap()).unwrap();
        for url in d.files.keys() {
            let (project, revision) = source_tree(url).unwrap();
            assert!(roots.contains(&(project.into(), revision.into())), "{url}");
        }
    }

    #[test]
    fn a_class_nobody_looked_up_is_refused_with_what_to_do() {
        let file = format!(
            "file 00 {TREE}frameworks/base/+/{REV}/core/java/a/B.java\n  states Apache-2.0\n"
        );
        let d = Declared::parse(&format!("{file}  declares a/B\n  declares a/B$C\n")).unwrap();
        let m =
            model("class a/B class 34\nclass a/B$C class 34\nclass java/lang/Object class 34\n");
        let list = |text: &str| List::parse(&format!("min-sdk 34\n{text}")).unwrap();
        d.covers(&m, &list("class a.B\n")).unwrap();
        let more = model("class a/B class 34\nclass a/D class 34\n");
        refused(
            d.covers(&more, &list("class a.B\n")),
            "a.D: `data/declared.txt`",
        );
        // The list alone names it, the model not yet.
        let unknown = d.covers(&m, &list("class a.E\n"));
        refused(unknown, "run `oxidroid-bindgen declared`");
    }

    #[test]
    fn another_licence_in_the_file_is_refused() {
        let file = format!("file 00 {TREE}frameworks/base/+/{REV}/core/java/a/B.java\n");
        let parse = |rest: &str| Declared::parse(&format!("{file}{rest}  declares a/B\n"));
        parse("  states Apache-2.0\n").unwrap();
        refused(parse("  states MIT\n"), "`MIT`");
        refused(parse("  states Apache-2.0 OR MIT\n"), "Apache-2.0 alone");
        refused(parse(""), "not understood");
        refused(parse("  states nothing\n"), "not understood");
        let build = format!("  states nothing\n  build-file 00 {TREE}frameworks/base/+/{REV}/A.bp");
        parse(&format!("{build} Apache-2.0\n")).unwrap();
        refused(parse(&format!("{build} BSD\n")), "`BSD`");
        refused(
            Declared::parse(&file.replace("frameworks/base", "libcore")),
            "General Public",
        );
        refused(Declared::parse(&file), "no licence is given");
    }

    /// Only the header Apache's licence gives, whole and alone, is one.
    #[test]
    fn a_header_says_apache_s_licence_and_no_more() {
        let of = |text: &str| header(&between(text, "/*", "*/"));
        let good = java("package a;");
        assert_eq!(of(&good), Ok(true));
        assert_eq!(of(&good.replace("(C) 2006", "(c) 2006, 2010,")), Ok(true));
        assert_eq!(of("package a;"), Ok(false));
        assert_eq!(of("/* What it is for. */ package a;"), Ok(false));
        refused(of(&good.replace(HOLDER, "Somebody Else")), "in question");
        refused(
            of(&good.replace(
                "the License.\n */",
                "the License.\n * Parts under the MIT licence.\n */",
            )),
            "in question",
        );
        refused(
            of("/* SPDX-License-Identifier: MIT */ package a;"),
            "in question",
        );
        let xml = "<?xml version=\"1.0\"?>\n<!--\n/* //device/apps/A.xml\n**\n** Copyright 2006, ";
        let xml = format!("{xml}{HOLDER}\n**\n** {HEADER}\n*/\n-->\n<manifest/>");
        assert_eq!(header(&between(&xml, "<!--", "-->")), Ok(true));
    }

    /// The class must be declared in the file and each member's name be in its code: not in a
    /// comment or a string.
    #[test]
    fn a_member_from_another_file_is_seen() {
        let m = model(
            "class a/b/C$D class 34\n  member go()V 34\n    modifiers public\n    returns V\n",
        );
        let class = &m.classes["a.b.C.D"];
        let look = |body: &str| look("a/b/C$D", class, &java(body));
        let good = "package a.b; class C { static class D extends E { public void go() {} } }";
        assert_eq!(look(good), Ok(true));
        refused(look(&good.replace("a.b;", "a.c;")), "does not declare it");
        refused(
            look(&good.replace("class D", "class F")),
            "does not declare it",
        );
        let elsewhere = "{ /* go */ char c = '\"'; String s = \"\\\"go\"; // go\n } }";
        let inherited = good.replace("{ public void go() {} } }", elsewhere);
        refused(look(&inherited), "does not name `go`");
    }

    #[test]
    fn a_build_file_gives_its_package_apache_s_licence_alone() {
        let text = |kinds: &str| {
            format!(
                "package {{\n    default_applicable_licenses: [\"x\"],\n}}\n\nlicense {{\n    \
                 name: \"y\",\n    license_kinds: [\"SPDX-license-identifier-MIT\"],\n}}\n\n\
                 license {{\n    name: \"x\",\n    license_kinds: [\n        {kinds}\n    ],\n}}\n"
            )
        };
        let apache = "\"SPDX-license-identifier-Apache-2.0\",";
        build_file(&text(apache)).unwrap();
        let two = format!("{apache} \"SPDX-license-identifier-BSD\",");
        refused(build_file(&text(&two)), "alone");
        refused(
            build_file(&text("\"SPDX-license-identifier-MIT\"")),
            "alone",
        );
        refused(build_file("license {\n}\n"), "alone");
    }

    /// From files laid out as the source tree's: found at the highest level's revision, by path.
    #[test]
    fn the_files_are_found_where_they_were_put() {
        let api = |name: &str| format!("api 37.2 a 00 {TREE}{name}/+/{REV}/api/current.txt\n");
        let licence = format!("licence n 00 {TREE}frameworks/base/+/{REV}/NOTICE\n");
        let old = api("frameworks/base")
            .replace("37.2", "36")
            .replace(REV, &"1".repeat(40));
        let inputs = format!(
            "{}{licence}{old}{}",
            api("frameworks/base"),
            licence.replace(REV, &"1".repeat(40))
        );
        let inputs = Inputs::parse(&inputs).unwrap();
        let dir = std::env::temp_dir().join(format!("oxidroid-declared-{}", std::process::id()));
        let put = |path: &str, text: &str| {
            let to = dir.join("platform/frameworks/base").join(REV).join(path);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, text).unwrap();
        };
        let m = model("class a/B class 34\nclass a/B$C class 34\n");
        refused(
            Declared::of(&m, &inputs, &dir),
            "a/B: the file that declares it is not there",
        );
        put(
            "x/java/a/B.java",
            &java("package a; interface B { class C {} }"),
        );
        let d = Declared::of(&m, &inputs, &dir).unwrap();
        assert_eq!(Declared::parse(&d.write()), Ok(d));
        put("x/java/a/B.java", "package a; interface B { class C {} }");
        refused(
            Declared::of(&m, &inputs, &dir),
            "no header that states a licence",
        );
        put(
            "y/java/a/B.java",
            &java("package a; interface B { class C {} }"),
        );
        refused(Declared::of(&m, &inputs, &dir), "more than one file");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
