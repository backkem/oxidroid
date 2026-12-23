//! XML in the binary form Android reads: the manifest, an icon.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use roxmltree::{Document, Node};

use crate::bytes::{Bytes, chunk};
use crate::error::Error;
use crate::platform::Holds;
use crate::pool::Pool;
use crate::value::{Names, Value};

/// The namespace of Android's own attributes.
pub(crate) const ANDROID: &str = "http://schemas.android.com/apk/res/android";
/// "None", where a string's place is wanted.
const NONE: u32 = u32::MAX;

struct Attribute<'a> {
    /// The number of its name, if it is Android's.
    id: Option<u32>,
    name: &'a str,
    value: Value,
}

struct Element<'a> {
    name: &'a str,
    /// Where it begins and ends in what was written.
    lines: (u32, u32),
    attributes: Vec<Attribute<'a>>,
    children: Vec<Element<'a>>,
}

/// `text` read as XML.
pub(crate) fn parse(text: &str) -> Result<Document<'_>, Error> {
    Document::parse(text).map_err(|e| Error::at(e.pos().row, format!("{e}")))
}

/// The line `node` begins on.
pub(crate) fn line(node: Node) -> u32 {
    node.document().text_pos_at(node.range().start).row
}

/// The binary form of a document. `wide`: its strings in UTF-16, as a manifest's always were.
pub(crate) fn compile(document: &Document, names: &Names, wide: bool) -> Result<Vec<u8>, Error> {
    let root = document.root_element();
    let element = element(root, names)?;

    // The names that have numbers are first in the pool, by their numbers: the map beside it says them.
    let mut known: Vec<(u32, &str)> = Vec::new();
    numbered(&element, &mut known);
    known.sort_unstable();
    known.dedup();
    let mut pool = Pool::default();
    let mut map = Vec::new();
    for (id, name) in known {
        map.u32(id);
        pool.push(name);
    }

    let prefix = root.lookup_prefix(ANDROID).map(|p| (p, line(root)));
    let mut body = Vec::new();
    let space = |pool: &mut Pool, body: &mut Vec<u8>, kind| {
        if let Some((prefix, line)) = prefix {
            let mut which = Vec::new();
            which.u32(pool.place(prefix));
            which.u32(pool.place(ANDROID));
            body.extend(node(kind, line, &which));
        }
    };
    space(&mut pool, &mut body, 0x0100);
    write(&element, &mut pool, &mut body);
    space(&mut pool, &mut body, 0x0101);

    let strings = pool.chunk(wide)?;
    Ok(chunk(
        3,
        &[],
        &[&strings, &chunk(0x0180, &[], &[&map]), &body],
    ))
}

fn element<'a>(node: Node<'a, '_>, names: &Names) -> Result<Element<'a>, Error> {
    let begins = line(node);
    let mut attributes = Vec::new();
    for attribute in node.attributes() {
        let (name, text) = (attribute.name(), attribute.value());
        let bad = |why| {
            let end = node.document().text_pos_at(attribute.range().start).row;
            Error::at(end, format!("{name}: {why}"))
        };
        let (id, holds) = match attribute.namespace() {
            Some(ANDROID) => {
                let known = names.platform.find("attr", name);
                let known = known.ok_or_else(|| {
                    bad(
                        "no attribute that Android 17 has for apps: look for a slip of the pen"
                            .into(),
                    )
                })?;
                (Some(known.id), known.holds)
            }
            // One of XML's own, or a tool's, that says nothing to Android.
            Some(_) => continue,
            None => (None, Holds::of("string")),
        };
        let value = names.value(text, holds).map_err(bad)?;
        attributes.push(Attribute { id, name, value });
    }
    // Android looks for an attribute by its number, from the least on; those without one are last.
    attributes.sort_by_key(|a| (a.id.is_none(), a.id));
    if let Some(text) = node
        .children()
        .find(|c| c.is_text() && !c.text().unwrap_or_default().trim().is_empty())
    {
        let name = node.tag_name().name();
        return Err(Error::at(
            line(text),
            format!("text within `{name}`, which holds none"),
        ));
    }
    let children = node.children().filter(Node::is_element);
    Ok(Element {
        name: node.tag_name().name(),
        lines: (begins, node.document().text_pos_at(node.range().end).row),
        attributes,
        children: children
            .map(|c| element(c, names))
            .collect::<Result<_, _>>()?,
    })
}

fn numbered<'a>(element: &Element<'a>, all: &mut Vec<(u32, &'a str)>) {
    let ours = element.attributes.iter();
    all.extend(ours.filter_map(|a| Some((a.id?, a.name))));
    for child in &element.children {
        numbered(child, all);
    }
}

/// A node (`ResXMLTree_node`): its line, no comment, and what is said of it.
fn node(kind: u16, line: u32, said: &[u8]) -> Vec<u8> {
    let mut header = Vec::new();
    header.u32(line);
    header.u32(NONE);
    chunk(kind, &header, &[said])
}

fn write(element: &Element, pool: &mut Pool, body: &mut Vec<u8>) {
    let mut said = Vec::new();
    said.u32(NONE);
    said.u32(pool.place(element.name));
    // Where the attributes begin, counted from here; how long each is; how many; and the places of three with
    // a meaning in a screen's layout, of which there are none here.
    said.u16(20u16);
    said.u16(20u16);
    said.u16(element.attributes.len());
    for _ in 0..3 {
        said.u16(0u16);
    }
    for attribute in &element.attributes {
        said.u32(match attribute.id {
            Some(_) => pool.place(ANDROID),
            None => NONE,
        });
        said.u32(pool.place(attribute.name));
        let (raw, value) = placed(&attribute.value, pool);
        said.u32(raw);
        said.extend(value);
    }
    body.extend(node(0x0102, element.lines.0, &said));
    for child in &element.children {
        write(child, pool, body);
    }
    let mut end = Vec::new();
    end.u32(NONE);
    end.u32(pool.place(element.name));
    body.extend(node(0x0103, element.lines.1, &end));
}

/// A value in its eight bytes (`Res_value`), text by its place in `pool`; and that place, or none.
pub(crate) fn placed(value: &Value, pool: &mut Pool) -> (u32, Vec<u8>) {
    let (raw, kind, n) = match value {
        Value::Text(text) => {
            let at = pool.place(text);
            (at, 3, at)
        }
        Value::Number(kind, n) => (NONE, *kind, *n),
    };
    let mut out = Vec::new();
    out.u16(8u16);
    out.extend([0, kind]);
    out.u32(n);
    (raw, out)
}

/// The text within an element, its spaces drawn together as XML's reader leaves them to us: a run of them is
/// one, and none at its ends.
pub(crate) fn text(node: Node) -> String {
    let mut out = String::new();
    for word in node.text().unwrap_or_default().split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}
