//! Since when a class or a member is there, read from the source tree's own signature files: the
//! same file at the release tag of each level. What the text of a level has and the one before it
//! has not is of that level. This says less than a list of levels would, and [`Level`] says how
//! much: what the oldest text has already may be older (`34-or-before`), so may what is new in a
//! text whose level is not the one after the last text's (`37.2-or-before` where 37.1 has none),
//! and what a text declares behind a flag may be off in that level's release (`35-flagged`).

use crate::cut;
use crate::model::{How, Level};
use crate::signature::Api;

/// The texts of the levels, oldest first; the last gives the model its facts.
#[derive(Debug, Default)]
pub struct Texts(Vec<(Level, Api)>);

impl Texts {
    /// The API of `level`, made empty when it is not there yet.
    pub fn at(&mut self, level: Level) -> &mut Api {
        let i = match self.0.binary_search_by_key(&level, |t| t.0) {
            Ok(i) => i,
            Err(i) => {
                self.0.insert(i, (level, Api::default()));
                i
            }
        };
        &mut self.0[i].1
    }

    /// Every API, for what is of all levels.
    pub fn all(&mut self) -> impl Iterator<Item = &mut Api> {
        self.0.iter_mut().map(|t| &mut t.1)
    }

    /// The newest text's API.
    pub fn newest(&self) -> Result<&Api, String> {
        self.0
            .last()
            .map(|t| &t.1)
            .ok_or("no signature file".into())
    }

    /// The level of a class of the newest text.
    pub fn class(&self, dotted: &str) -> Result<Level, String> {
        self.since(|api| {
            let there = api.classes.contains_key(dotted);
            Ok(there.then(|| flagged_class(api, dotted)))
        })?
        .ok_or_else(|| format!("`{dotted}` is not in the newest text"))
    }

    /// The level of the member of key `key` as seen on `dotted`: declared there, up its
    /// superclasses or on their interfaces, as each text's own tree has them.
    pub fn member(&self, dotted: &str, key: &str) -> Result<Option<Level>, String> {
        self.since(|api| seen(api, dotted, key))
    }

    /// The oldest text of the unbroken run up to the newest that has something, `has` saying
    /// whether one does and whether behind a flag.
    fn since(
        &self,
        has: impl Fn(&Api) -> Result<Option<bool>, String>,
    ) -> Result<Option<Level>, String> {
        let mut first = None;
        for (i, (level, api)) in self.0.iter().enumerate().rev() {
            let Some(flagged) = has(api)? else { break };
            let before = i.checked_sub(1).map(|b| self.0[b].0);
            let next = before.is_some_and(|b| {
                level.minor == 0 || (b.major == level.major && b.minor + 1 == level.minor)
            });
            first = Some(Level {
                how: match (flagged, next) {
                    (true, _) => How::Flagged,
                    (false, true) => How::Exact,
                    (false, false) => How::OrBefore,
                },
                ..*level
            });
        }
        Ok(first)
    }
}

/// Whether a class of `api` is behind a flag: its own, or that of a class it is nested in (the
/// text writes the flag on the outer class only).
fn flagged_class(api: &Api, dotted: &str) -> bool {
    let mut d = dotted;
    loop {
        if api.classes.get(d).is_some_and(|c| c.flagged) {
            return true;
        }
        match d.rsplit_once('.') {
            Some((outer, _)) => d = outer,
            None => return false,
        }
    }
}

/// Whether `api` has `key` on `dotted` or above it, and whether behind a flag there (the
/// member's own, or a class's on the way).
fn seen(api: &Api, dotted: &str, key: &str) -> Result<Option<bool>, String> {
    let mut todo = vec![dotted.to_string()];
    let mut done: Vec<String> = Vec::new();
    let below = flagged_class(api, dotted);
    while !todo.is_empty() {
        let d = todo.remove(0);
        if done.contains(&d) {
            continue;
        }
        if let Some(c) = api.classes.get(&d) {
            if let Some(flagged) = cut::declares(api, c, key)? {
                return Ok(Some(flagged || below || flagged_class(api, &d)));
            }
            todo.extend(
                c.extends
                    .iter()
                    .chain(&c.implements)
                    .map(|s| cut::dotted_of(s)),
            );
        }
        done.push(d);
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Four levels' texts of one class: what each adds.
    fn texts() -> Texts {
        let mut t = Texts::default();
        let base = "method public void old();";
        let flagged = "method @FlaggedApi(\"a.b\") public void maybe(int);";
        let plain = "method public void maybe(int);";
        let new = "method public void plain();";
        let last = "method public <T extends a.Base> T last(T);";
        // Given out of order: the levels order them.
        for (level, on_base, on_thing) in [
            ("37.2", format!("{base}{plain}"), format!("{new}{last}")),
            ("34", String::new(), base.to_string()),
            ("36", format!("{base}{plain}"), new.to_string()),
            ("35", format!("{base}{flagged}"), String::new()),
        ] {
            let lines = |m: &str| m.replace(';', ";\n");
            let text = format!(
                "package a {{\n  public class Base {{\n{}  }}\n  public class Thing extends a.Base \
                 {{\n{}  }}\n}}\n",
                lines(&on_base),
                lines(&on_thing)
            );
            crate::signature::parse(&text, t.at(Level::parse(level).unwrap())).unwrap();
        }
        t
    }

    fn on(class: &str, key: &str) -> Option<String> {
        texts().member(class, key).unwrap().map(|l| l.to_string())
    }

    /// The oldest text says "or before", a level right after the last one's its own, a level after
    /// a gap "or before" again, and a flag that it may be off.
    #[test]
    fn a_level_says_how_much_it_knows() {
        assert_eq!(
            texts().class("a.Thing").unwrap().to_string(),
            "34-or-before"
        );
        assert_eq!(on("a.Thing", "plain()V").as_deref(), Some("36"));
        assert_eq!(on("a.Thing", "maybe(I)V").as_deref(), Some("35-flagged"));
        assert_eq!(
            on("a.Thing", "last(La/Base;)La/Base;").as_deref(),
            Some("37.2-or-before")
        );
        assert_eq!(on("a.Thing", "none()V"), None);
        assert!(texts().class("a.None").is_err());
    }

    /// A class nested in one behind a flag is behind it, though the text does not say so again.
    #[test]
    fn a_flag_covers_what_is_nested() {
        let mut t = texts();
        let text = "package b {\n  @FlaggedApi(\"a.b\") public class Out {\n  }\n  public static \
                    class Out.In {\n    method public void go();\n  }\n}\n";
        for level in ["36", "37.2"] {
            crate::signature::parse(text, t.at(Level::parse(level).unwrap())).unwrap();
        }
        assert_eq!(t.class("b.Out.In").unwrap().to_string(), "36-flagged");
        let go = t.member("b.Out.In", "go()V").unwrap().unwrap();
        assert_eq!(go.to_string(), "36-flagged");
    }

    /// A member that moved up the tree is as old on the class it left as it was there.
    #[test]
    fn a_member_is_as_old_as_it_is_on_the_class_asked() {
        assert_eq!(on("a.Thing", "old()V").as_deref(), Some("34-or-before"));
        assert_eq!(on("a.Base", "old()V").as_deref(), Some("35"));
    }
}
