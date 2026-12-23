//! An app's resources and the table that names them (`resources.arsc`).

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use roxmltree::Node;

use crate::bytes::{Bytes, chunk};
use crate::error::Error;
use crate::platform::{Holds, Platform};
use crate::pool::Pool;
use crate::value::{Names, Own, Value, unescaped};
use crate::xml;

/// The number of an app's own package: the first two digits of its resources' numbers.
const PACKAGE: u32 = 0x7f;

/// An app's resources, as its developer keeps them: files in directories named for what they are and for
/// which device, `drawable/icon.xml`, `values-night/colors.xml`, `mipmap-xxhdpi/icon.png`.
///
/// What is taken:
///
/// - In `values`: `color`, `string`, `bool`, `integer`, `dimen` and `style`.
/// - In `drawable`, `mipmap`, `color`, `xml` and `raw`: a file each. XML is turned into its binary form,
///   but in `raw`; other files stay as they are. A picture that stretches (`.9.png`) is refused.
/// - For which device: `night` and `notnight`, a density (`mdpi` to `xxxhdpi`, `anydpi`, `nodpi`), and an
///   API level (`v31`), in this order.
///
/// Anything else is refused in words, not left out.
#[derive(Clone, Debug, Default)]
pub struct Resources {
    /// By type, by name, by device.
    all: BTreeMap<String, BTreeMap<String, BTreeMap<Device, Item>>>,
}

/// Files by their names in the APK.
pub(crate) type Files = Vec<(String, Vec<u8>)>;

/// The devices something is for: all of them, or those that are so. (`ResTable_config`)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Device {
    level: u16,
    density: u16,
    night: Option<bool>,
}

#[derive(Clone, Debug)]
struct Item {
    file: String,
    line: u32,
    what: What,
}

#[derive(Clone, Debug)]
enum What {
    /// A file of the app, by its name in the APK, with its bytes.
    File(String, Vec<u8>),
    /// A value, and what may be there.
    Value(String, &'static str),
    /// A style: the one it goes on from, and its items with their lines.
    Style(Option<String>, Vec<(u32, String, String)>),
}

impl Own for Resources {
    fn id(&self, kind: &str, name: &str) -> Option<u32> {
        let at = |found: usize| u32::try_from(found).ok();
        let kind_at = at(self.all.keys().position(|k| k == kind)?)?;
        let names = self.all.get(kind)?;
        let name_at = at(names.keys().position(|n| n == name)?)?;
        Some(PACKAGE << 24 | (kind_at + 1) << 16 | name_at)
    }
}

impl Resources {
    /// None yet.
    pub fn new() -> Resources {
        Resources::default()
    }

    /// Adds a file, by its place below the app's directory of resources, with `/` between its parts.
    ///
    /// # Errors
    /// It is not where a resource can be, or not what can be there, or there already.
    pub fn add(&mut self, path: &str, bytes: Vec<u8>) -> Result<(), Error> {
        self.put(path, bytes).map_err(|e| e.within(path))
    }

    fn put(&mut self, path: &str, bytes: Vec<u8>) -> Result<(), Error> {
        let (dir, file) = match path.split_once('/') {
            Some((dir, file)) if !file.contains('/') => (dir, file),
            _ => return Err(Error::new("not a file in a directory of its type")),
        };
        let (kind, device) = dir.split_once('-').unwrap_or((dir, ""));
        let device = Device::named(device)?;
        match kind {
            "values" => {
                let text = str_of(&bytes)?;
                let document = xml::parse(text)?;
                self.values(document.root_element(), path, device)
            }
            "drawable" | "mipmap" | "color" | "xml" | "raw" => {
                let (name, ending) = file.split_once('.').unwrap_or((file, ""));
                if ending == "9.png" {
                    return Err(Error::new("a picture that stretches is not taken"));
                }
                let bytes = if ending == "xml" && kind != "raw" {
                    str_of(&bytes)?.into()
                } else {
                    bytes
                };
                let item = Item {
                    file: path.to_owned(),
                    line: 0,
                    what: What::File(format!("res/{path}"), bytes),
                };
                self.name(kind, name, device, item)
            }
            _ => Err(Error::new(format!("`{kind}` is no type taken here"))),
        }
    }

    fn values(&mut self, root: Node, path: &str, device: Device) -> Result<(), Error> {
        for node in root.children().filter(Node::is_element) {
            let line = xml::line(node);
            let kind = node.tag_name().name();
            let name = node.attribute("name");
            let name = name.ok_or_else(|| Error::at(line, format!("a {kind} without a name")))?;
            let value = |holds| -> Result<What, Error> {
                if let Some(child) = node.children().find(Node::is_element) {
                    let child = child.tag_name().name();
                    return Err(Error::at(line, format!("{name}: `{child}` within a value")));
                }
                Ok(What::Value(xml::text(node), holds))
            };
            let what = match kind {
                "color" => value("color")?,
                "string" => value("string")?,
                "bool" => value("boolean")?,
                "integer" => value("integer")?,
                "dimen" => value("dimension|fraction|float")?,
                "style" => style(node, name)?,
                _ => return Err(Error::at(line, format!("`{kind}` is no value taken here"))),
            };
            let item = Item {
                file: path.to_owned(),
                line,
                what,
            };
            self.name(kind, name, device, item)
                .map_err(|e| Error::at(line, e.why))?;
        }
        Ok(())
    }

    fn name(&mut self, kind: &str, name: &str, device: Device, item: Item) -> Result<(), Error> {
        let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.');
        if name.is_empty() || !name.chars().all(allowed) {
            return Err(Error::new(format!("`{name}` is no name of a resource")));
        }
        let names = self.all.entry(kind.to_owned()).or_default();
        let devices = names.entry(name.to_owned()).or_default();
        if let Some(before) = devices.insert(device, item) {
            let why = format!("{kind}/{name} is in {} already", before.file);
            return Err(Error::new(why));
        }
        Ok(())
    }

    /// The table of them, for an app of the name `package`; and the files it names, in the form they have in
    /// the APK.
    pub(crate) fn table(
        &self,
        package: &str,
        platform: &Platform,
    ) -> Result<(Vec<u8>, Files), Error> {
        let names = Names {
            own: self,
            platform,
        };
        let mut values = Pool::default();
        let mut kinds = Pool::default();
        let mut keys = Pool::default();
        let mut files = Vec::new();
        let mut types = Vec::new();
        for (at, (kind, entries)) in (1u8..=u8::MAX).zip(&self.all) {
            kinds.push(kind);
            let mut devices: Vec<Device> =
                entries.values().flat_map(|e| e.keys().copied()).collect();
            devices.sort_unstable();
            devices.dedup();

            // What in a device each of them differs by (`ResTable_typeSpec`).
            let mut said = vec![at, 0];
            said.u16(devices.len());
            said.u32(entries.len());
            let mut differ = Vec::new();
            for of in entries.values() {
                differ.u32(match of.len() {
                    1 if of.contains_key(&Device::default()) => 0,
                    _ => of.keys().fold(0, |all, device| all | device.says()),
                });
            }
            types.extend(chunk(0x0202, &said, &[&differ]));

            for device in devices {
                let mut places = Vec::new();
                let mut data = Vec::new();
                for (name, of) in entries {
                    let Some(item) = of.get(&device) else {
                        places.u32(u32::MAX);
                        continue;
                    };
                    places.u32(data.len());
                    let key = keys.place(name);
                    entry(item, key, &names, &mut values, &mut files, &mut data).map_err(|e| {
                        let line = if e.line == 0 { item.line } else { e.line };
                        Error { line, ..e }.within(&item.file)
                    })?;
                }
                let device = device.bytes();
                const HEADER: usize = 8 + 12;
                let mut said = vec![at, 0, 0, 0];
                said.u32(entries.len());
                said.u32(HEADER + device.len() + places.len());
                said.extend(device);
                types.extend(chunk(0x0201, &said, &[&places, &data]));
            }
        }

        let (kinds, keys) = (kinds.chunk(false)?, keys.chunk(false)?);
        const HEADER: usize = 8 + 4 + 256 + 20;
        let mut said = Vec::new();
        said.u32(PACKAGE);
        // Its name, in room for 128 of them, the last a zero.
        let mut name: Vec<u16> = package.encode_utf16().collect();
        if name.len() > 127 {
            return Err(Error::new(format!("`{package}` is too long a name")));
        }
        name.resize(128, 0);
        name.into_iter().for_each(|unit| said.u16(unit));
        said.u32(HEADER);
        said.u32(0u32);
        said.u32(HEADER + kinds.len());
        said.u32(0u32);
        said.u32(0u32);
        let package = chunk(0x0200, &said, &[&kinds, &keys, &types]);
        let values = values.chunk(false)?;
        // An app without resources has a table all the same, with no package in it.
        let mut count = Vec::new();
        count.u32(u32::from(!self.all.is_empty()));
        let package = if self.all.is_empty() {
            &[]
        } else {
            package.as_slice()
        };
        Ok((chunk(2, &count, &[&values, package]), files))
    }
}

fn str_of(bytes: &[u8]) -> Result<&str, Error> {
    core::str::from_utf8(bytes).map_err(|_| Error::new("not text in UTF-8"))
}

fn style(node: Node, name: &str) -> Result<What, Error> {
    let parent = match node.attribute("parent") {
        Some("") => None,
        Some(parent) if parent.contains('/') => Some(parent.to_owned()),
        Some(parent) => Some(format!("@style/{parent}")),
        // `Look.Dark` goes on from `Look`.
        None => name.rsplit_once('.').map(|(up, _)| format!("@style/{up}")),
    };
    let items = node.children().filter(Node::is_element).map(|item| {
        let line = xml::line(item);
        if !item.has_tag_name("item") {
            let what = item.tag_name().name();
            return Err(Error::at(line, format!("`{what}` within a style")));
        }
        let of = item.attribute("name");
        let of = of.ok_or_else(|| Error::at(line, "an item without a name"))?;
        Ok((line, of.to_owned(), xml::text(item)))
    });
    Ok(What::Style(parent, items.collect::<Result<_, _>>()?))
}

/// An entry of the table (`ResTable_entry`): its name, and its value or values.
fn entry(
    item: &Item,
    key: u32,
    names: &Names,
    values: &mut Pool,
    files: &mut Files,
    data: &mut Vec<u8>,
) -> Result<(), Error> {
    let mut simple = |value: &Value, values: &mut Pool| {
        data.u16(8u16);
        data.u16(0u16);
        data.u32(key);
        data.extend(xml::placed(value, values).1);
    };
    match &item.what {
        What::File(name, bytes) => {
            let bytes = if name.ends_with(".xml") && !name.starts_with("res/raw") {
                let document = xml::parse(str_of(bytes)?)?;
                xml::compile(&document, names, false)?
            } else {
                bytes.clone()
            };
            simple(&Value::Text(name.clone()), values);
            files.push((name.clone(), bytes));
        }
        What::Value(text, "string") if !text.starts_with('@') => {
            // In quotes it is taken as it stands.
            let whole = text.strip_prefix('"').and_then(|t| t.strip_suffix('"'));
            let text = unescaped(whole.unwrap_or(text)).map_err(Error::new)?;
            simple(&Value::Text(text.into_owned()), values);
        }
        What::Value(text, kinds) => {
            let value = names.value(text, Holds::of(kinds)).map_err(Error::new)?;
            simple(&value, values);
        }
        What::Style(parent, items) => {
            let parent = match parent.as_deref().map(|p| names.reference(p)) {
                None => 0,
                Some(Ok(Value::Number(_, id))) => id,
                Some(Ok(Value::Text(_))) => return Err(Error::new("a style from no style")),
                Some(Err(why)) => return Err(Error::new(why)),
            };
            let mut all = BTreeMap::new();
            for (line, name, text) in items {
                let bad = |why| Error::at(*line, format!("{name}: {why}"));
                let known = name.strip_prefix("android:");
                let known = known.and_then(|n| names.platform.find("attr", n));
                let known = known.ok_or_else(|| {
                    bad(
                        "no attribute that Android 17 has for apps: look for a slip of the pen"
                            .into(),
                    )
                })?;
                let value = names.value(text, known.holds).map_err(bad)?;
                if all.insert(known.id, value).is_some() {
                    return Err(bad("there twice".into()));
                }
            }
            // A map entry (`ResTable_map_entry`): 16 bytes, "holds several" among its flags.
            data.u16(16u16);
            data.u16(1u16);
            data.u32(key);
            data.u32(parent);
            data.u32(all.len());
            for (id, value) in &all {
                data.u32(*id);
                data.extend(xml::placed(value, values).1);
            }
        }
    }
    Ok(())
}

/// The densities by their names, in dots to the inch.
const DENSITIES: [(&str, u16); 9] = [
    ("ldpi", 120),
    ("mdpi", 160),
    ("tvdpi", 213),
    ("hdpi", 240),
    ("xhdpi", 320),
    ("xxhdpi", 480),
    ("xxxhdpi", 640),
    ("anydpi", 0xfffe),
    ("nodpi", 0xffff),
];

impl Device {
    /// By the words after a directory's type.
    fn named(words: &str) -> Result<Device, Error> {
        let mut device = Device::default();
        // Each kind of word once, in the order the documentation gives them.
        let mut last = 0;
        for word in words.split('-').filter(|w| !w.is_empty()) {
            let density = DENSITIES.iter().find(|d| d.0 == word);
            let level = word.strip_prefix('v').and_then(|v| v.parse().ok());
            let at = match (word, density, level) {
                ("night" | "notnight", ..) => {
                    device.night = Some(word == "night");
                    1
                }
                (_, Some(density), _) => {
                    device.density = density.1;
                    2
                }
                (_, _, Some(level)) => {
                    device.level = level;
                    3
                }
                _ => return Err(Error::new(format!("`{word}` says no device taken here"))),
            };
            if at <= last {
                return Err(Error::new(format!("`{word}` is out of its place")));
            }
            last = at;
        }
        Ok(device)
    }

    /// What of a device it speaks of, as the bits of what may change in one.
    fn says(self) -> u32 {
        let mut all = 0;
        if self.night.is_some() {
            all |= 0x0200;
        }
        if self.density != 0 {
            all |= 0x1000;
        }
        if self.level != 0 {
            all |= 0x0400;
        }
        all
    }

    fn bytes(self) -> Vec<u8> {
        const LONG: usize = 64;
        let mut out = Vec::with_capacity(LONG);
        out.u32(LONG);
        // The networks, the language, how it is held and touched: any.
        out.pad(14);
        out.u16(self.density);
        // The keys, the screen's size: any.
        out.resize(24, 0);
        out.u16(self.level);
        out.u16(0u16);
        out.push(0);
        out.push(match self.night {
            None => 0,
            Some(false) => 0x10,
            Some(true) => 0x20,
        });
        out.resize(LONG, 0);
        out
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::{Device, Resources};
    use crate::platform::Platform;
    use crate::value::Own;

    fn with(files: &[(&str, &str)]) -> Result<Resources, crate::Error> {
        let mut all = Resources::new();
        for (path, text) in files {
            all.add(path, text.as_bytes().to_vec())?;
        }
        all.table("a.b", &Platform::new()).map(|_| all)
    }

    #[test]
    fn a_device_is_said_by_a_directorys_name() {
        let night = Device::named("night-xxhdpi-v31").unwrap();
        assert_eq!(
            (night.night, night.density, night.level),
            (Some(true), 480, 31)
        );
        assert_eq!(night.says(), 0x1600);
        let bytes = night.bytes();
        assert_eq!(bytes.len(), 64);
        assert_eq!(
            (bytes[0], bytes[14], bytes[15], bytes[24], bytes[29]),
            (64, 224, 1, 31, 0x20)
        );
        for wrong in ["v31-night", "night-notnight", "nl", "land"] {
            assert!(Device::named(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_resources_number_is_its_types_and_its_own() {
        let all = with(&[
            ("values/a.xml", "<resources><color name='b'>#fff</color><color name='a'>@color/b</color></resources>"),
            ("drawable/x.png", ""),
            ("values-night/a.xml", "<resources><color name='b'>#000</color></resources>"),
        ])
        .unwrap();
        assert_eq!(all.id("color", "a"), Some(0x7f01_0000));
        assert_eq!(all.id("color", "b"), Some(0x7f01_0001));
        assert_eq!(all.id("drawable", "x"), Some(0x7f02_0000));
        assert_eq!(all.id("drawable", "a"), None);
    }

    #[test]
    fn what_is_wrong_is_said_with_its_place() {
        for (path, text, why) in [
            ("a.xml", "", "a.xml: not a file in a directory of its type"),
            (
                "layout/a.xml",
                "<a/>",
                "layout/a.xml: `layout` is no type taken here",
            ),
            (
                "drawable/a.9.png",
                "",
                "drawable/a.9.png: a picture that stretches is not taken",
            ),
            (
                "drawable/a-b.png",
                "",
                "drawable/a-b.png: `a-b` is no name of a resource",
            ),
            (
                "values/a.xml",
                "<resources>\n<array name='a'/></resources>",
                "values/a.xml:2: `array` is no value taken here",
            ),
            (
                "values/a.xml",
                "<resources>\n<color name='a'>red</color></resources>",
                "values/a.xml:2: `red` is no color",
            ),
            (
                "values/a.xml",
                "<resources>\n<color name='a'>#fff</color>\n<color name='a'>#fff</color></resources>",
                "values/a.xml:3: color/a is in values/a.xml already",
            ),
            (
                "values/a.xml",
                "<resources><style name='a'>\n<item name='android:nothing'>1</item></style></resources>",
                "values/a.xml:2: android:nothing: no attribute that Android 17 has for apps: look for a slip of the pen",
            ),
            (
                "values/a.xml",
                "<resources><style name='a.b'/></resources>",
                "values/a.xml:1: `@style/a` is not among the app's resources",
            ),
            (
                "drawable/a.xml",
                "<vector xmlns:android='http://schemas.android.com/apk/res/android'\n android:width='wide'/>",
                "drawable/a.xml:2: width: `wide` is no dimension",
            ),
        ] {
            assert_eq!(with(&[(path, text)]).unwrap_err().to_string(), why);
        }
    }
}
