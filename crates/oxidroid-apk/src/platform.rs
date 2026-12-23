//! What an app may name of Android itself: the attributes of its manifest, a style to begin from.

use alloc::collections::BTreeMap;

/// Cut from the framework's own resources: `LINEAGE.md`, at the repository's root.
const NAMES: &str = include_str!("../data/platform.txt");

/// Android's public resources by type and name.
#[derive(Debug)]
pub(crate) struct Platform {
    names: BTreeMap<(&'static str, &'static str), Name>,
}

/// One of them: its number, and for an attribute what it holds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Name {
    pub(crate) id: u32,
    pub(crate) holds: Holds,
}

/// What an attribute holds: the kinds of value, as `reference|string`, and the values that have names.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Holds {
    pub(crate) kinds: &'static str,
    values: &'static str,
}

impl Holds {
    /// Values of these kinds, none of which has a name.
    pub(crate) const fn of(kinds: &'static str) -> Holds {
        Holds { kinds, values: "" }
    }

    /// Whether a value of this kind may be there. An attribute of which nothing is said takes any.
    pub(crate) fn may(&self, kind: &str) -> bool {
        self.kinds.is_empty() || self.kinds.split('|').any(|k| k == kind)
    }

    /// The number of a value that has a name.
    pub(crate) fn named(&self, name: &str) -> Option<u32> {
        self.values.split(' ').find_map(|v| {
            let (n, value) = v.split_once('=')?;
            (n == name).then(|| u32::from_str_radix(value, 16).ok())?
        })
    }
}

impl Platform {
    pub(crate) fn new() -> Platform {
        let names = NAMES.lines().filter(|l| !l.starts_with('#'));
        let names = names.filter_map(|line| {
            let mut words = line.splitn(5, ' ');
            let (kind, name) = (words.next()?, words.next()?);
            let id = u32::from_str_radix(words.next()?, 16).ok()?;
            let holds = Holds {
                kinds: words.next().unwrap_or_default(),
                values: words.next().unwrap_or_default(),
            };
            Some(((kind, name), Name { id, holds }))
        });
        Platform {
            names: names.collect(),
        }
    }

    pub(crate) fn find(&self, kind: &str, name: &str) -> Option<Name> {
        // The map's keys are of the program's life, which these need not be.
        self.names.get(&(kind, name) as &(&str, &str)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::{NAMES, Platform};

    #[test]
    fn names_are_found_with_what_they_hold() {
        let all = Platform::new();
        assert_eq!(all.names.len(), NAMES.lines().count() - 2);
        assert_eq!(all.find("attr", "name").unwrap().id, 0x0101_0003);
        assert_eq!(
            all.find("style", "Theme.DeviceDefault.NoActionBar")
                .unwrap()
                .id,
            0x0103_0129
        );
        assert!(all.find("attr", "nothing").is_none());
        let changes = all.find("attr", "configChanges").unwrap().holds;
        assert!(changes.may("flags") && !changes.may("string"));
        assert_eq!(changes.named("uiMode"), Some(0x200));
        assert_eq!(changes.named("fontScale"), Some(0x4000_0000));
        assert_eq!(changes.named("uimode"), None);
        let turned = all.find("attr", "screenOrientation").unwrap().holds;
        assert_eq!(turned.named("unspecified"), Some(u32::MAX));
    }
}
