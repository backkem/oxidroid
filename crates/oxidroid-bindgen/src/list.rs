//! The bind list: what stays by hand. The classes an app
//! uses, the members bound, the classes Rust extends or implements and what their forwarders
//! override, parameter names, and notes in words the text cannot give. One entry a line:
//!
//! ```text
//! min-sdk 34
//! identity java.lang.Void
//! note : the type argument of an answer that carries no value.
//! class android.os.Looper
//! member getSystemService(String name)
//! keeps-name
//! member myLooper()
//! note : this thread's, or null.
//! member onTrimMemory(int level)
//! extend
//! override attachBaseContext(android.content.Context base)
//! ```
//!
//! `note` belongs to the entry before it, and so does `keeps-name`: of a member's overloads, the one
//! that keeps the plain name, whatever their levels. An `identity` before any `class` goes in its package's
//! own file; after a `class`, in that class's file. Indentation and `#` lines are not read.

/// The whole list, in its order.
#[derive(Debug, Default)]
pub struct List {
    /// The app's `minSdkVersion`: a member above it is guarded (`Method::since`).
    pub min_sdk: u32,
    /// The classes bound, in order.
    pub classes: Vec<ClassEntry>,
    /// The identities that go in their package's own file, in order.
    pub identities: Vec<Identity>,
}

/// A class bound with members.
#[derive(Debug, Default)]
pub struct ClassEntry {
    /// Its dotted name.
    pub name: String,
    /// The words after its declaration in its documentation.
    pub note: Option<String>,
    /// Words after its name in its file's first line.
    pub about: Option<String>,
    /// Words that end its file's first line.
    pub module_end: Option<String>,
    /// The members bound, in order.
    pub members: Vec<MemberEntry>,
    /// `extend`: Rust extends it; the methods its forwarder overrides.
    pub extend: Option<Vec<MemberEntry>>,
    /// `made-by-name`: Android makes its forwarder by name (from the manifest), so the forwarder
    /// has a constructor of no arguments and the state comes from a factory Rust sets.
    pub made_by_name: bool,
    /// `implement`: Rust implements it (an interface).
    pub implement: bool,
    /// `answers`: an interface shaped as an answer by callback (rule 17).
    pub answers: bool,
    /// Identities written in its file.
    pub identities: Vec<Identity>,
}

/// A type identity: a class named by a bound member, with no member bound.
#[derive(Debug, Default)]
pub struct Identity {
    /// Its dotted name.
    pub name: String,
    /// The words after its declaration.
    pub note: Option<String>,
}

/// A member: its name, and for a method its parameters' types and names.
#[derive(Debug, Default, Clone)]
pub struct MemberEntry {
    /// The Java name.
    pub name: String,
    /// For a method, each parameter's type (as written) and name; none for a field.
    pub params: Option<Vec<(String, String)>>,
    /// The words after its declaration.
    pub note: Option<String>,
    /// `keeps-name`: of the overloads of its name, this one keeps it (rule 8).
    pub keeps_name: bool,
}

/// Which entry a `note` goes to.
enum Last {
    None,
    Identity(bool),
    Class,
    Member,
    Override,
}

impl List {
    /// Reads a list.
    pub fn parse(text: &str) -> Result<List, String> {
        let mut list = List::default();
        let mut last = Last::None;
        for (n, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let at = |why: &str| format!("bind list, line {}: {why}: {line}", n + 1);
            let (key, rest) = line.split_once(' ').unwrap_or((line, ""));
            let class = list.classes.last_mut();
            match key {
                "min-sdk" => {
                    list.min_sdk = rest.parse().map_err(|_| at("not a level"))?;
                }
                "class" => {
                    list.classes.push(ClassEntry {
                        name: rest.into(),
                        ..ClassEntry::default()
                    });
                    last = Last::Class;
                }
                "identity" => {
                    let id = Identity {
                        name: rest.into(),
                        note: None,
                    };
                    match class {
                        Some(c) => {
                            c.identities.push(id);
                            last = Last::Identity(true);
                        }
                        None => {
                            list.identities.push(id);
                            last = Last::Identity(false);
                        }
                    }
                }
                "member" | "override" => {
                    let Some(c) = class else {
                        return Err(at("a member before any class"));
                    };
                    let m = member(rest).map_err(|e| at(&e))?;
                    // The same name with the same types, written twice: refused, not bound twice.
                    let types = |m: &MemberEntry| -> Option<Vec<String>> {
                        m.params
                            .as_ref()
                            .map(|p| p.iter().map(|(t, _)| t.clone()).collect())
                    };
                    let same = |o: &MemberEntry| o.name == m.name && types(o) == types(&m);
                    let twice = if key == "member" {
                        c.members.iter().any(same)
                    } else {
                        c.extend.iter().flatten().any(same)
                    };
                    if twice {
                        return Err(at(&format!("`{}` is listed twice", rest.trim())));
                    }
                    if key == "member" {
                        c.members.push(m);
                        last = Last::Member;
                    } else {
                        let Some(o) = c.extend.as_mut() else {
                            return Err(at("an override before `extend`"));
                        };
                        o.push(m);
                        last = Last::Override;
                    }
                }
                "extend" | "made-by-name" | "implement" | "answers" | "about" | "module-end" => {
                    let Some(c) = class else {
                        return Err(at("before any class"));
                    };
                    match key {
                        "extend" => c.extend = Some(Vec::new()),
                        "made-by-name" if c.extend.is_none() => {
                            return Err(at("`made-by-name` before `extend`"));
                        }
                        "made-by-name" => c.made_by_name = true,
                        "implement" => c.implement = true,
                        "answers" => c.answers = true,
                        "about" => c.about = Some(rest.into()),
                        _ => c.module_end = Some(rest.into()),
                    }
                }
                "keeps-name" => {
                    let member = class.and_then(|c| c.members.last_mut());
                    let Some(m) = member.filter(|_| matches!(last, Last::Member)) else {
                        return Err(at("`keeps-name` with no member before it"));
                    };
                    m.keeps_name = true;
                }
                "note" => {
                    let note = Some(rest.to_string());
                    let slot = match (&last, class) {
                        (Last::Identity(false), _) => {
                            list.identities.last_mut().map(|i| &mut i.note)
                        }
                        (Last::Identity(true), Some(c)) => {
                            c.identities.last_mut().map(|i| &mut i.note)
                        }
                        (Last::Class, Some(c)) => Some(&mut c.note),
                        (Last::Member, Some(c)) => c.members.last_mut().map(|m| &mut m.note),
                        (Last::Override, Some(c)) => c
                            .extend
                            .as_mut()
                            .and_then(|o| o.last_mut())
                            .map(|m| &mut m.note),
                        _ => None,
                    };
                    match slot {
                        Some(s) if s.is_none() => *s = note,
                        Some(_) => return Err(at("a second note")),
                        None => return Err(at("a note with nothing before it")),
                    }
                }
                _ => return Err(at("not an entry")),
            }
        }
        Ok(list)
    }
}

/// `name`, or `name(type name, type name)`.
fn member(s: &str) -> Result<MemberEntry, String> {
    let Some(open) = s.find('(') else {
        return Ok(MemberEntry {
            name: s.into(),
            ..MemberEntry::default()
        });
    };
    let name = s[..open].to_string();
    let inner = s[open + 1..]
        .strip_suffix(')')
        .ok_or("a parameter list not closed")?;
    let mut params = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    let bytes: Vec<char> = inner.chars().collect();
    let mut parts = Vec::new();
    for (i, c) in bytes.iter().enumerate() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(bytes[start..i].iter().collect::<String>());
                start = i + 1;
            }
            _ => {}
        }
    }
    let tail: String = bytes[start..].iter().collect();
    if !tail.trim().is_empty() {
        parts.push(tail);
    }
    for p in parts {
        let p = p.trim();
        let Some(sp) = p.rfind(' ') else {
            return Err(format!("a parameter with no name: `{p}`"));
        };
        params.push((p[..sp].trim().to_string(), p[sp + 1..].to_string()));
    }
    Ok(MemberEntry {
        name,
        params: Some(params),
        ..MemberEntry::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_and_notes() {
        let list = List::parse(
            "min-sdk 34\nidentity java.lang.Void\nnote : no value.\nclass android.app.Activity\n\
             member requestFullscreenMode(int request, android.os.OutcomeReceiver<Void, Throwable> approvalCallback)\n\
             member FULLSCREEN_MODE_REQUEST_ENTER\nidentity android.app.ActivityManager\n\
             class android.app.Application\nextend\noverride onCreate()\nnote , on the main thread.\n",
        )
        .unwrap();
        assert_eq!(list.min_sdk, 34);
        assert_eq!(list.identities[0].note.as_deref(), Some(": no value."));
        let a = &list.classes[0];
        let p = a.members[0].params.as_ref().unwrap();
        assert_eq!(p[1].0, "android.os.OutcomeReceiver<Void, Throwable>");
        assert_eq!(p[1].1, "approvalCallback");
        assert!(a.members[1].params.is_none());
        assert_eq!(a.identities[0].name, "android.app.ActivityManager");
        let o = list.classes[1].extend.as_ref().unwrap();
        assert_eq!(o[0].note.as_deref(), Some(", on the main thread."));
    }

    #[test]
    fn made_by_name_after_extend_only() {
        let list = List::parse("class a.B\n  extend\n  made-by-name\n").unwrap();
        assert!(list.classes[0].made_by_name);
        assert!(!List::parse("class a.B\n  extend\n").unwrap().classes[0].made_by_name);
        assert!(
            List::parse("class a.B\n  made-by-name\n").is_err(),
            "before `extend`"
        );
    }

    #[test]
    fn a_note_twice_is_refused() {
        assert!(List::parse("class a.B\nnote x\nnote y\n").is_err());
    }

    #[test]
    fn keeps_name_is_a_member_s() {
        let l =
            List::parse("class a.B\nmember go(int a)\nnote x\nkeeps-name\nmember go()\n").unwrap();
        assert!(l.classes[0].members[0].keeps_name && !l.classes[0].members[1].keeps_name);
        assert!(List::parse("class a.B\nkeeps-name\n").is_err());
    }

    #[test]
    fn a_member_twice_is_refused() {
        let twice = List::parse("class a.B\n  member go(int a)\n  member go(int b)\n");
        assert!(twice.unwrap_err().contains("listed twice"));
        assert!(
            List::parse("class a.B\n  member go(int a)\n  member go(long a)\n  member go\n")
                .is_ok()
        );
        let over = List::parse("class a.B\n  extend\n  override go()\n  override go()\n");
        assert!(over.unwrap_err().contains("listed twice"));
    }
}
