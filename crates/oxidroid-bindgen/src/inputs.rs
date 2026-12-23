//! What a model is cut from: `data/inputs.txt`, one input a line, each a file of Android's source
//! tree by its URL and SHA-256, with the file of its own project that states its licence. A build
//! result, a file of another place and a project whose licence is not Apache's are refused here,
//! in words. That a licence file names Apache's licence does not show that it is the only one: the
//! files that declare the classes do ([`crate::declared`]).

use std::collections::BTreeSet;

use crate::model::Level;

/// The one place the signature text comes from.
pub const TREE: &str = "https://android.googlesource.com/platform/";

/// A signature file: the level its release tag is of, its name, SHA-256 and URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Api {
    /// The level (`36.1`).
    pub level: Level,
    /// The file.
    pub file: File,
}

/// A file of the source tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// Its name where it was put.
    pub name: String,
    /// Its SHA-256, in lower case hex.
    pub sha256: String,
    /// Its URL, revision and path in it.
    pub url: String,
}

/// The inputs, in the file's order.
#[derive(Debug, Default)]
pub struct Inputs {
    /// The signature files.
    pub api: Vec<Api>,
    /// The files that state their licences.
    pub licences: Vec<File>,
    /// The files written by hand, beside the inputs file.
    pub by_hand: Vec<String>,
}

impl Inputs {
    /// Reads and checks the list: every URL in the source tree, every project's licence stated by a
    /// file of the same revision.
    pub fn parse(text: &str) -> Result<Inputs, String> {
        let mut i = Inputs::default();
        for (n, line) in text.lines().enumerate() {
            let at = |e: String| format!("inputs, line {}: {e}", n + 1);
            let w: Vec<&str> = line.split_whitespace().collect();
            let file = |name: &str, sha256: &str, url: &str| File {
                name: name.into(),
                sha256: sha256.into(),
                url: url.into(),
            };
            match w.as_slice() {
                [] => {}
                [first, ..] if first.starts_with('#') => {}
                ["api", level, name, sha256, url] => {
                    source_tree(url).map_err(at)?;
                    i.api.push(Api {
                        level: Level::parse(level).map_err(at)?,
                        file: file(name, sha256, url),
                    });
                }
                ["licence", name, sha256, url] => {
                    source_tree(url).map_err(at)?;
                    i.licences.push(file(name, sha256, url));
                }
                ["by-hand", name] => i.by_hand.push(name.to_string()),
                _ => return Err(at(format!("`{line}` is no input"))),
            }
        }
        let stated: BTreeSet<(&str, &str)> = i
            .licences
            .iter()
            .filter_map(|l| source_tree(&l.url).ok())
            .collect();
        for a in &i.api {
            if !stated.contains(&source_tree(&a.file.url)?) {
                return Err(format!(
                    "{}: no `licence` line gives a file of its project and revision",
                    a.file.name
                ));
            }
        }
        Ok(i)
    }
}

/// The project and revision of a URL in Android's source tree; anything else refused in words.
pub fn source_tree(url: &str) -> Result<(&str, &str), String> {
    let refused = |why: &str| Err(format!("`{url}` is refused: {why}"));
    let Some((project, rest)) = url.strip_prefix(TREE).and_then(|r| r.split_once("/+/")) else {
        return refused("not a file of Android's source tree, `https://android.googlesource.com`");
    };
    let Some((revision, path)) = rest.split_once('/').filter(|(_, p)| !p.is_empty()) else {
        return refused("no revision and path");
    };
    if project
        .split('/')
        .chain(path.split('/'))
        .any(|d| d == "prebuilts")
    {
        return refused(
            "prebuilts/ holds build results, not source: take the signature file of the project \
             that declares the class (`api/current.txt`)",
        );
    }
    if project == "libcore" {
        return refused(
            "libcore's LICENSE is the GNU General Public License, version 2, with the Classpath \
             exception: an item of java.* is written by hand in data/java.txt",
        );
    }
    if revision.len() != 40 || !revision.bytes().all(|b| b.is_ascii_hexdigit()) {
        return refused("a revision is a commit's 40 digits: a tag or a branch can move");
    }
    Ok((project, revision))
}

/// What a licence file says, in words, if it says Apache's licence and nothing of the GPL's.
pub fn licence(text: &str) -> Result<&'static str, String> {
    const APACHE: &str = "Apache License, Version 2.0";
    if text.to_ascii_uppercase().contains("GENERAL PUBLIC LICENSE") {
        return Err("it names the GNU General Public License".into());
    }
    if !text.contains(APACHE) {
        return Err(format!("it does not say `{APACHE}`"));
    }
    Ok(APACHE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REV: &str = "008444ab4b0b846a884dcbe6de97d8d5cd4e7451";

    fn line(project: &str, path: &str) -> String {
        format!("api 37.2 a.txt 00 {TREE}{project}/+/{REV}/{path}\n")
    }

    fn refused(text: &str, words: &str) {
        let e = Inputs::parse(text).map(|_| ()).unwrap_err();
        assert!(e.contains(words), "`{e}` lacks `{words}`");
    }

    /// The rule this module holds: source, never a build result; and the project's own licence.
    #[test]
    fn only_the_source_tree_goes_into_a_model() {
        let ok = line("frameworks/base", "core/api/current.txt");
        let notice = ok
            .replace("api 37.2", "licence")
            .replace("core/api/current.txt", "NOTICE");
        assert!(Inputs::parse(&format!("{ok}{notice}")).is_ok());
        refused(&ok, "no `licence` line");
        refused(
            &format!("{ok}{}", notice.replace(REV, &REV.replace('0', "1"))),
            "no `licence` line",
        );
        refused(
            &line("prebuilts/sdk", "37.2/public/api/android.txt"),
            "build results, not source",
        );
        refused(
            &line("prebuilts/sdk", "37.2/public/data/api-versions.xml"),
            "build results, not source",
        );
        refused(
            &line("packages/modules/X", "prebuilts/api/current.txt"),
            "build results, not source",
        );
        refused(&line("libcore", "api/current.txt"), "General Public");
        refused(&ok.replace(REV, "refs"), "a tag or a branch can move");
        refused(
            &ok.replace("android.googlesource.com", "dl.google.com"),
            "not a file of Android's source tree",
        );
    }

    #[test]
    fn a_licence_file_must_say_apache_s() {
        assert!(licence("in the terms of the Apache License, Version 2.0, ...").is_ok());
        assert!(licence("all rights reserved").is_err());
        assert!(
            licence("The GNU General Public License (GPL)\nApache License, Version 2.0").is_err()
        );
    }

    /// The inputs checked in are what the model checked in says it was cut from.
    #[test]
    fn the_model_checked_in_is_of_these_inputs() {
        let i = Inputs::parse(&std::fs::read_to_string(crate::INPUTS).unwrap()).unwrap();
        let m = crate::form::read(&std::fs::read_to_string(crate::MODEL).unwrap()).unwrap();
        let of_tree: Vec<(&str, &str)> = m
            .sources
            .iter()
            .filter(|s| s.level.is_some())
            .map(|s| (s.sha256.as_str(), s.url.as_str()))
            .collect();
        let listed: Vec<(&str, &str)> = i
            .api
            .iter()
            .map(|a| (a.file.sha256.as_str(), a.file.url.as_str()))
            .collect();
        assert_eq!(of_tree, listed);
        // What is written by hand is here, and the model is of its text as it is now.
        for name in &i.by_hand {
            let text = std::fs::read(std::path::Path::new(crate::INPUTS).with_file_name(name));
            let sha256 = crate::sha256::hex(&text.unwrap());
            assert!(
                m.sources
                    .iter()
                    .any(|s| s.name == *name && s.sha256 == sha256),
                "{name} changed since the cut: cut the model again"
            );
        }
        assert_eq!(m.sources.len(), i.api.len() + i.by_hand.len());
        assert_eq!(m.licences.len(), i.licences.len() + i.by_hand.len());
    }

    /// What goes along with the framework crate where it is published: `frameworks/base`'s NOTICE as
    /// the newest input's tree has it, the Apache license's text, and a page that names every file
    /// the crate is generated from. A package holds all of them (nothing is left out of it).
    #[test]
    fn the_notices_go_with_the_framework_crate() {
        let read = |name: &str| {
            let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../oxidroid-framework/");
            std::fs::read_to_string(format!("{at}{name}")).expect(name)
        };
        let i = Inputs::parse(&std::fs::read_to_string(crate::INPUTS).unwrap()).unwrap();
        let notice = read("NOTICE");
        let theirs = i.licences.iter().rfind(|f| f.url.ends_with("/NOTICE"));
        assert_eq!(
            crate::sha256::hex(notice.as_bytes()),
            theirs.unwrap().sha256
        );
        // The text is the one that NOTICE holds, but for its spaces.
        let words = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
        let license = words(&read("LICENSE-APACHE"));
        assert!(license.starts_with("Apache License Version 2.0, January 2004"));
        assert!(license.contains("END OF TERMS AND CONDITIONS"));
        assert!(words(&notice).contains(&license));
        let page = read("README.md");
        assert!(
            page.contains("**Generated from files of the Android Open Source Project, changed**")
        );
        for a in &i.api {
            let path = a
                .file
                .url
                .trim_start_matches("https://android.googlesource.com/");
            let row = format!("| {} | `{path}` |", a.level.number());
            assert!(page.contains(&row), "README.md lacks {row}");
        }
        let manifest = read("Cargo.toml");
        for word in ["include", "exclude"] {
            assert!(!manifest.contains(word), "`{word}` may leave a notice out");
        }
    }
}
