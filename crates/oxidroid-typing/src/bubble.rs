//! What Android's bubble beside a text offers: the items every text field of Android's has, by its own ids and words, so
//! that they read as they do in any app and in the phone's language.

use crate::Stands;

/// An item: its id (`android.R.id`) and its words (`android.R.string`), which are the same on every Android.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub id: i32,
    pub words: i32,
}

pub(crate) const CUT: Item = Item {
    id: 0x0102_0020,
    words: 0x0104_0003,
};
pub(crate) const COPY: Item = Item {
    id: 0x0102_0021,
    words: 0x0104_0001,
};
/// As text alone, without what the other app had it look like (`pasteAsPlainText`), and called "Paste".
pub(crate) const PASTE: Item = Item {
    id: 0x0102_0031,
    words: 0x0104_000b,
};
pub(crate) const SELECT_ALL: Item = Item {
    id: 0x0102_001f,
    words: 0x0104_000d,
};

/// What there is to do with what stands there, in Android's order. `clip` is whether something is on the clipboard.
/// Nothing of a `secret` leaves its field.
pub(crate) fn offered(stands: &Stands, secret: bool, clip: bool) -> Vec<Item> {
    let long = stands.text.encode_utf16().count();
    let chosen = stands.selected.len();
    let if_so = |yes: bool, item| yes.then_some(item);
    [
        if_so(chosen > 0 && !secret, CUT),
        if_so(chosen > 0 && !secret, COPY),
        if_so(clip, PASTE),
        if_so(chosen < long && !secret, SELECT_ALL),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(text: &str, selected: std::ops::Range<u32>, secret: bool, clip: bool) -> Vec<Item> {
        let stands = Stands {
            text: text.into(),
            selected,
            composing: None,
        };
        offered(&stands, secret, clip)
    }

    #[test]
    fn what_is_chosen_can_be_taken() {
        assert_eq!(of("so", 1..1, false, true), [PASTE, SELECT_ALL]);
        assert_eq!(of("so", 0..1, false, true), [CUT, COPY, PASTE, SELECT_ALL]);
        // Two letters of Rust's `char`, four of Java's.
        assert_eq!(of("\u{1f986}\u{1f986}", 0..4, false, false), [CUT, COPY]);
    }

    #[test]
    fn an_empty_field_takes_only_what_is_there() {
        assert_eq!(of("", 0..0, false, true), [PASTE]);
        assert_eq!(of("", 0..0, false, false), []);
    }

    #[test]
    fn a_secret_is_only_pasted_into() {
        assert_eq!(of("key", 0..3, true, true), [PASTE]);
        assert_eq!(of("key", 1..1, true, false), []);
    }
}
