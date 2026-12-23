//! Metalava's signature text (`current.txt`, formats 2.0 and 6.0): the packages, their classes
//! and every public and protected member, one declaration a line.
//!
//! ```text
//! package android.os {
//!   public final class Looper {
//!     method @Nullable public static android.os.Looper myLooper();
//!     field public static final int X = 1; // 0x1
//!   }
//! }
//! ```
//!
//! The parser keeps what a binding is written from: kinds, modifiers, annotations, generics,
//! types as the text spells them, parameters, `throws`, constant values. It reads no comment, and
//! refuses a line it does not understand, naming it.

use std::collections::BTreeMap;

use crate::model::annotation_name;

/// The classes of one or more signature files, by dotted name (`android.os.Looper`,
/// `android.view.WindowInsets.Type`).
#[derive(Debug, Default)]
pub struct Api {
    /// Every class, by its dotted name.
    pub classes: BTreeMap<String, ClassDecl>,
}

/// What a class line says, and its members in the text's order.
#[derive(Debug, Clone)]
pub struct ClassDecl {
    /// The package (`android.os`).
    pub package: String,
    /// The name within the package, nested classes joined by `.` (`WindowInsets.Type`).
    pub name: String,
    /// `class`, `interface`, `enum` or `@interface`.
    pub kind: Kind,
    /// Whether it is behind a flag (`@FlaggedApi`).
    pub flagged: bool,
    /// `public`, `abstract`, `final`, `static`, ... in the text's order.
    pub modifiers: Vec<String>,
    /// The type parameters, as written without the angle brackets (`R, E extends Throwable`).
    pub type_params: Option<String>,
    /// The superclass, as written (`android.content.ContextWrapper`), for a class; none for
    /// `java.lang.Object` and for an interface.
    pub extends: Option<String>,
    /// The interfaces it implements (a class) or extends (an interface), as written.
    pub implements: Vec<String>,
    /// Its members, in the text's order.
    pub members: Vec<Member>,
}

/// The kind of a class line.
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

/// One member line.
#[derive(Debug, Clone)]
pub struct Member {
    /// `ctor`, `method`, `field`, `enum_constant` or `property`.
    pub kind: MemberKind,
    /// The annotations, as written, in order.
    pub annotations: Vec<String>,
    /// The modifiers, in the text's order.
    pub modifiers: Vec<String>,
    /// The method's own type parameters, without angle brackets (`T`).
    pub type_params: Option<String>,
    /// The result's type (methods), the field's type, or none (constructors).
    pub ty: Option<String>,
    /// The name (for a constructor, the class's simple name).
    pub name: String,
    /// The parameters (methods and constructors).
    pub params: Vec<Param>,
    /// The exceptions declared, as written.
    pub throws: Vec<String>,
    /// A constant's value as written (`"activity"`, `1`), for a field with one.
    pub value: Option<String>,
}

/// The kind of a member line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberKind {
    /// `ctor`.
    Ctor,
    /// `method`.
    Method,
    /// `field`.
    Field,
    /// `enum_constant`.
    EnumConstant,
    /// `property`.
    Property,
}

/// A parameter: annotations and a type (the text gives no name).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    /// The annotations, as written.
    pub annotations: Vec<String>,
    /// The type, as written (`android.os.OutcomeReceiver<Void, Throwable>`, `int...`).
    pub ty: String,
}

impl ClassDecl {
    /// `package.Name`.
    pub fn dotted(&self) -> String {
        format!("{}.{}", self.package, self.name)
    }
}

/// One token of a line.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    /// A word: a name or a type, generics and array marks included (`Class<? extends T>`,
    /// `int...`), or a method's type parameters (`<T>`).
    Word(String),
    /// An annotation with its arguments (`@FlaggedApi("x")`).
    Annotation(String),
    /// A string or character literal, quotes included.
    Literal(String),
    /// One of `( ) , ; = {` and `}`.
    Punct(char),
}

/// The tokens of `line`, up to a `//` comment.
fn tokens(line: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        if c.is_whitespace() {
            i += 1;
        } else if c == '/' && chars.get(i + 1) == Some(&'/') {
            break;
        } else if c == '=' {
            // A constant's value: everything to the last `;`, as written (`(0.0f/0.0f)`, `"a;b"`).
            out.push(Token::Punct(c));
            let rest: String = chars[i + 1..].iter().collect();
            let end = rest.rfind(';').ok_or("a value with no `;`")?;
            out.push(Token::Literal(rest[..end].trim().to_string()));
            out.push(Token::Punct(';'));
            break;
        } else if "(),;{}".contains(c) {
            out.push(Token::Punct(c));
            i += 1;
        } else if c == '"' || c == '\'' {
            let start = i;
            i = literal_end(&chars, i)?;
            out.push(Token::Literal(chars[start..i].iter().collect()));
        } else if c == '@' {
            let start = i;
            i += 1;
            while chars
                .get(i)
                .is_some_and(|c| c.is_alphanumeric() || "_.$".contains(*c))
            {
                i += 1;
            }
            // `@interface` is a kind, not an annotation.
            let word: String = chars[start..i].iter().collect();
            if word == "@interface" {
                out.push(Token::Word(word));
                continue;
            }
            if chars.get(i) == Some(&'(') {
                i = balanced_end(&chars, i, '(', ')')?;
            }
            out.push(Token::Annotation(chars[start..i].iter().collect()));
        } else {
            let start = i;
            while let Some(&c) = chars.get(i) {
                if c == '<' {
                    i = balanced_end(&chars, i, '<', '>')?;
                } else if c.is_alphanumeric() || "_.$[]?".contains(c) {
                    i += 1;
                } else {
                    break;
                }
            }
            if i == start {
                return Err(format!("an unexpected `{c}`"));
            }
            out.push(Token::Word(chars[start..i].iter().collect()));
        }
    }
    Ok(out)
}

/// The index after the literal that opens at `start`.
fn literal_end(chars: &[char], start: usize) -> Result<usize, String> {
    let quote = chars[start];
    let mut i = start + 1;
    while let Some(&c) = chars.get(i) {
        if c == '\\' {
            i += 2;
        } else if c == quote {
            return Ok(i + 1);
        } else {
            i += 1;
        }
    }
    Err("a literal not closed".into())
}

/// The index after the bracket that closes the one at `start`, literals skipped.
fn balanced_end(chars: &[char], start: usize, open: char, close: char) -> Result<usize, String> {
    let mut depth = 0usize;
    let mut i = start;
    while let Some(&c) = chars.get(i) {
        if c == '"' || c == '\'' {
            i = literal_end(chars, i)?;
            continue;
        }
        if c == open {
            depth += 1;
        } else if c == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Ok(i + 1);
            }
        }
        i += 1;
    }
    Err(format!("a `{open}` not closed"))
}

const MODIFIERS: [&str; 12] = [
    "public",
    "protected",
    "private",
    "static",
    "final",
    "abstract",
    "default",
    "synchronized",
    "native",
    "transient",
    "volatile",
    "sealed",
];

/// Reads the classes of `text` into `api`; a class already there is kept (the first file wins).
pub fn parse(text: &str, api: &mut Api) -> Result<(), String> {
    let mut package: Option<String> = None;
    let mut class: Option<ClassDecl> = None;
    for (n, line) in text.lines().enumerate() {
        let at = |why: String| format!("line {}: {why}: {}", n + 1, line.trim());
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        let toks = tokens(trimmed).map_err(at)?;
        match toks.first() {
            Some(Token::Word(w)) if w == "package" => {
                let Some(Token::Word(name)) = toks.get(1) else {
                    return Err(at("a package with no name".into()));
                };
                package = Some(name.clone());
            }
            Some(Token::Punct('}')) => {
                if let Some(c) = class.take() {
                    api.classes.entry(c.dotted()).or_insert(c);
                } else if package.take().is_none() {
                    return Err(at("a `}` that closes nothing".into()));
                }
            }
            Some(Token::Word(w))
                if ["ctor", "method", "field", "enum_constant", "property"]
                    .contains(&w.as_str()) =>
            {
                let Some(c) = class.as_mut() else {
                    return Err(at("a member outside a class".into()));
                };
                c.members.push(member(&toks).map_err(at)?);
            }
            _ => {
                let Some(p) = package.clone() else {
                    return Err(at("a class outside a package".into()));
                };
                if class.is_some() {
                    return Err(at("a class inside a class".into()));
                }
                class = Some(class_line(&p, &toks).map_err(at)?);
            }
        }
    }
    if class.is_some() || package.is_some() {
        return Err("the text ends inside a package or a class".into());
    }
    Ok(())
}

/// A class line's tokens, up to its `{`.
fn class_line(package: &str, toks: &[Token]) -> Result<ClassDecl, String> {
    let mut modifiers = Vec::new();
    let mut flagged = false;
    let mut it = toks.iter();
    let kind = loop {
        match it.next() {
            // A class's annotations (`@UiContext`) are not written in its documentation.
            Some(Token::Annotation(a)) => flagged |= annotation_name(a) == "FlaggedApi",
            Some(Token::Word(w)) if MODIFIERS.contains(&w.as_str()) => modifiers.push(w.clone()),
            Some(Token::Word(w)) => match w.as_str() {
                "class" => break Kind::Class,
                "interface" => break Kind::Interface,
                "enum" => break Kind::Enum,
                "@interface" => break Kind::Annotation,
                _ => return Err(format!("`{w}` where a kind was expected")),
            },
            _ => return Err("no kind".into()),
        }
    };
    let Some(Token::Word(full)) = it.next() else {
        return Err("a class with no name".into());
    };
    let (name, type_params) = split_generics(full);
    let mut extends = None;
    let mut implements = Vec::new();
    let mut list: Option<&str> = None;
    for t in it {
        match t {
            Token::Word(w) if w == "extends" || w == "implements" => list = Some(w),
            Token::Word(w) => match list {
                Some("extends") if kind == Kind::Interface => implements.push(w.clone()),
                Some("extends") => extends = Some(w.clone()),
                Some(_) => implements.push(w.clone()),
                None => return Err(format!("`{w}` after the name")),
            },
            Token::Punct('{') => break,
            Token::Punct(',') => {}
            other => return Err(format!("{other:?} in a class line")),
        }
    }
    if extends.as_deref() == Some("java.lang.Object") {
        extends = None;
    }
    Ok(ClassDecl {
        package: package.into(),
        name,
        kind,
        flagged,
        modifiers,
        type_params,
        extends,
        implements,
        members: Vec::new(),
    })
}

/// `Name` and `R, E extends Throwable` of `Name<R, E extends Throwable>`.
pub fn split_generics(word: &str) -> (String, Option<String>) {
    match word.find('<') {
        Some(i) if word.ends_with('>') => (
            word[..i].to_string(),
            Some(word[i + 1..word.len() - 1].to_string()),
        ),
        _ => (word.to_string(), None),
    }
}

fn no_param() -> Param {
    Param {
        annotations: Vec::new(),
        ty: String::new(),
    }
}

/// A member line's tokens.
fn member(toks: &[Token]) -> Result<Member, String> {
    let Some(Token::Word(kind)) = toks.first() else {
        return Err("no member kind".into());
    };
    let kind = match kind.as_str() {
        "ctor" => MemberKind::Ctor,
        "method" => MemberKind::Method,
        "field" => MemberKind::Field,
        "enum_constant" => MemberKind::EnumConstant,
        _ => MemberKind::Property,
    };
    let mut annotations = Vec::new();
    let mut modifiers = Vec::new();
    let mut type_params = None;
    let mut words = Vec::new();
    let mut i = 1;
    while let Some(t) = toks.get(i) {
        match t {
            Token::Annotation(a) => annotations.push(a.clone()),
            Token::Word(w) if words.is_empty() && MODIFIERS.contains(&w.as_str()) => {
                modifiers.push(w.clone())
            }
            Token::Word(w) if words.is_empty() && w.starts_with('<') => {
                type_params = Some(w[1..w.len() - 1].to_string())
            }
            Token::Word(w) => words.push(w.clone()),
            Token::Punct(_) | Token::Literal(_) => break,
        }
        i += 1;
    }
    let (ty, name) = match (kind, words.as_slice()) {
        (MemberKind::Ctor, [name]) => (None, name.clone()),
        (_, [ty, name]) => (Some(ty.clone()), name.clone()),
        _ => return Err(format!("a declaration of {} words", words.len())),
    };
    let mut params = Vec::new();
    let mut throws = Vec::new();
    let mut value = None;
    match toks.get(i) {
        Some(Token::Punct('(')) => {
            i += 1;
            let mut current = no_param();
            loop {
                match toks.get(i) {
                    Some(Token::Annotation(a)) => current.annotations.push(a.clone()),
                    Some(Token::Word(w)) if current.ty.is_empty() => current.ty = w.clone(),
                    // A name (format 2.0 may give one): not kept.
                    Some(Token::Word(_)) => {}
                    Some(Token::Punct(',')) => {
                        params.push(std::mem::replace(&mut current, no_param()));
                    }
                    Some(Token::Punct(')')) => {
                        if !current.ty.is_empty() {
                            params.push(current);
                        }
                        break;
                    }
                    other => return Err(format!("{other:?} in a parameter list")),
                }
                i += 1;
            }
            i += 1;
            if let Some(Token::Word(w)) = toks.get(i)
                && w == "throws"
            {
                i += 1;
                while let Some(t) = toks.get(i) {
                    match t {
                        Token::Word(w) => throws.push(w.clone()),
                        Token::Punct(',') => {}
                        _ => break,
                    }
                    i += 1;
                }
            }
        }
        Some(Token::Punct('=')) => {
            let mut v = String::new();
            for t in toks.get(i + 1..).unwrap_or_default() {
                match t {
                    Token::Punct(';') => break,
                    Token::Word(w) | Token::Literal(w) | Token::Annotation(w) => v.push_str(w),
                    Token::Punct(p) => v.push(*p),
                }
            }
            value = Some(v);
        }
        _ => {}
    }
    Ok(Member {
        kind,
        annotations,
        modifiers,
        type_params,
        ty,
        name,
        params,
        throws,
        value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"// Signature format: 6.0
package android.os {

  public final class Looper {
    method @Nullable public static android.os.Looper myLooper();
    method public void dump(@NonNull android.util.Printer, @NonNull String);
  }

  public interface OutcomeReceiver<R, E extends Throwable> {
    method public default void onError(@NonNull E);
    method public void onResult(R);
  }

  @UiContext public class Activity extends android.view.ContextThemeWrapper implements android.content.ComponentCallbacks2 android.view.KeyEvent.Callback {
    method @FlaggedApi("a.b_c") public final <T> T getSystemService(@NonNull Class<? extends T>) throws java.io.IOException, SecurityException;
    field public static final int FULLSCREEN_MODE_REQUEST_ENTER = 1; // 0x1
    field public static final String ACTIVITY_SERVICE = "act;ivity";
    ctor public Activity();
  }

}
"#;

    fn parsed() -> Api {
        let mut api = Api::default();
        parse(TEXT, &mut api).unwrap();
        api
    }

    #[test]
    fn classes_and_their_lines() {
        let api = parsed();
        let looper = &api.classes["android.os.Looper"];
        assert_eq!(looper.kind, Kind::Class);
        assert_eq!(looper.modifiers, ["public", "final"]);
        let my = &looper.members[0];
        assert_eq!(my.annotations, ["@Nullable"]);
        assert_eq!(my.modifiers, ["public", "static"]);
        assert_eq!(my.ty.as_deref(), Some("android.os.Looper"));
        assert_eq!(my.name, "myLooper");
        assert!(my.params.is_empty());
        let dump = &looper.members[1];
        assert_eq!(dump.params.len(), 2);
        assert_eq!(dump.params[1].ty, "String");
        assert!(dump.params[1].annotations.iter().any(|a| a == "@NonNull"));
    }

    #[test]
    fn generics_bounds_and_interfaces() {
        let api = parsed();
        let r = &api.classes["android.os.OutcomeReceiver"];
        assert_eq!(r.kind, Kind::Interface);
        assert_eq!(r.type_params.as_deref(), Some("R, E extends Throwable"));
        assert!(r.members[0].modifiers.iter().any(|m| m == "default"));
        let a = &api.classes["android.os.Activity"];
        assert_eq!(
            a.extends.as_deref(),
            Some("android.view.ContextThemeWrapper")
        );
        assert_eq!(a.implements.len(), 2);
        let m = &a.members[0];
        assert_eq!(m.type_params.as_deref(), Some("T"));
        assert_eq!(m.params[0].ty, "Class<? extends T>");
        assert_eq!(m.throws, ["java.io.IOException", "SecurityException"]);
        assert!(m.annotations.iter().any(|a| a.starts_with("@FlaggedApi")));
    }

    #[test]
    fn constants_keep_their_values() {
        let api = parsed();
        let a = &api.classes["android.os.Activity"];
        assert_eq!(a.members[1].value.as_deref(), Some("1"));
        assert_eq!(a.members[2].value.as_deref(), Some("\"act;ivity\""));
        assert_eq!(a.members[3].kind, MemberKind::Ctor);
        assert_eq!(a.members[3].name, "Activity");
    }

    #[test]
    fn a_line_not_understood_is_refused_by_number() {
        let mut api = Api::default();
        let err = parse(
            "package a {\n  public class B {\n    method public void ;\n",
            &mut api,
        );
        assert!(err.unwrap_err().starts_with("line 3:"));
    }
}
