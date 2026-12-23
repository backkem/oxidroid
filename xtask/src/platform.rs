//! What an app's manifest and resources may name of Android itself, with the number each name stands
//! for: cut from three files of the framework's resources, `public-final.xml` (names and numbers),
//! `attrs.xml` and `attrs_manifest.xml` (what an attribute holds).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use roxmltree::{Document, Node};

use crate::{put, read, root};

pub fn run(dir: &Path, check: bool) -> Result<String, String> {
    let mut formats = BTreeMap::new();
    for file in ["attrs.xml", "attrs_manifest.xml"] {
        let text = read(&dir.join(file))?;
        let all = Document::parse(&text).map_err(|e| format!("{file}: {e}"))?;
        for attr in all.descendants().filter(|n| n.has_tag_name("attr")) {
            attribute(attr, &mut formats).map_err(|e| format!("{file}: {e}"))?;
        }
    }
    let file = "public-final.xml";
    let text = read(&dir.join(file))?;
    let all = Document::parse(&text).map_err(|e| format!("{file}: {e}"))?;
    let mut names = BTreeMap::new();
    for public in all.descendants().filter(|n| n.has_tag_name("public")) {
        // One in a group without a number is not for an app: it has one of its own further on.
        let (Some(kind), Some(name), Some(id)) = (
            public.attribute("type"),
            public.attribute("name"),
            public.attribute("id"),
        ) else {
            continue;
        };
        let id = id.strip_prefix("0x").unwrap_or(id).to_owned();
        if let Some(other) = names.insert((kind.to_owned(), name.to_owned()), id) {
            return Err(format!("{file}: {kind}/{name} is {other} and another"));
        }
    }
    let mut text = String::from(
        "# Android's public resources: TYPE NAME ID, and for an attribute what it holds. Cut from the framework's\n\
         # public-final.xml, attrs.xml and attrs_manifest.xml by `cargo xtask platform`.\n",
    );
    let mut attributes = 0;
    for ((kind, name), id) in &names {
        let _ = write!(text, "{kind} {name} {id}");
        if kind == "attr" {
            attributes += 1;
            if let Some(format) = formats.get(name) {
                text.push_str(format);
            }
        }
        text.push('\n');
    }
    put(
        &root().join("crates/oxidroid-apk/data/platform.txt"),
        &text,
        check,
    )?;
    Ok(format!(
        "{} names, {attributes} of them attributes",
        names.len()
    ))
}

/// What an attribute holds, as words after its number: `reference|string`, then its named values. It is
/// said where the attribute is first described; elsewhere it is only named.
fn attribute(attr: Node, formats: &mut BTreeMap<String, String>) -> Result<(), String> {
    let name = attr
        .attribute("name")
        .ok_or("an attribute without a name")?;
    let mut kinds: Vec<&str> = Vec::new();
    if let Some(format) = attr.attribute("format") {
        kinds.extend(format.split('|').map(str::trim));
    }
    let mut values = String::new();
    for value in attr.children().filter(Node::is_element) {
        let kind = value.tag_name().name();
        if !matches!(kind, "enum" | "flag") {
            continue;
        }
        let kind = if kind == "enum" { "enum" } else { "flags" };
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
        let (Some(n), Some(v)) = (value.attribute("name"), value.attribute("value")) else {
            return Err(format!("{name}: a value without its name or number"));
        };
        let _ = write!(
            values,
            " {n}={:x}",
            number(v).ok_or(format!("{name}: {v}"))?
        );
    }
    if kinds.is_empty() {
        return Ok(());
    }
    let said = format!(" {}{values}", kinds.join("|"));
    // Described again within one element, for that alone (`label` of an attribution): what holds for all is
    // said first.
    formats.entry(name.to_owned()).or_insert(said);
    Ok(())
}

/// A 32-bit number, with a sign or in hexadecimal.
fn number(text: &str) -> Option<u32> {
    match text.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => text.parse::<i64>().ok().and_then(|n| {
            i32::try_from(n)
                .map(i32::cast_unsigned)
                .or(u32::try_from(n))
                .ok()
        }),
    }
}
