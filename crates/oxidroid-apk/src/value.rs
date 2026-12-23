//! A value as it is written in XML, and as the number of a kind that Android reads.

use alloc::borrow::Cow;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::platform::{Holds, Platform};

/// A value and its kind, by the kind's number in the format (`Res_value`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    /// Text, kept in the string pool of what holds the value.
    Text(String),
    /// Of the kind `0`, this number.
    Number(u8, u32),
}

const NULL: u8 = 0x00;
const REFERENCE: u8 = 0x01;
const ATTRIBUTE: u8 = 0x02;
const FLOAT: u8 = 0x04;
const DIMENSION: u8 = 0x05;
const FRACTION: u8 = 0x06;
const DECIMAL: u8 = 0x10;
const HEXADECIMAL: u8 = 0x11;
const BOOLEAN: u8 = 0x12;

/// The app's own resources, by type and name.
pub(crate) trait Own {
    fn id(&self, kind: &str, name: &str) -> Option<u32>;
}

/// Names that lead to a number: the app's own and Android's.
pub(crate) struct Names<'a> {
    pub(crate) own: &'a dyn Own,
    pub(crate) platform: &'a Platform,
}

impl Names<'_> {
    /// `@type/name`, `@android:type/name`, `?attr/name`, `?android:attr/name` and `?android:name`.
    pub(crate) fn reference(&self, text: &str) -> Result<Value, String> {
        if let "@null" = text {
            return Ok(Value::Number(REFERENCE, 0));
        }
        if let "@empty" = text {
            return Ok(Value::Number(NULL, 1));
        }
        let (what, rest) = match text.strip_prefix('?') {
            Some(rest) => (ATTRIBUTE, rest),
            None => (REFERENCE, text.strip_prefix('@').unwrap_or(text)),
        };
        let (package, rest) = rest.split_once(':').unwrap_or(("", rest));
        let (kind, name) = match rest.split_once('/') {
            Some(both) => both,
            None if what == ATTRIBUTE => ("attr", rest),
            None => return Err(format!("`{text}` names no type: `@type/name`")),
        };
        let id = match package {
            "" => self.own.id(kind, name),
            "android" => self.platform.find(kind, name).map(|n| n.id),
            _ => return Err(format!("`{text}` is of a package that is not here")),
        };
        match id {
            Some(id) => Ok(Value::Number(what, id)),
            None if package.is_empty() => Err(format!("`{text}` is not among the app's resources")),
            None => Err(format!("Android has no public `{text}`")),
        }
    }

    /// What `text` says to something that holds `holds`. The kinds are tried in this order: a reference, a
    /// named value, a colour, a boolean, an integer, a measure, a number, and text, if it may be text.
    pub(crate) fn value(&self, text: &str, holds: Holds) -> Result<Value, String> {
        let trimmed = text.trim();
        if trimmed.starts_with('@') || (trimmed.starts_with('?') && trimmed.len() > 1) {
            return self.reference(trimmed);
        }
        if holds.may("enum")
            && let Some(n) = holds.named(trimmed)
        {
            return Ok(Value::Number(DECIMAL, n));
        }
        if holds.may("flags")
            && let Some(n) = flags(trimmed, holds)
        {
            return Ok(Value::Number(HEXADECIMAL, n));
        }
        type Read = fn(&str) -> Option<Value>;
        let kinds: [(&[&str], Read); 5] = [
            (&["color"], color),
            (&["boolean"], boolean),
            (&["integer"], integer),
            (&["dimension", "fraction"], measure),
            (&["float"], float),
        ];
        for (named, read) in kinds {
            if named.iter().any(|kind| holds.may(kind))
                && let Some(value) = read(trimmed)
            {
                return Ok(value);
            }
        }
        if holds.may("string") {
            return Ok(Value::Text(unescaped(text)?.into_owned()));
        }
        Err(format!(
            "`{text}` is no {}",
            holds.kinds.replace('|', " or ")
        ))
    }
}

/// `one|other`, each of them named; nothing at all is none of them.
fn flags(text: &str, holds: Holds) -> Option<u32> {
    if text.is_empty() {
        return Some(0);
    }
    text.split('|')
        .try_fold(0, |all, one| Some(all | holds.named(one.trim())?))
}

pub(crate) fn boolean(text: &str) -> Option<Value> {
    match text {
        "true" | "True" | "TRUE" => Some(Value::Number(BOOLEAN, u32::MAX)),
        "false" | "False" | "FALSE" => Some(Value::Number(BOOLEAN, 0)),
        _ => None,
    }
}

pub(crate) fn integer(text: &str) -> Option<Value> {
    if let Some(hex) = text.strip_prefix("0x").or(text.strip_prefix("0X")) {
        return Some(Value::Number(
            HEXADECIMAL,
            u32::from_str_radix(hex, 16).ok()?,
        ));
    }
    let n = text
        .parse::<i64>()
        .ok()
        .filter(|_| !text.starts_with('+'))?;
    let n = i32::try_from(n).map(i32::cast_unsigned).ok();
    n.map(|n| Value::Number(DECIMAL, n))
}

/// `#rgb`, `#argb`, `#rrggbb`, `#aarrggbb`.
pub(crate) fn color(text: &str) -> Option<Value> {
    let digits = text.strip_prefix('#')?;
    let digits: Vec<u32> = digits
        .chars()
        .map(|c| c.to_digit(16))
        .collect::<Option<_>>()?;
    let (kind, wide) = match digits.len() {
        8 => (0x1c, true),
        6 => (0x1d, true),
        4 => (0x1e, false),
        3 => (0x1f, false),
        _ => return None,
    };
    // Without its own, it is wholly opaque.
    let whole = if matches!(digits.len(), 3 | 6) {
        0xff
    } else {
        0
    };
    let n = digits.iter().fold(whole, |n: u32, d| match wide {
        true => n << 4 | d,
        false => n << 8 | d << 4 | d,
    });
    Some(Value::Number(kind, n))
}

pub(crate) fn float(text: &str) -> Option<Value> {
    Some(Value::Number(FLOAT, decimal(text)?.to_bits()))
}

/// A number of digits, a point and an exponent: not the words for no number that Rust also reads.
fn decimal(text: &str) -> Option<f32> {
    let digits = text.trim_start_matches('-');
    digits
        .starts_with(|c: char| c.is_ascii_digit() || c == '.')
        .then(|| text.parse().ok())?
}

/// A length (`16dp`, `2.5px`) or a part of something (`50%`, of itself; `50%p`, of what is around it).
pub(crate) fn measure(text: &str) -> Option<Value> {
    let end = text.rfind(|c: char| c.is_ascii_digit() || c == '.')? + 1;
    let (number, unit) = text.split_at_checked(end)?;
    let (kind, unit, by) = match unit.trim() {
        "px" => (DIMENSION, 0, 1.0),
        "dp" | "dip" => (DIMENSION, 1, 1.0),
        "sp" => (DIMENSION, 2, 1.0),
        "pt" => (DIMENSION, 3, 1.0),
        "in" => (DIMENSION, 4, 1.0),
        "mm" => (DIMENSION, 5, 1.0),
        "%" => (FRACTION, 0, 0.01),
        "%p" => (FRACTION, 1, 0.01),
        _ => return None,
    };
    let number = decimal(number.trim())? * by;
    Some(Value::Number(kind, fixed(number)? | unit))
}

/// A number as 24 bits, the sign's among them, and where its point is: before the last 0, 7, 15 or 23
/// bits. The most bits after the point that leave room for what is before it; none when none are needed.
fn fixed(number: f32) -> Option<u32> {
    const POINTS: [(u32, u32); 4] = [(0, 0), (1, 7), (2, 15), (3, 23)];
    let number = f64::from(number);
    let scaled = |bits: u32| {
        let by = number * f64::from(1u32 << bits);
        // Half away from zero, as a cast to an integer only cuts.
        let whole = (by + if by < 0.0 { -0.5 } else { 0.5 }) as i64;
        i32::try_from(whole)
            .ok()
            .filter(|n| (-(1 << 23)..1 << 23).contains(n))
    };
    let whole = scaled(23).is_none_or(|n| n & 0x7f_ffff == 0) && number == f64::from(number as i32);
    let mut points: Vec<(u32, u32)> = POINTS.into();
    if !whole {
        points.reverse();
    }
    points.into_iter().find_map(|(point, bits)| {
        let n = scaled(bits)?;
        Some(n.cast_unsigned() << 8 | point << 4)
    })
}

/// Text without its `\`: before `@`, `?`, `#`, a quote or itself it says that this is only text; `\n`,
/// `\t` and `\uXXXX` are what they are elsewhere.
pub(crate) fn unescaped(text: &str) -> Result<Cow<'_, str>, String> {
    if !text.contains('\\') {
        return Ok(Cow::Borrowed(text));
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                let c = u32::from_str_radix(&hex, 16)
                    .ok()
                    .filter(|_| hex.len() == 4);
                out.push(
                    c.and_then(char::from_u32)
                        .ok_or_else(|| format!("`\\u{hex}` is no character"))?,
                );
            }
            Some(c @ ('@' | '?' | '#' | '\'' | '"' | '\\')) => out.push(c),
            other => {
                let other = other.map(String::from).unwrap_or_default();
                return Err(format!("`\\{other}` says nothing"));
            }
        }
    }
    Ok(Cow::Owned(out))
}

#[cfg(test)]
mod tests {
    use super::{Names, Own, Value, unescaped};
    use crate::platform::Platform;

    struct One;

    impl Own for One {
        fn id(&self, kind: &str, name: &str) -> Option<u32> {
            ((kind, name) == ("color", "ground")).then_some(0x7f01_0000)
        }
    }

    fn says(attribute: &str, text: &str) -> Result<Value, alloc::string::String> {
        let platform = Platform::new();
        let holds = platform.find("attr", attribute).unwrap().holds;
        let names = Names {
            own: &One,
            platform: &platform,
        };
        names.value(text, holds)
    }

    #[test]
    fn a_value_is_what_its_attribute_holds() {
        for (attribute, text, kind, n) in [
            ("versionCode", "12", 0x10, 12),
            ("versionCode", "-1", 0x10, u32::MAX),
            ("versionCode", "0x7f", 0x11, 0x7f),
            ("exported", "true", 0x12, u32::MAX),
            ("exported", "false", 0x12, 0),
            ("screenOrientation", "portrait", 0x10, 1),
            ("configChanges", "orientation|uiMode", 0x11, 0x280),
            ("fillColor", "#F1F1EC", 0x1d, 0xfff1_f1ec),
            ("fillColor", "#80F1F1EC", 0x1c, 0x80f1_f1ec),
            ("fillColor", "#1a2", 0x1f, 0xff11_aa22),
            ("fillColor", "#81a2", 0x1e, 0x8811_aa22),
            ("theme", "@null", 1, 0),
            ("theme", "@color/ground", 1, 0x7f01_0000),
            (
                "theme",
                "@android:style/Theme.DeviceDefault.NoActionBar",
                1,
                0x0103_0129,
            ),
            ("theme", "?android:attr/theme", 2, 0x0101_0000),
            ("theme", "?android:theme", 2, 0x0101_0000),
            ("viewportWidth", "108", 4, 108f32.to_bits()),
            ("viewportWidth", "-.5", 4, (-0.5f32).to_bits()),
            ("width", "108dp", 5, 108 << 8 | 1),
            ("width", "-2px", 5, (-2i32 << 8).cast_unsigned()),
            ("width", "1.5sp", 5, (3 << 14) << 8 | 2 << 4 | 2),
            ("width", "0.5dp", 5, (1 << 22) << 8 | 3 << 4 | 1),
        ] {
            let want = Ok(Value::Number(kind, n));
            assert_eq!(says(attribute, text), want, "{attribute}={text}");
        }
        assert_eq!(says("versionName", "0.1"), Ok(Value::Text("0.1".into())));
        assert_eq!(says("value", "0.1.2"), Ok(Value::Text("0.1.2".into())));
        assert_eq!(says("label", r"\@home"), Ok(Value::Text("@home".into())));
        assert_eq!(says("value", "nan"), Ok(Value::Text("nan".into())));
    }

    #[test]
    fn what_it_cannot_hold_is_refused_in_words() {
        for (attribute, text, why) in [
            ("versionCode", "new", "`new` is no integer"),
            ("exported", "yes", "`yes` is no boolean"),
            (
                "configChanges",
                "orientation|all",
                "`orientation|all` is no flags",
            ),
            ("theme", "Dark", "`Dark` is no reference"),
            (
                "theme",
                "@style/Dark",
                "`@style/Dark` is not among the app's resources",
            ),
            (
                "theme",
                "@android:style/Dark",
                "Android has no public `@android:style/Dark`",
            ),
            (
                "theme",
                "@other:style/Dark",
                "`@other:style/Dark` is of a package that is not here",
            ),
            ("theme", "@Dark", "`@Dark` names no type: `@type/name`"),
        ] {
            assert_eq!(says(attribute, text), Err(why.into()));
        }
    }

    #[test]
    fn text_is_unescaped() {
        assert_eq!(unescaped(r"it\'s\n\u0041\\").unwrap(), "it's\nA\\");
        assert!(
            unescaped(r"\q").is_err() && unescaped(r"\u12").is_err() && unescaped("\\").is_err()
        );
    }
}
