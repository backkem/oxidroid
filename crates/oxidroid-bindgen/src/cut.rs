//! The model cut from the sources for a list: the classes the list binds and names, those that
//! declare what it binds, those its bound members' types name, the ones `oxidroid_jni` binds by hand, and
//! all their superclasses and interfaces; of their members, those the list binds; each one's level
//! as the texts of the levels show it ([`crate::levels`]), and where a class had, at another level,
//! a member that the newest text lists only above it. Types are read here from the text's spelling,
//! once; what the model cannot say as the text says it is refused in words.

use std::collections::{BTreeMap, BTreeSet};

use crate::levels::Texts;
use crate::list::{List, MemberEntry};
use crate::model::{
    self, Arg, BASES, Base, Class, Kind, Licence, Member, MemberKind, Model, Param, Source, Type,
    TypeVar, annotation_name,
};
use crate::signature::{self, Api, ClassDecl, split_generics};

/// The member of the text a list entry names, on `dotted` or up its superclasses: the member and
/// the class that declares it.
fn find<'a>(
    api: &'a Api,
    dotted: &str,
    e: &MemberEntry,
) -> Result<(&'a signature::Member, String), String> {
    let mut up = Vec::new();
    if e.name != "new" {
        let mut cur = api.classes.get(dotted).and_then(|c| c.extends.clone());
        while let Some(s) = cur {
            let d = dotted_of(&s);
            cur = api.classes.get(&d).and_then(|c| c.extends.clone());
            up.push(d);
        }
        // An interface's members may be declared by the interfaces it extends (`List.size` is
        // `Collection`'s).
        up.extend(super_interfaces(api, dotted));
    }
    for c in std::iter::once(dotted.to_string()).chain(up) {
        let Some(decl) = api.classes.get(&c) else {
            continue;
        };
        let hit = decl.members.iter().find(|m| match &e.params {
            None => m.kind == signature::MemberKind::Field && m.name == e.name,
            Some(ps) => {
                let named = if e.name == "new" {
                    m.kind == signature::MemberKind::Ctor
                } else {
                    m.kind == signature::MemberKind::Method && m.name == e.name
                };
                named
                    && m.params.len() == ps.len()
                    && m.params
                        .iter()
                        .zip(ps)
                        .all(|(p, (t, _))| model::simple(&p.ty) == model::simple(t))
            }
        });
        if let Some(m) = hit {
            return Ok((m, c));
        }
    }
    Err(format!("`{dotted}.{}` is not in the text", e.name))
}

/// The interfaces an interface `dotted` extends, breadth first, in the text's order, each once; none
/// for a class.
fn super_interfaces(api: &Api, dotted: &str) -> Vec<String> {
    let is = |d: &str| {
        let c = api.classes.get(d)?;
        (c.kind == signature::Kind::Interface).then_some(c)
    };
    let mut seen = vec![dotted.to_string()];
    let mut next = 0;
    while next < seen.len() {
        let supers = is(&seen[next]).map(|c| c.implements.clone());
        next += 1;
        for s in supers.unwrap_or_default() {
            let d = dotted_of(&s);
            if !seen.contains(&d) {
                seen.push(d);
            }
        }
    }
    seen.split_off(1)
}

/// What says which methods whoever implements the interface `dotted` has to give: of each method that
/// is abstract on it or on an interface it extends, the declarations that count. The emitter judges
/// them ([`crate::emit`]); a list that names each has them in the model already.
fn implemented<'a>(
    api: &'a Api,
    dotted: &str,
) -> Result<Vec<(String, &'a signature::Member)>, String> {
    let mut each: BTreeMap<_, Vec<(String, &signature::Member)>> = BTreeMap::new();
    for d in std::iter::once(dotted.to_string()).chain(super_interfaces(api, dotted)) {
        let Some(c) = api.classes.get(&d) else {
            return Err(format!(
                "`{dotted}` extends `{d}`, which is in no signature file: what it asks for is not known"
            ));
        };
        let of_each = |m: &&signature::Member| {
            m.kind == signature::MemberKind::Method && !m.modifiers.iter().any(|w| w == "static")
        };
        for m in c.members.iter().filter(of_each) {
            let params: Vec<String> = m.params.iter().map(|p| model::simple(&p.ty)).collect();
            if !model::objects(&m.name, &params) {
                let same = each.entry((m.name.as_str(), params)).or_default();
                same.push((d.clone(), m));
            }
        }
    }
    let default = |m: &signature::Member| m.modifiers.iter().any(|w| w == "default");
    let mut out = Vec::new();
    for declared in each.into_values() {
        if !declared.iter().all(|(_, m)| default(m)) {
            out.extend(model::nearest(declared, |a, b| {
                super_interfaces(api, a).iter().any(|s| s == b)
            }));
        }
    }
    Ok(out)
}

/// `java.lang.String` of `String`; a dotted name unchanged; generics and arrays left out.
pub fn dotted_of(ty: &str) -> String {
    let base = ty.split('<').next().unwrap_or(ty);
    let base = base.trim_end_matches("...").trim_end_matches("[]");
    if base.contains('.') {
        base.to_string()
    } else {
        format!("java.lang.{base}")
    }
}

/// Every class a type as written names, its arguments' included, dotted (`?`, bases and
/// variables give names no signature file has, and are dropped by the caller).
fn type_names(ty: &str) -> Vec<String> {
    ty.split(['<', '>', ',', ' ', '?', '&'])
        .map(|w| w.trim_end_matches("...").trim_end_matches("[]"))
        .filter(|w| !w.is_empty() && *w != "extends" && *w != "super")
        .map(dotted_of)
        .collect()
}

/// `a, b<c, d>` split at its top-level commas.
fn split_top(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// The text's spellings read as types, with the type variables in scope.
struct Reader<'a> {
    api: &'a Api,
}

impl Reader<'_> {
    /// A class no text has is known by its name alone, which does not say where a nested one's
    /// outer class ends: that is refused, not guessed.
    fn binary(&self, dotted: &str) -> Result<String, String> {
        if let Some(c) = self.api.classes.get(dotted) {
            return Ok(format!(
                "{}/{}",
                c.package.replace('.', "/"),
                c.name.replace('.', "$")
            ));
        }
        let (package, _) = dotted.rsplit_once('.').unwrap_or(("", dotted));
        if package.contains(|c: char| c.is_ascii_uppercase()) {
            return Err(format!(
                "`{dotted}` is a nested class in no signature file: give the file that declares it, \
                 or write it in data/java.txt"
            ));
        }
        Ok(dotted.replace('.', "/"))
    }

    fn ty(&self, written: &str, scope: &[String]) -> Result<Type, String> {
        let w = written.trim();
        if let Some(e) = w.strip_suffix("[]") {
            return Ok(Type::Array(Box::new(self.ty(e, scope)?)));
        }
        if let Some(b) = BASES.iter().find(|b| b.1 == w) {
            return Ok(Type::Base(b.0));
        }
        if scope.iter().any(|v| v == w) {
            return Ok(Type::Var(w.into()));
        }
        let (name, args) = split_generics(w);
        if name.contains(['<', '>', ' ', '?', '&']) {
            return Err(format!("`{written}`: the model cannot say this type"));
        }
        let args = match args {
            None => Vec::new(),
            Some(a) => split_top(&a)
                .iter()
                .map(|a| self.arg(a, scope))
                .collect::<Result<_, _>>()?,
        };
        Ok(Type::Class {
            binary: self.binary(&dotted_of(&name))?,
            args,
        })
    }

    fn arg(&self, a: &str, scope: &[String]) -> Result<Arg, String> {
        Ok(if a == "?" {
            Arg::Any
        } else if let Some(t) = a.strip_prefix("? extends ") {
            Arg::Extends(self.ty(t, scope)?)
        } else if let Some(t) = a.strip_prefix("? super ") {
            Arg::Super(self.ty(t, scope)?)
        } else {
            Arg::Is(self.ty(a, scope)?)
        })
    }

    /// `R, E extends Throwable`, each bound read with the variables before it and `outer`.
    fn tvars(&self, written: Option<&str>, outer: &[String]) -> Result<Vec<TypeVar>, String> {
        let Some(w) = written else {
            return Ok(Vec::new());
        };
        let parts = split_top(w);
        let names: Vec<String> = parts
            .iter()
            .map(|p| p.split(" extends ").next().unwrap_or(p).trim().to_string())
            .chain(outer.iter().cloned())
            .collect();
        let tv: Vec<TypeVar> = parts
            .iter()
            .map(|p| {
                Ok(TypeVar {
                    name: p.split(" extends ").next().unwrap_or(p).trim().into(),
                    bound: match p.split_once(" extends ") {
                        Some((_, b)) => self.ty(b, &names)?,
                        None => Type::object(),
                    },
                })
            })
            .collect::<Result<_, String>>()?;
        same(&model::tvars_java(&tv), w)?;
        Ok(tv)
    }
}

/// The model's spelling must be the text's, the documentation repeats it, but for how the formats
/// differ: format 2.0 writes `java.lang.Void,java.lang.Throwable` where 6.0 and the model write
/// `Void, Throwable`.
fn same(model: &str, text: &str) -> Result<(), String> {
    let plain = |s: &str| -> String {
        let mut out = String::new();
        let mut rest = s;
        while let Some(i) = rest.find("java.lang.") {
            let after = rest.get(i + "java.lang.".len()..).unwrap_or("");
            let at_start =
                i == 0 || !rest[..i].ends_with(|c: char| c.is_alphanumeric() || c == '.');
            out.push_str(&rest[..i]);
            if !(at_start && after.starts_with(|c: char| c.is_ascii_uppercase())) {
                out.push_str("java.lang.");
            }
            rest = after;
        }
        out.push_str(rest);
        out.chars().filter(|c| !c.is_whitespace()).collect()
    };
    if model == text || plain(model) == plain(text) {
        Ok(())
    } else {
        Err(format!(
            "the model would say `{model}` where the text says `{text}`"
        ))
    }
}

/// The model for `list`, from the texts of the levels, with the files' provenance and licences.
pub fn cut(
    texts: &Texts,
    list: &List,
    sources: Vec<Source>,
    licences: Vec<Licence>,
) -> Result<Model, String> {
    let api = texts.newest()?;
    let r = Reader { api };
    // What the list binds, by the class that declares it.
    let mut held: BTreeMap<String, Vec<&signature::Member>> = BTreeMap::new();
    let mut wanted: BTreeSet<String> = list.identities.iter().map(|i| i.name.clone()).collect();
    for entry in &list.classes {
        wanted.insert(entry.name.clone());
        wanted.extend(entry.identities.iter().map(|i| i.name.clone()));
        let mut found = Vec::new();
        for e in entry.members.iter().chain(entry.extend.iter().flatten()) {
            let (m, declared) = find(api, &entry.name, e)?;
            found.push((declared, m));
        }
        if entry.implement {
            found.extend(implemented(api, &entry.name)?);
        }
        for (declared, m) in found {
            wanted.insert(declared.clone());
            let ms = held.entry(declared).or_default();
            if !ms.iter().any(|x| std::ptr::eq(*x, m)) {
                ms.push(m);
            }
        }
    }
    // The classes `oxidroid_jni` binds by hand (rule 28 reads their interfaces), and every class a held
    // member names, where a signature file has it.
    let mut named: Vec<String> = crate::emit::RUNTIME
        .iter()
        .map(|(d, _)| d.to_string())
        .collect();
    for m in held.values().flatten() {
        let types = m
            .params
            .iter()
            .map(|p| p.ty.as_str())
            .chain(m.ty.as_deref())
            .chain(m.throws.iter().map(String::as_str));
        for t in types {
            named.extend(type_names(t));
        }
    }
    wanted.extend(named.into_iter().filter(|n| api.classes.contains_key(n)));
    // Their superclasses and interfaces, transitively.
    let mut todo: Vec<String> = wanted.iter().cloned().collect();
    while let Some(d) = todo.pop() {
        let Some(c) = api.classes.get(&d) else {
            return Err(format!("`{d}` is in no signature file"));
        };
        for x in c.extends.iter().chain(&c.implements) {
            let n = dotted_of(x);
            if api.classes.contains_key(&n) && wanted.insert(n.clone()) {
                todo.push(n);
            }
        }
    }
    let mut m = Model {
        sources,
        licences,
        classes: BTreeMap::new(),
    };
    for d in &wanted {
        let decl = &api.classes[d];
        let c = class(&r, texts, decl, held.get(d).map_or(&[][..], Vec::as_slice))
            .map_err(|e| format!("`{d}`: {e}"))?;
        m.classes.insert(d.clone(), c);
    }
    add_levels(&mut m, texts)?;
    Ok(m)
}

fn class(
    r: &Reader,
    texts: &Texts,
    decl: &ClassDecl,
    held: &[&signature::Member],
) -> Result<Class, String> {
    let dotted = decl.dotted();
    let tvars = r.tvars(decl.type_params.as_deref(), &[])?;
    let scope: Vec<String> = tvars.iter().map(|v| v.name.clone()).collect();
    let mut c = Class {
        binary: r.binary(&dotted)?,
        kind: match decl.kind {
            signature::Kind::Class => Kind::Class,
            signature::Kind::Interface => Kind::Interface,
            signature::Kind::Enum => Kind::Enum,
            signature::Kind::Annotation => Kind::Annotation,
        },
        modifiers: decl.modifiers.clone(),
        extends: decl
            .extends
            .as_deref()
            .map(|t| r.ty(t, &scope))
            .transpose()?,
        implements: decl
            .implements
            .iter()
            .map(|t| r.ty(t, &scope))
            .collect::<Result<_, _>>()?,
        since: texts.class(&dotted)?,
        tvars,
        members: BTreeMap::new(),
        levels: BTreeMap::new(),
    };
    for sm in held {
        let mut mem = member(r, sm, &c.tvars)?;
        let key = model::key(&mem, &c.tvars)?;
        mem.since = texts
            .member(&dotted, &key)?
            .ok_or_else(|| format!("`{key}` is in no level's text"))?;
        c.members.insert(key, mem);
    }
    Ok(c)
}

/// Whether `decl` of `api` declares `key` itself, and whether behind a flag.
pub fn declares(api: &Api, decl: &ClassDecl, key: &str) -> Result<Option<bool>, String> {
    let r = Reader { api };
    let (name, ctor) = match key.split_once('(') {
        Some(("<init>", _)) => ("", true),
        Some((n, _)) => (n, false),
        None => (key, false),
    };
    let tvars = r.tvars(decl.type_params.as_deref(), &[])?;
    for sm in &decl.members {
        let named = if ctor {
            sm.kind == signature::MemberKind::Ctor
        } else {
            sm.name == name && sm.kind != signature::MemberKind::Ctor
        };
        if named && model::key(&member(&r, sm, &tvars)?, &tvars)? == key {
            let flagged = |a: &String| annotation_name(a) == "FlaggedApi";
            return Ok(Some(sm.annotations.iter().any(flagged)));
        }
    }
    Ok(None)
}

/// A member of the text as the model says it, on a class with type variables `class_tvars`; its
/// level is the caller's to find.
fn member(r: &Reader, sm: &signature::Member, class_tvars: &[TypeVar]) -> Result<Member, String> {
    let scope: Vec<String> = class_tvars.iter().map(|v| v.name.clone()).collect();
    let tvars = r.tvars(sm.type_params.as_deref(), &scope)?;
    let inner: Vec<String> = scope
        .iter()
        .cloned()
        .chain(tvars.iter().map(|v| v.name.clone()))
        .collect();
    let kind = match sm.kind {
        signature::MemberKind::Ctor => MemberKind::Ctor,
        signature::MemberKind::Field => MemberKind::Field,
        _ => MemberKind::Method,
    };
    let params = sm
        .params
        .iter()
        .map(|p| {
            let (w, varargs) = match p.ty.strip_suffix("...") {
                Some(e) => (format!("{e}[]"), true),
                None => (p.ty.clone(), false),
            };
            let param = Param {
                annotations: p.annotations.clone(),
                ty: r.ty(&w, &inner)?,
                varargs,
            };
            same(&param.java(), &p.ty)?;
            Ok(param)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let returns = match (kind, &sm.ty) {
        (MemberKind::Ctor, _) => None,
        (_, Some(t)) => {
            let ty = r.ty(t, &inner)?;
            same(&ty.java(), t)?;
            Some(ty)
        }
        (_, None) => Some(Type::Base(Base::Void)),
    };
    let throws = sm
        .throws
        .iter()
        .map(|t| {
            let ty = r.ty(t, &inner)?;
            same(&ty.dotted().unwrap_or_default(), t)?;
            Ok(ty)
        })
        .collect::<Result<_, String>>()?;
    Ok(Member {
        kind,
        name: sm.name.clone(),
        modifiers: sm.modifiers.clone(),
        annotations: sm.annotations.clone(),
        tvars,
        returns,
        params,
        throws,
        value: sm.value.clone(),
        since: model::LEVEL_1,
    })
}

/// The classes above `dotted` in the model, transitively, `dotted` left out.
fn above(m: &Model, dotted: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut todo = vec![dotted.to_string()];
    while let Some(d) = todo.pop() {
        let Some(c) = m.classes.get(&d) else { continue };
        for p in c
            .extends
            .iter()
            .chain(&c.implements)
            .filter_map(Type::dotted)
        {
            if out.insert(p.clone()) {
                todo.push(p);
            }
        }
    }
    out
}

/// The keys held above each class, and the keys it holds.
fn keys_seen(m: &Model, dotted: &str) -> BTreeSet<String> {
    let mut keys: BTreeSet<String> = BTreeSet::new();
    for a in above(m, dotted)
        .iter()
        .chain(std::iter::once(&dotted.to_string()))
    {
        if let Some(c) = m.classes.get(a) {
            keys.extend(c.members.keys().cloned());
        }
    }
    keys
}

/// Where a class had, at another level than the walk up the model gives, a member the model holds
/// only above it: said on the class. The classes above first, so that what they say is walked.
fn add_levels(m: &mut Model, texts: &Texts) -> Result<(), String> {
    let mut order: Vec<(usize, String)> = m
        .classes
        .keys()
        .map(|d| (above(m, d).len(), d.clone()))
        .collect();
    order.sort();
    for (_, d) in order {
        for k in keys_seen(m, &d) {
            // A constructor is its own class's; a member of the class says its level itself.
            if k.starts_with("<init>") || m.own(&d, &k).is_some() {
                continue;
            }
            if let Some(l) = texts.member(&d, &k)?
                && l != m.since_on(&d, &k)
                && let Some(c) = m.classes.get_mut(&d)
            {
                c.levels.insert(k, l);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::same;

    /// Format 2.0's spelling of a type is the model's, `java.lang.` and a comma's space aside;
    /// any other difference is refused.
    #[test]
    fn a_spelling_of_format_2_0_is_the_same_type() {
        for (model, text) in [
            (
                "android.os.OutcomeReceiver<Void, Throwable>",
                "android.os.OutcomeReceiver<java.lang.Void,java.lang.Throwable>",
            ),
            ("R, E extends Throwable", "R, E extends java.lang.Throwable"),
            (
                "java.lang.annotation.Retention",
                "java.lang.annotation.Retention",
            ),
        ] {
            assert_eq!(same(model, text), Ok(()), "{text}");
        }
        for (model, text) in [
            ("Void", "Throwable"),
            ("Throwable", "java.lang.reflect.Throwable"),
            ("my.Foo", "my.java.lang.Foo"),
            ("List<String>", "List<java.lang.String[]>"),
        ] {
            assert!(same(model, text).is_err(), "{text}");
        }
    }
}
