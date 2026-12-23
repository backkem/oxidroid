//! The API's facts as the bindings are written from them, resolved once from the sources (the
//! signature texts of the source tree, [`crate::cut`]) and kept in a text form of their own
//! ([`crate::form`]): classes by name, their members by `name(descriptor)`, types as values, each
//! member's API level found. Nothing in it is Rust's: the emitter decides that.

use std::collections::BTreeMap;

/// An API level: `37.2` is level 37, minor 2; and how much is known of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Level {
    /// The major level.
    pub major: u32,
    /// The minor level (0 for a level written without one).
    pub minor: u32,
    /// Whether it is that level, or one before, or perhaps one after.
    pub how: How,
}

/// How much the texts say of a level (`crate::levels`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum How {
    /// `34-or-before`: there at 34; what is older has no text to say so.
    OrBefore,
    /// `35`: new in it.
    Exact,
    /// `35-flagged`: first declared in 35's text, behind a flag (`@FlaggedApi`), so a device of 35
    /// may not have it.
    Flagged,
}

/// Level 1.
pub const LEVEL_1: Level = Level {
    major: 1,
    minor: 0,
    how: How::Exact,
};

/// Each doubt a level may carry, as the form writes it after the number.
const HOW: [(How, &str); 2] = [(How::OrBefore, "-or-before"), (How::Flagged, "-flagged")];

impl Level {
    /// `37.2`, `34-or-before`, `35-flagged`; a minor of `.0` is kept as 0.
    pub fn parse(s: &str) -> Result<Level, String> {
        let (s, how) = HOW
            .iter()
            .find_map(|(how, word)| s.strip_suffix(word).map(|n| (n, *how)))
            .unwrap_or((s, How::Exact));
        let (major, minor) = s.split_once('.').unwrap_or((s, "0"));
        let n = |x: &str| {
            x.parse::<u32>()
                .map_err(|_| format!("`{s}` is not a level"))
        };
        Ok(Level {
            major: n(major)?,
            minor: n(minor)?,
            how,
        })
    }

    /// Whether it is above level `major`.
    pub fn above(self, major: u32) -> bool {
        (self.major, self.minor) > (major, 0)
    }

    /// Its number alone.
    pub fn number(self) -> String {
        Level {
            how: How::Exact,
            ..self
        }
        .to_string()
    }

    /// In words, for a doc: `37.2`, `34 or before`, `35, behind a flag there`.
    pub fn words(self) -> String {
        let n = self.number();
        match self.how {
            How::OrBefore => format!("{n} or before"),
            How::Exact => n,
            How::Flagged => format!("{n}, behind a flag there"),
        }
    }
}

impl core::fmt::Display for Level {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.minor == 0 {
            write!(f, "{}", self.major)?;
        } else {
            write!(f, "{}.{}", self.major, self.minor)?;
        }
        f.write_str(HOW.iter().find(|h| h.0 == self.how).map_or("", |h| h.1))
    }
}

/// A file the facts were taken from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// The level its text is of; none for a file written by hand, which is of every level.
    pub level: Option<Level>,
    /// Its name (`fb-37.2.txt`).
    pub name: String,
    /// Its size in bytes.
    pub bytes: u64,
    /// Its SHA-256, in lower case hex.
    pub sha256: String,
    /// Where it was fetched from, at its revision (a file written by hand: its place here).
    pub url: String,
}

/// A file that states the licence of a project the facts were taken from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Licence {
    /// Its SHA-256, in lower case hex.
    pub sha256: String,
    /// Its URL, of the same project and revision as the source's (or its place here).
    pub url: String,
    /// What it says, in words.
    pub says: String,
}

/// The facts: the files they came from, their licence, and the classes, by dotted name
/// (`android.view.WindowInsets.Type`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Model {
    /// The files, in the order they were read.
    pub sources: Vec<Source>,
    /// The files that state their licences.
    pub licences: Vec<Licence>,
    /// The classes.
    pub classes: BTreeMap<String, Class>,
}

/// The kind of a class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `class`.
    Class,
    /// `interface`.
    Interface,
    /// `enum`.
    Enum,
    /// `@interface`.
    Annotation,
}

/// The kind of a member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberKind {
    /// A constructor.
    Ctor,
    /// A method.
    Method,
    /// A field.
    Field,
}

/// A class: what its declaration says, its level, the members held, and the levels of members that
/// the text declares only above it and that were on it before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Class {
    /// Its binary name (`android/view/WindowInsets$Type`).
    pub binary: String,
    /// Its kind.
    pub kind: Kind,
    /// Its modifiers, in the text's order.
    pub modifiers: Vec<String>,
    /// Its type variables.
    pub tvars: Vec<TypeVar>,
    /// Its superclass, if the text names one.
    pub extends: Option<Type>,
    /// The interfaces it implements (or, an interface, extends).
    pub implements: Vec<Type>,
    /// Its level.
    pub since: Level,
    /// The members held, by key: `name(descriptor)` for a method and a constructor (`<init>`),
    /// the name for a field.
    pub members: BTreeMap<String, Member>,
    /// By key, a member the text declares above this class that is of another level on it.
    pub levels: BTreeMap<String, Level>,
}

/// A type variable and its bound (`java.lang.Object` where it has none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeVar {
    /// Its name.
    pub name: String,
    /// Its bound.
    pub bound: Type,
}

/// A member, as the text declares it, with its level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// Its kind.
    pub kind: MemberKind,
    /// Its name (a constructor's is its class's simple name).
    pub name: String,
    /// Its modifiers, in the text's order.
    pub modifiers: Vec<String>,
    /// Its annotations, as written, in order.
    pub annotations: Vec<String>,
    /// Its own type variables.
    pub tvars: Vec<TypeVar>,
    /// A method's result (void included) or a field's type; none for a constructor.
    pub returns: Option<Type>,
    /// Its parameters.
    pub params: Vec<Param>,
    /// The exceptions it declares.
    pub throws: Vec<Type>,
    /// A constant's value, as written.
    pub value: Option<String>,
    /// Its level, as seen on its class.
    pub since: Level,
}

/// A parameter: its annotations and type; the text gives no name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    /// Its annotations, as written.
    pub annotations: Vec<String>,
    /// Its type (an array for varargs).
    pub ty: Type,
    /// Whether it is written `...`.
    pub varargs: bool,
}

/// A type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    /// A primitive, or `void`.
    Base(Base),
    /// A class, by binary name, with its type arguments.
    Class {
        /// `android/os/OutcomeReceiver`.
        binary: String,
        /// Its arguments.
        args: Vec<Arg>,
    },
    /// A type variable.
    Var(String),
    /// An array of a type.
    Array(Box<Type>),
}

/// A primitive type, or `void`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    /// `boolean`, `Z`.
    Boolean,
    /// `byte`, `B`.
    Byte,
    /// `char`, `C`.
    Char,
    /// `short`, `S`.
    Short,
    /// `int`, `I`.
    Int,
    /// `long`, `J`.
    Long,
    /// `float`, `F`.
    Float,
    /// `double`, `D`.
    Double,
    /// `void`, `V`.
    Void,
}

/// A type argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arg {
    /// A type.
    Is(Type),
    /// `?`.
    Any,
    /// `? extends T`.
    Extends(Type),
    /// `? super T`.
    Super(Type),
}

/// Every primitive, with its Java name and descriptor letter.
pub const BASES: [(Base, &str, char); 9] = [
    (Base::Boolean, "boolean", 'Z'),
    (Base::Byte, "byte", 'B'),
    (Base::Char, "char", 'C'),
    (Base::Short, "short", 'S'),
    (Base::Int, "int", 'I'),
    (Base::Long, "long", 'J'),
    (Base::Float, "float", 'F'),
    (Base::Double, "double", 'D'),
    (Base::Void, "void", 'V'),
];

impl Base {
    /// Its name in Java (`int`).
    pub fn java(self) -> &'static str {
        BASES.iter().find(|b| b.0 == self).map_or("void", |b| b.1)
    }
}

/// The dotted name of a binary one: `android.view.WindowInsets.Type`.
pub fn dotted(binary: &str) -> String {
    binary.replace(['/', '$'], ".")
}

impl Type {
    /// The class `java.lang.Object`.
    pub fn object() -> Type {
        Type::Class {
            binary: "java/lang/Object".into(),
            args: Vec::new(),
        }
    }

    /// The type as the signature text spells it: a class of `java.lang` by its simple name,
    /// others dotted, arguments after `, `.
    pub fn java(&self) -> String {
        match self {
            Type::Base(b) => b.java().into(),
            Type::Var(n) => n.clone(),
            Type::Array(t) => format!("{}[]", t.java()),
            Type::Class { binary, args } => {
                let short = binary
                    .strip_prefix("java/lang/")
                    .filter(|s| !s.contains(['/', '$']));
                let name = short.map_or_else(|| dotted(binary), str::to_string);
                if args.is_empty() {
                    return name;
                }
                let args: Vec<String> = args.iter().map(Arg::java).collect();
                format!("{name}<{}>", args.join(", "))
            }
        }
    }

    /// The class's dotted name, through arrays; none for a primitive or a type variable.
    pub fn dotted(&self) -> Option<String> {
        match self {
            Type::Class { binary, .. } => Some(dotted(binary)),
            Type::Array(t) => t.dotted(),
            _ => None,
        }
    }

    /// The primitive it is, if it is one (`void` included).
    pub fn base(&self) -> Option<Base> {
        match self {
            Type::Base(b) => Some(*b),
            _ => None,
        }
    }

    /// The element type and the number of dimensions (0 for no array).
    pub fn element(&self) -> (&Type, usize) {
        match self {
            Type::Array(t) => {
                let (e, n) = t.element();
                (e, n + 1)
            }
            t => (t, 0),
        }
    }

    /// Whether it is the type variable `name`.
    pub fn is_var(&self, name: &str) -> bool {
        matches!(self, Type::Var(n) if n == name)
    }
}

impl Arg {
    /// As the text spells it.
    pub fn java(&self) -> String {
        match self {
            Arg::Is(t) => t.java(),
            Arg::Any => "?".into(),
            Arg::Extends(t) => format!("? extends {}", t.java()),
            Arg::Super(t) => format!("? super {}", t.java()),
        }
    }
}

impl TypeVar {
    /// `T`, or `T extends android.os.Parcelable`.
    pub fn java(&self) -> String {
        if self.bound == Type::object() {
            self.name.clone()
        } else {
            format!("{} extends {}", self.name, self.bound.java())
        }
    }
}

/// `T, E extends Throwable` of type variables, as written between angle brackets.
pub fn tvars_java(tvars: &[TypeVar]) -> String {
    let t: Vec<String> = tvars.iter().map(TypeVar::java).collect();
    t.join(", ")
}

impl Param {
    /// The type as the text spells it, `...` for varargs.
    pub fn java(&self) -> String {
        match (&self.ty, self.varargs) {
            (Type::Array(e), true) => format!("{}...", e.java()),
            (t, _) => t.java(),
        }
    }

    /// The simple name of its type as the list writes it: `Bundle`, `Class`, `String[]`.
    pub fn simple(&self) -> String {
        simple(&self.java())
    }

    /// Whether an annotation of this simple name is on it.
    pub fn annotated(&self, name: &str) -> bool {
        self.annotations.iter().any(|a| annotation_name(a) == name)
    }
}

/// `Context` of `android.content.Context`, `Class` of `Class<T>`: a type's simple name, as the
/// list writes it, generics left out.
pub fn simple(written: &str) -> String {
    let base = written.split('<').next().unwrap_or(written);
    base.rsplit('.').next().unwrap_or(base).to_string()
}

/// `NonNull` of `@NonNull`, `FlaggedApi` of `@FlaggedApi("x")`, `Retention` of
/// `@java.lang.annotation.Retention(...)`.
pub fn annotation_name(annotation: &str) -> &str {
    let bare = annotation.trim_start_matches('@');
    let bare = bare.split('(').next().unwrap_or(bare);
    bare.rsplit('.').next().unwrap_or(bare)
}

impl Member {
    /// Whether `modifier` is among its modifiers.
    pub fn has(&self, modifier: &str) -> bool {
        self.modifiers.iter().any(|m| m == modifier)
    }

    /// Of an interface's member: a method each object has, with a body of its own or without.
    pub fn of_each(&self) -> bool {
        self.kind == MemberKind::Method && !self.has("static")
    }

    /// Whether an annotation of this simple name is on it.
    pub fn annotated(&self, name: &str) -> bool {
        self.annotations.iter().any(|a| annotation_name(a) == name)
    }
}

impl Class {
    /// Its package, dotted (`android.view`).
    pub fn package(&self) -> String {
        let (p, _) = self.binary.rsplit_once('/').unwrap_or(("", &self.binary));
        p.replace('/', ".")
    }

    /// Its name within the package, nested classes joined by `.` (`WindowInsets.Type`).
    pub fn name(&self) -> String {
        let (_, n) = self.binary.rsplit_once('/').unwrap_or(("", &self.binary));
        n.replace('$', ".")
    }

    /// Its dotted name.
    pub fn dotted(&self) -> String {
        dotted(&self.binary)
    }
}

/// Words for a class or member the model lacks: the list asks for more than was cut.
pub fn missing(what: &str) -> String {
    format!(
        "{what} is not in the model: cut it again with `oxidroid-bindgen model` from the full \
         inputs"
    )
}

impl Model {
    /// A class, by dotted name.
    pub fn class(&self, dotted: &str) -> Result<&Class, String> {
        self.classes
            .get(dotted)
            .ok_or_else(|| missing(&format!("`{dotted}`")))
    }

    /// The binary name of a class the model holds; of another, its dotted name with `/`.
    pub fn binary(&self, dotted: &str) -> String {
        self.classes
            .get(dotted)
            .map_or_else(|| dotted.replace('.', "/"), |c| c.binary.clone())
    }

    /// The superclasses of `dotted` held, nearest first, `java.lang.Object` left out.
    pub fn ancestors(&self, dotted: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = self.classes.get(dotted).and_then(|c| c.extends.as_ref());
        while let Some(d) = cur.and_then(Type::dotted) {
            cur = self.classes.get(&d).and_then(|c| c.extends.as_ref());
            out.push(d);
        }
        out
    }

    /// The interfaces an interface `dotted` extends, held, breadth first, each once; none for a
    /// class. Where the members of an interface Rust calls may be declared (`List.size` is
    /// `Collection`'s): Java finds them on the interface itself.
    pub fn super_interfaces(&self, dotted: &str) -> Vec<String> {
        if self
            .classes
            .get(dotted)
            .is_none_or(|c| c.kind != Kind::Interface)
        {
            return Vec::new();
        }
        let mut seen = vec![dotted.to_string()];
        let mut next = 0;
        while next < seen.len() {
            let supers: Vec<String> = self
                .classes
                .get(&seen[next])
                .map(|c| c.implements.iter().filter_map(Type::dotted).collect())
                .unwrap_or_default();
            next += 1;
            for d in supers {
                if self.classes.contains_key(&d) && !seen.contains(&d) {
                    seen.push(d);
                }
            }
        }
        seen.split_off(1)
    }

    /// The level of `key` said on `dotted` itself, if one is.
    pub fn own(&self, dotted: &str, key: &str) -> Option<Level> {
        let c = self.classes.get(dotted)?;
        match c.members.get(key) {
            Some(m) => Some(m.since),
            None => c.levels.get(key).copied(),
        }
    }

    /// The level of `key` as seen on `dotted`: said on `dotted`, then up its superclass and through
    /// its interfaces, the first found; else `dotted`'s own level.
    pub fn since_on(&self, dotted: &str, key: &str) -> Level {
        let mut seen = Vec::new();
        self.walk(dotted, key, &mut seen)
            .unwrap_or_else(|| self.classes.get(dotted).map_or(LEVEL_1, |c| c.since))
    }

    fn walk(&self, dotted: &str, key: &str, seen: &mut Vec<String>) -> Option<Level> {
        if seen.iter().any(|s| s == dotted) {
            return None;
        }
        seen.push(dotted.to_string());
        let c = self.classes.get(dotted)?;
        if let Some(m) = c.members.get(key) {
            return Some(m.since);
        }
        if let Some(l) = c.levels.get(key) {
            return Some(*l);
        }
        let parents = c.extends.iter().chain(&c.implements);
        parents
            .filter_map(Type::dotted)
            .find_map(|p| self.walk(&p, key, seen))
    }

    /// The member the list names on `dotted` or up its superclasses (a constructor, `new`, on
    /// `dotted` only), by name and, for a method, its parameters' types as the list writes them:
    /// the member, its key and the class that declares it.
    pub fn find(
        &self,
        dotted: &str,
        name: &str,
        params: Option<&[String]>,
    ) -> Result<(&Member, &str, String), String> {
        let up = if name == "new" {
            Vec::new()
        } else {
            let mut up = self.ancestors(dotted);
            up.extend(self.super_interfaces(dotted));
            up
        };
        for c in std::iter::once(dotted.to_string()).chain(up) {
            let Some(decl) = self.classes.get(&c) else {
                continue;
            };
            let hit = decl.members.iter().find(|(_, m)| match params {
                None => m.kind == MemberKind::Field && m.name == name,
                Some(ps) => {
                    let named = if name == "new" {
                        m.kind == MemberKind::Ctor
                    } else {
                        m.kind == MemberKind::Method && m.name == name
                    };
                    named
                        && m.params.len() == ps.len()
                        && m.params
                            .iter()
                            .zip(ps)
                            .all(|(p, t)| p.simple() == simple(t))
                }
            });
            if let Some((key, m)) = hit {
                return Ok((m, key.as_str(), c));
            }
        }
        Err(missing(&format!("`{dotted}.{name}`")))
    }
}

/// Of the declarations of one method on an interface and on those it extends, the ones that count, as
/// Java has it: those with no other on an interface that extends theirs. If one of them is abstract,
/// who implements the interface has to give the method; if none is, a default method answers it.
/// `extends(a, b)` says whether `a` extends `b`, however far up.
pub fn nearest<T>(
    declared: Vec<(String, T)>,
    extends: impl Fn(&str, &str) -> bool,
) -> Vec<(String, T)> {
    let names: Vec<String> = declared.iter().map(|(d, _)| d.clone()).collect();
    declared
        .into_iter()
        .filter(|(d, _)| !names.iter().any(|n| extends(n, d)))
        .collect()
}

/// A method of an interface that whoever implements it has from `Object`, though the interface
/// declares it (`Comparator.equals`).
pub fn objects(name: &str, params: &[String]) -> bool {
    match params {
        [] => name == "hashCode" || name == "toString",
        [one] => name == "equals" && one == "Object",
        _ => false,
    }
}

/// The JNI descriptor of `ty`, type variables erased to their bounds: those of `scope`, the first
/// of a name found (a member's own before its class's, which it shadows).
pub fn descriptor(ty: &Type, scope: &[&TypeVar]) -> Result<String, String> {
    descriptor_in(ty, scope, 0)
}

fn descriptor_in(ty: &Type, scope: &[&TypeVar], depth: usize) -> Result<String, String> {
    if depth > scope.len() {
        return Err("a type variable bounded by itself".into());
    }
    Ok(match ty {
        Type::Base(b) => BASES
            .iter()
            .find(|x| x.0 == *b)
            .map_or('V', |x| x.2)
            .to_string(),
        Type::Class { binary, .. } => format!("L{binary};"),
        Type::Array(t) => format!("[{}", descriptor_in(t, scope, depth)?),
        Type::Var(n) => {
            let v = scope
                .iter()
                .find(|v| v.name == *n)
                .ok_or_else(|| format!("the type variable `{n}` is not in scope"))?;
            descriptor_in(&v.bound, scope, depth + 1)?
        }
    })
}

/// A member's key on a class with type variables `class_tvars`: `name(descriptor)`, `<init>` for
/// a constructor, a field's name.
pub fn key(m: &Member, class_tvars: &[TypeVar]) -> Result<String, String> {
    if m.kind == MemberKind::Field {
        return Ok(m.name.clone());
    }
    let scope: Vec<&TypeVar> = m.tvars.iter().chain(class_tvars).collect();
    let mut args = String::new();
    for p in &m.params {
        args.push_str(&descriptor(&p.ty, &scope)?);
    }
    let ret = match &m.returns {
        Some(t) if m.kind == MemberKind::Method => descriptor(t, &scope)?,
        _ => "V".into(),
    };
    let name = if m.kind == MemberKind::Ctor {
        "<init>"
    } else {
        &m.name
    };
    Ok(format!("{name}({args}){ret}"))
}
