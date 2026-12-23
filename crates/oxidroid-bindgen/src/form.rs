//! The model's text form: the generator's input of record, checked in beside the crate. One fact
//! a line, two spaces of indent per level, classes in the order of their binary names and their
//! members and levels in the order of their keys; types as the JVM writes signatures (JVMS
//! 4.7.9.1: `I`, `Ljava/lang/String;`, `TT;`, `[I`, `Ljava/util/List<+TE;>;`, `*` for `?`).
//!
//! ```text
//! oxidroid-bindgen model 2
//! source 37.2 fb-37.2.txt 4783593 f79a... https://android.googlesource.com/...
//! licence cf4d... https://android.googlesource.com/.../NOTICE Apache License, Version 2.0
//! class android/os/Looper class 34-or-before
//!   modifiers public final
//!   extends Ljava/lang/Object;
//!   member myLooper()Landroid/os/Looper; 34-or-before
//!     modifiers public static
//!     annotation @Nullable
//!     returns Landroid/os/Looper;
//! ```
//!
//! What a key says is not said again: a member's kind and name are its key's, and the key must be
//! what its parameters and result give. [`read`] takes one valid form only, what [`write`](fn@write) gives
//! back for what it read, byte for byte; it refuses anything else, naming the line, and panics on
//! nothing.

use std::collections::BTreeMap;

use crate::model::{
    Arg, BASES, Class, Kind, Level, Licence, Member, MemberKind, Model, Param, Source, Type,
    TypeVar, key,
};

/// The first line, with the form's version.
const HEADER: &str = "oxidroid-bindgen model 2";

/// The level of a source written by hand, which is of every level.
const BY_HAND: &str = "by-hand";

const KINDS: [(Kind, &str); 4] = [
    (Kind::Class, "class"),
    (Kind::Interface, "interface"),
    (Kind::Enum, "enum"),
    (Kind::Annotation, "annotation"),
];

/// The model in its text form.
pub fn write(m: &Model) -> String {
    let mut s = format!("{HEADER}\n");
    for src in &m.sources {
        s.push_str(&format!(
            "source {} {} {} {} {}\n",
            src.level
                .map_or_else(|| BY_HAND.to_string(), |l| l.to_string()),
            src.name,
            src.bytes,
            src.sha256,
            src.url
        ));
    }
    for l in &m.licences {
        s.push_str(&format!("licence {} {} {}\n", l.sha256, l.url, l.says));
    }
    let mut classes: Vec<&Class> = m.classes.values().collect();
    classes.sort_by(|a, b| a.binary.cmp(&b.binary));
    for c in classes {
        let kind = KINDS
            .iter()
            .find(|k| k.0 == c.kind)
            .map_or("class", |k| k.1);
        s.push_str(&format!("class {} {kind} {}\n", c.binary, c.since));
        words(&mut s, 1, "modifiers", &c.modifiers);
        for v in &c.tvars {
            s.push_str(&format!("  tvar {} {}\n", v.name, sig(&v.bound)));
        }
        if let Some(t) = &c.extends {
            s.push_str(&format!("  extends {}\n", sig(t)));
        }
        for t in &c.implements {
            s.push_str(&format!("  implements {}\n", sig(t)));
        }
        for (k, mem) in &c.members {
            s.push_str(&format!("  member {k} {}\n", mem.since));
            member(&mut s, mem);
        }
        for (k, l) in &c.levels {
            s.push_str(&format!("  levels {k} {l}\n"));
        }
    }
    s
}

fn words(s: &mut String, depth: usize, what: &str, w: &[String]) {
    if !w.is_empty() {
        s.push_str(&format!("{}{what} {}\n", "  ".repeat(depth), w.join(" ")));
    }
}

fn member(s: &mut String, m: &Member) {
    words(s, 2, "modifiers", &m.modifiers);
    for a in &m.annotations {
        s.push_str(&format!("    annotation {a}\n"));
    }
    for v in &m.tvars {
        s.push_str(&format!("    tvar {} {}\n", v.name, sig(&v.bound)));
    }
    if let Some(t) = &m.returns {
        s.push_str(&format!("    returns {}\n", sig(t)));
    }
    for p in &m.params {
        let va = if p.varargs { " varargs" } else { "" };
        s.push_str(&format!("    param {}{va}\n", sig(&p.ty)));
        for a in &p.annotations {
            s.push_str(&format!("      annotation {a}\n"));
        }
    }
    for t in &m.throws {
        s.push_str(&format!("    throws {}\n", sig(t)));
    }
    if let Some(v) = &m.value {
        s.push_str(&format!("    value {v}\n"));
    }
}

/// A type as a signature.
pub fn sig(t: &Type) -> String {
    match t {
        Type::Base(b) => BASES
            .iter()
            .find(|x| x.0 == *b)
            .map_or('V', |x| x.2)
            .to_string(),
        Type::Var(n) => format!("T{n};"),
        Type::Array(e) => format!("[{}", sig(e)),
        Type::Class { binary, args } if args.is_empty() => format!("L{binary};"),
        Type::Class { binary, args } => {
            let a: String = args
                .iter()
                .map(|a| match a {
                    Arg::Is(t) => sig(t),
                    Arg::Any => "*".into(),
                    Arg::Extends(t) => format!("+{}", sig(t)),
                    Arg::Super(t) => format!("-{}", sig(t)),
                })
                .collect();
            format!("L{binary}<{a}>;")
        }
    }
}

/// A signature as a type; the whole of `s`.
pub fn parse_sig(s: &str) -> Result<Type, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut at = 0;
    let t = one(&chars, &mut at, 0)?;
    if at != chars.len() {
        return Err(format!("`{s}`: more after the type"));
    }
    Ok(t)
}

/// Deeper than any type of the API: a guard against a line built to exhaust the stack.
const DEEPEST: usize = 32;

fn one(c: &[char], at: &mut usize, depth: usize) -> Result<Type, String> {
    if depth > DEEPEST {
        return Err("a type nested too deep".into());
    }
    let first = *c.get(*at).ok_or("a type cut short")?;
    *at += 1;
    if let Some(b) = BASES.iter().find(|b| b.2 == first) {
        return Ok(Type::Base(b.0));
    }
    match first {
        '[' => Ok(Type::Array(Box::new(one(c, at, depth + 1)?))),
        'T' => Ok(Type::Var(until(c, at, &[';'])?)),
        'L' => {
            let binary = until(c, at, &[';', '<'])?;
            let mut args = Vec::new();
            if c.get(*at - 1) == Some(&'<') {
                while c.get(*at) != Some(&'>') {
                    let a = match c.get(*at) {
                        Some('*') => {
                            *at += 1;
                            Arg::Any
                        }
                        Some('+') => {
                            *at += 1;
                            Arg::Extends(one(c, at, depth + 1)?)
                        }
                        Some('-') => {
                            *at += 1;
                            Arg::Super(one(c, at, depth + 1)?)
                        }
                        Some(_) => Arg::Is(one(c, at, depth + 1)?),
                        None => return Err("type arguments cut short".into()),
                    };
                    args.push(a);
                }
                *at += 1;
                if c.get(*at) != Some(&';') || args.is_empty() {
                    return Err("type arguments not closed by `>;`".into());
                }
                *at += 1;
            }
            Ok(Type::Class { binary, args })
        }
        other => Err(format!("`{other}` begins no type")),
    }
}

/// The characters up to one of `ends`, which is passed; none empty.
fn until(c: &[char], at: &mut usize, ends: &[char]) -> Result<String, String> {
    let start = *at;
    while let Some(ch) = c.get(*at) {
        *at += 1;
        if ends.contains(ch) {
            let s: String = c.get(start..*at - 1).unwrap_or_default().iter().collect();
            if s.is_empty() || s.contains(['<', '>', ';', ' ']) {
                return Err(format!("`{s}` is no name"));
            }
            return Ok(s);
        }
    }
    Err("a name not ended".into())
}

/// A line: its number, its depth (indent / 2), its word and the rest.
struct Line<'a> {
    n: usize,
    depth: usize,
    word: &'a str,
    rest: &'a str,
}

fn lines(text: &str) -> Vec<Line<'_>> {
    text.lines()
        .enumerate()
        .map(|(i, l)| {
            let body = l.trim_start_matches(' ');
            let depth = (l.len() - body.len()) / 2;
            let (word, rest) = body.split_once(' ').unwrap_or((body, ""));
            Line {
                n: i + 1,
                depth,
                word,
                rest,
            }
        })
        .collect()
}

/// Reads the text form: one valid form only.
pub fn read(text: &str) -> Result<Model, String> {
    let m = parse(text)?;
    let again = write(&m);
    if again != text {
        let n = again
            .lines()
            .zip(text.lines())
            .position(|(a, b)| a != b)
            .unwrap_or_else(|| again.lines().count().min(text.lines().count()))
            + 1;
        return Err(format!(
            "line {n}: not the model's one form (order, spacing, or a fact said twice)"
        ));
    }
    Ok(m)
}

type Lines<'t, 'l> = std::iter::Peekable<std::slice::Iter<'t, Line<'l>>>;

fn parse(text: &str) -> Result<Model, String> {
    let ls = lines(text);
    let mut it = ls.iter().peekable();
    let at = |l: &Line, e: String| format!("line {}: {e}", l.n);
    match it.next() {
        Some(l) if l.depth == 0 && format!("{} {}", l.word, l.rest) == HEADER => {}
        _ => return Err(format!("line 1: not `{HEADER}`")),
    }
    let mut m = Model::default();
    while let Some(l) = it.next_if(|l| l.word == "source") {
        let w: Vec<&str> = l.rest.split(' ').collect();
        let [level, name, bytes, sha256, url] = w.as_slice() else {
            return Err(at(l, "a source is `LEVEL NAME BYTES SHA256 URL`".into()));
        };
        let level = match *level {
            BY_HAND => None,
            n => Some(Level::parse(n).map_err(|e| at(l, e))?),
        };
        let bytes = bytes
            .parse()
            .map_err(|_| at(l, format!("`{bytes}` is no size")))?;
        m.sources.push(Source {
            level,
            name: name.to_string(),
            bytes,
            sha256: sha256.to_string(),
            url: url.to_string(),
        });
    }
    while let Some(l) = it.next_if(|l| l.word == "licence") {
        let w: Vec<&str> = l.rest.splitn(3, ' ').collect();
        let [sha256, url, says] = w.as_slice() else {
            return Err(at(l, "a licence is `SHA256 URL WORDS`".into()));
        };
        m.licences.push(Licence {
            sha256: sha256.to_string(),
            url: url.to_string(),
            says: says.to_string(),
        });
    }
    if m.licences.is_empty() {
        return Err("no `licence` line after the sources".into());
    }
    while let Some(l) = it.next() {
        if l.depth != 0 || l.word != "class" {
            return Err(at(l, format!("`{}` where a class begins", l.word)));
        }
        let c = class(l, &mut it).map_err(|e| at(l, e))?;
        if m.classes.insert(c.dotted(), c).is_some() {
            return Err(at(l, "a class said twice".into()));
        }
    }
    Ok(m)
}

fn class(head: &Line, it: &mut Lines) -> Result<Class, String> {
    let w: Vec<&str> = head.rest.split(' ').collect();
    let [binary, kind, since] = w.as_slice() else {
        return Err("a class is `BINARY KIND LEVEL`".into());
    };
    let kind = KINDS
        .iter()
        .find(|k| k.1 == *kind)
        .ok_or_else(|| format!("`{kind}` is no kind"))?
        .0;
    let mut c = Class {
        binary: binary.to_string(),
        kind,
        modifiers: Vec::new(),
        tvars: Vec::new(),
        extends: None,
        implements: Vec::new(),
        since: Level::parse(since)?,
        members: BTreeMap::new(),
        levels: BTreeMap::new(),
    };
    while let Some(l) = it.next_if(|l| l.depth == 1) {
        let on = |e: String| format!("{e} (line {})", l.n);
        match l.word {
            "modifiers" => c.modifiers = l.rest.split(' ').map(str::to_string).collect(),
            "tvar" => c.tvars.push(tvar(l.rest).map_err(on)?),
            "extends" => c.extends = Some(parse_sig(l.rest).map_err(on)?),
            "implements" => c.implements.push(parse_sig(l.rest).map_err(on)?),
            "levels" => {
                let (k, v) = l
                    .rest
                    .split_once(' ')
                    .ok_or_else(|| on("levels are `KEY LEVEL`".into()))?;
                c.levels.insert(k.into(), Level::parse(v).map_err(on)?);
            }
            "member" => {
                let (k, mem) = member_lines(l, it, &c).map_err(on)?;
                c.members.insert(k, mem);
            }
            other => return Err(on(format!("`{other}` is no fact of a class"))),
        }
    }
    Ok(c)
}

fn tvar(rest: &str) -> Result<TypeVar, String> {
    let (name, bound) = rest
        .split_once(' ')
        .ok_or("a type variable is `NAME BOUND`")?;
    Ok(TypeVar {
        name: name.into(),
        bound: parse_sig(bound)?,
    })
}

fn member_lines(head: &Line, it: &mut Lines, c: &Class) -> Result<(String, Member), String> {
    let w: Vec<&str> = head.rest.split(' ').collect();
    let [k, since] = w.as_slice() else {
        return Err("a member is `KEY LEVEL`".into());
    };
    let (kind, name) = match k.split_once('(') {
        None => (MemberKind::Field, k.to_string()),
        Some(("<init>", _)) => (MemberKind::Ctor, c.name()),
        Some((n, _)) => (MemberKind::Method, n.to_string()),
    };
    let mut m = Member {
        kind,
        name,
        modifiers: Vec::new(),
        annotations: Vec::new(),
        tvars: Vec::new(),
        returns: None,
        params: Vec::new(),
        throws: Vec::new(),
        value: None,
        since: Level::parse(since)?,
    };
    while let Some(l) = it.next_if(|l| l.depth >= 2) {
        let on = |e: String| format!("{e} (line {})", l.n);
        match (l.depth, l.word) {
            (2, "modifiers") => m.modifiers = l.rest.split(' ').map(str::to_string).collect(),
            (2, "annotation") => m.annotations.push(l.rest.into()),
            (2, "tvar") => m.tvars.push(tvar(l.rest).map_err(on)?),
            (2, "returns") => m.returns = Some(parse_sig(l.rest).map_err(on)?),
            (2, "param") => {
                let (s, varargs) = match l.rest.strip_suffix(" varargs") {
                    Some(s) => (s, true),
                    None => (l.rest, false),
                };
                m.params.push(Param {
                    annotations: Vec::new(),
                    ty: parse_sig(s).map_err(on)?,
                    varargs,
                });
            }
            (3, "annotation") => m
                .params
                .last_mut()
                .ok_or_else(|| on("an annotation of no parameter".into()))?
                .annotations
                .push(l.rest.into()),
            (2, "throws") => m.throws.push(parse_sig(l.rest).map_err(on)?),
            (2, "value") => m.value = Some(l.rest.into()),
            (_, other) => return Err(on(format!("`{other}` is no fact of a member"))),
        }
    }
    if (m.kind == MemberKind::Ctor) == m.returns.is_some() {
        return Err("a method and a field have a type, a constructor none".into());
    }
    let want = key(&m, &c.tvars)?;
    if want != *k {
        return Err(format!("the key is `{k}`, its facts give `{want}`"));
    }
    Ok((want, m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Base, How, LEVEL_1};

    /// A small generator of its own (xorshift64), so the law runs over many models with no crate.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, n: usize) -> usize {
            (self.next() % n.max(1) as u64) as usize
        }
        fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
            of[self.below(of.len())]
        }
        fn level(&mut self) -> Level {
            Level {
                major: 1 + self.below(37) as u32,
                minor: if self.below(5) == 0 { 2 } else { 0 },
                how: [How::OrBefore, How::Exact, How::Flagged][self.below(3)],
            }
        }
    }

    const CLASSES: [&str; 6] = [
        "android/os/Looper",
        "android/view/WindowInsets$Type",
        "java/lang/String",
        "java/lang/Object",
        "android/os/OutcomeReceiver",
        "a/b/C$D$E",
    ];

    /// A type as the cut makes them: of the classes above, the type variables in scope, arrays
    /// and arguments, at most `depth` deep.
    fn ty(r: &mut Rng, vars: &[String], depth: usize) -> Type {
        let choice = if depth == 0 { r.below(3) } else { r.below(5) };
        match choice {
            0 => Type::Base(BASES[r.below(8)].0),
            1 if !vars.is_empty() => Type::Var(vars[r.below(vars.len())].clone()),
            3 => Type::Array(Box::new(ty(r, vars, depth - 1))),
            4 => {
                let args = (0..1 + r.below(2))
                    .map(|_| match r.below(4) {
                        0 => Arg::Any,
                        1 => Arg::Extends(object(r, vars, depth - 1)),
                        2 => Arg::Super(object(r, vars, depth - 1)),
                        _ => Arg::Is(object(r, vars, depth - 1)),
                    })
                    .collect();
                Type::Class {
                    binary: r.pick(&CLASSES).into(),
                    args,
                }
            }
            _ => Type::Class {
                binary: r.pick(&CLASSES).into(),
                args: Vec::new(),
            },
        }
    }

    /// A type that is no primitive (an argument's).
    fn object(r: &mut Rng, vars: &[String], depth: usize) -> Type {
        loop {
            let t = ty(r, vars, depth);
            if !matches!(t, Type::Base(_)) {
                return t;
            }
        }
    }

    fn tvars(r: &mut Rng, names: &[&str]) -> Vec<TypeVar> {
        let n = r.below(3);
        names
            .iter()
            .take(n)
            .map(|name| TypeVar {
                name: name.to_string(),
                bound: Type::Class {
                    binary: r.pick(&CLASSES).into(),
                    args: Vec::new(),
                },
            })
            .collect()
    }

    fn words(r: &mut Rng, of: &[&str]) -> Vec<String> {
        (0..r.below(3)).map(|_| r.pick(of).to_string()).collect()
    }

    /// A model of the shape the cut makes, from a seed.
    fn model(seed: u64) -> Model {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut m = Model {
            sources: (0..r.below(4))
                .map(|i| Source {
                    level: (r.below(4) > 0).then(|| r.level()),
                    name: format!("file-{i}.txt"),
                    bytes: r.next() >> 20,
                    sha256: format!("{:064x}", r.next()),
                    url: format!("https://example.com/a/{i}"),
                })
                .collect(),
            licences: (0..1 + r.below(3))
                .map(|i| Licence {
                    sha256: format!("{:064x}", r.next()),
                    url: format!("https://example.com/NOTICE/{i}"),
                    says: "Apache License, Version 2.0".into(),
                })
                .collect(),
            classes: BTreeMap::new(),
        };
        let binaries = ["x/A", "x/A$B", "y/z/C", "y/D", "w/E$F$G"];
        for b in binaries.iter().take(1 + r.below(binaries.len())) {
            let ctvars = tvars(&mut r, &["T", "E"]);
            let since = r.level();
            let mut c = Class {
                binary: b.to_string(),
                kind: KINDS[r.below(4)].0,
                modifiers: words(&mut r, &["public", "final", "abstract", "static"]),
                tvars: ctvars.clone(),
                extends: (r.below(2) == 0).then(|| Type::Class {
                    binary: r.pick(&CLASSES).into(),
                    args: Vec::new(),
                }),
                implements: (0..r.below(3))
                    .map(|_| object(&mut r, &[], 1))
                    .filter(|t| matches!(t, Type::Class { .. }))
                    .collect(),
                since,
                members: BTreeMap::new(),
                levels: BTreeMap::new(),
            };
            for _ in 0..r.below(6) {
                let kind = [MemberKind::Ctor, MemberKind::Method, MemberKind::Field][r.below(3)];
                let mtvars = if kind == MemberKind::Field {
                    Vec::new()
                } else {
                    tvars(&mut r, &["R", "T"])
                };
                let vars: Vec<String> = ctvars
                    .iter()
                    .chain(&mtvars)
                    .map(|v| v.name.clone())
                    .collect();
                let mem = Member {
                    kind,
                    name: match kind {
                        MemberKind::Ctor => c.name(),
                        _ => r
                            .pick(&["go", "getX", "ACTIVITY_SERVICE", "onCreate"])
                            .into(),
                    },
                    modifiers: words(&mut r, &["public", "protected", "static", "final"]),
                    annotations: words(&mut r, &["@NonNull", "@CallSuper", "@FlaggedApi(\"a.b\")"]),
                    tvars: mtvars,
                    returns: match kind {
                        MemberKind::Ctor => None,
                        MemberKind::Method if r.below(3) == 0 => Some(Type::Base(Base::Void)),
                        _ => Some(ty(&mut r, &vars, 2)),
                    },
                    params: if kind == MemberKind::Field {
                        Vec::new()
                    } else {
                        (0..r.below(3))
                            .map(|_| Param {
                                annotations: words(&mut r, &["@Nullable", "@NonNull"]),
                                ty: ty(&mut r, &vars, 2),
                                varargs: r.below(6) == 0,
                            })
                            .collect()
                    },
                    throws: if kind == MemberKind::Field {
                        Vec::new()
                    } else {
                        (0..r.below(2))
                            .map(|_| Type::Class {
                                binary: "java/io/IOException".into(),
                                args: Vec::new(),
                            })
                            .collect()
                    },
                    value: (kind == MemberKind::Field && r.below(2) == 0)
                        .then(|| r.pick(&["1", "\"a b\"", "-3L"]).into()),
                    since: r.level(),
                };
                let k = key(&mem, &c.tvars).unwrap();
                c.members.insert(k, mem);
            }
            for _ in 0..r.below(3) {
                c.levels
                    .insert(r.pick(&["a()V", "b(I)Z", "FIELD"]).into(), r.level());
            }
            m.classes.insert(c.dotted(), c);
        }
        m
    }

    /// The law: any model of the cut's shape, written and read back, is the same model, and
    /// written again is the same text.
    #[test]
    fn a_model_written_and_read_back_is_the_same() {
        for seed in 0..2_000 {
            let m = model(seed);
            let text = write(&m);
            let back = read(&text).unwrap_or_else(|e| panic!("seed {seed}: {e}\n{text}"));
            assert_eq!(back, m, "seed {seed}");
            assert_eq!(write(&back), text, "seed {seed}");
        }
    }

    /// The model checked in reads, and is written back byte for byte.
    #[test]
    fn the_model_checked_in_is_in_its_one_form() {
        let text = std::fs::read_to_string(crate::MODEL).unwrap();
        let m = read(&text).unwrap();
        assert_eq!(write(&m), text);
        assert!(
            m.classes.contains_key("java.lang.String"),
            "rule 28 reads it"
        );
    }

    /// Every signature the generator makes reads back as its type.
    #[test]
    fn a_signature_reads_back() {
        for seed in 0..2_000 {
            let mut r = Rng(seed * 2 + 1);
            let t = ty(&mut r, &["T".into()], 4);
            assert_eq!(parse_sig(&sig(&t)), Ok(t));
        }
    }

    const SMALL: &str = "oxidroid-bindgen model 2
licence 00 a/NOTICE a test's
class a/B class 1
  tvar T Ljava/lang/Object;
  member <init>()V 1
  member pick(Landroid/os/Parcelable;)V 21-or-before
    tvar T Landroid/os/Parcelable;
    returns V
    param TT;
class a/C interface 3
";

    fn refused(text: &str, words: &str) {
        match read(text) {
            Ok(_) => panic!("read:\n{text}"),
            Err(e) => assert!(e.contains(words), "`{e}` lacks `{words}`"),
        }
    }

    #[test]
    fn a_small_model_reads() {
        let m = read(SMALL).unwrap();
        assert_eq!(m.classes["a.C"].since, Level::parse("3").unwrap());
        let pick = &m.classes["a.B"].members["pick(Landroid/os/Parcelable;)V"];
        assert_eq!(pick.since.how, How::OrBefore);
        assert_eq!(m.classes["a.B"].members["<init>()V"].since, LEVEL_1);
    }

    /// Of the two findings, the first: a method's own type variable erases to its own bound, even
    /// where its class has one of the same name.
    #[test]
    fn a_method_s_own_type_variable_erases_to_its_bound() {
        let m = read(SMALL).unwrap();
        assert!(
            m.classes["a.B"]
                .members
                .contains_key("pick(Landroid/os/Parcelable;)V")
        );
        let class_s = SMALL.replace(
            "member pick(Landroid/os/Parcelable;)V",
            "member pick(Ljava/lang/Object;)V",
        );
        refused(&class_s, "its facts give `pick(Landroid/os/Parcelable;)V`");
    }

    #[test]
    fn anything_but_the_one_form_is_refused() {
        let (head, b) = SMALL.split_at(SMALL.find("class a/B").unwrap());
        let (b, c) = b.split_at(b.find("class a/C").unwrap());
        refused(&format!("{head}{c}{b}"), "line 3: not the model's one form");
        refused(&SMALL.replace("model 2", "model 1"), "line 1");
        refused(&SMALL.replace("  tvar T Ljava", " tvar T Ljava"), "line 4");
        refused(
            &SMALL.replace(
                "class a/C interface 3\n",
                "class a/C interface 3\n  modifiers public\n  modifiers public\n",
            ),
            "line 12: not the model's one form",
        );
        refused(&SMALL.replace("21-or-before", "21-or-so"), "is not a level");
        refused(
            &SMALL.replace("<init>()V 1", "<init>()V 1\n    returns V"),
            "a constructor none",
        );
        refused(&SMALL.replace("interface", "struct"), "`struct` is no kind");
        refused(
            &SMALL.replace("param TT;", "param TU;"),
            "`U` is not in scope",
        );
        refused(&SMALL.replace("licence", "license"), "no `licence`");
        refused(&format!("{SMALL}{SMALL}"), "line 11");
        let deep = format!("{}I", "[".repeat(100));
        refused(
            &SMALL.replace("param TT;", &format!("param {deep}")),
            "too deep",
        );
    }

    /// Untrusted text never panics: every cut of the model checked in at a line's end, and every
    /// byte of a small model and of generated ones changed to each of a few characters.
    #[test]
    fn no_text_makes_it_panic() {
        let text = std::fs::read_to_string(crate::MODEL).unwrap();
        for (i, _) in text.match_indices('\n') {
            let _ = read(&text[..i]);
            let _ = read(&text[..i + 1]);
        }
        let mut texts = vec![SMALL.to_string()];
        texts.extend((0..3).map(|s| write(&model(s))));
        for t in &texts {
            let b = t.as_bytes();
            for i in 0..b.len() {
                for c in *b" \n<>;LT[(9.x" {
                    let mut m = b.to_vec();
                    m[i] = c;
                    if let Ok(s) = String::from_utf8(m) {
                        let _ = read(&s);
                    }
                }
                let _ = read(std::str::from_utf8(&b[..i]).unwrap_or(""));
            }
        }
        for s in [
            "", "L", "L;", "L<>;", "La<;", "La<*", "T", "[", "[[", "La<I>", "La<I>x",
        ] {
            assert!(parse_sig(s).is_err(), "{s}");
        }
    }
}
