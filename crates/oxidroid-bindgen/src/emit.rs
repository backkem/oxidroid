//! The bindings written from the model and the bind list: one Rust file per class bound, its
//! identities beside it, a module per package. Each rule cited is one of `RULES.md`, by its number. The files
//! are written unformatted where rustfmt decides the layout; comments are wrapped here.

use std::collections::{BTreeMap, BTreeSet};

use crate::list::{ClassEntry, List, MemberEntry};
use crate::model::{
    Base, Class as ClassDecl, How, Kind, LEVEL_1, Level, Member, MemberKind, Model, Param, Type,
    annotation_name, simple, tvars_java,
};
use crate::text::{and_list, comment, count_words, mangle, rust_name, snake};

/// What `oxidroid_jni` itself binds, by dotted name.
pub const RUNTIME: [(&str, &str); 4] = [
    ("java.lang.Class", "JClass"),
    ("java.lang.Object", "Object"),
    ("java.lang.String", "JString"),
    ("java.lang.Throwable", "Throwable"),
];

/// The names `oxidroid_jni` exports that a file may use, imported as used.
const RUNTIME_NAMES: [&str; 19] = [
    "Answer",
    "Answerer",
    "Class",
    "ClassCell",
    "Constructor",
    "Field",
    "Env",
    "Error",
    "Global",
    "Is",
    "JClass",
    "JString",
    "Level",
    "Local",
    "Method",
    "Object",
    "ObjectArray",
    "ByteArray",
    "Throwable",
];

/// Paths a file may use beside `oxidroid_jni`'s own names, imported as used: `(group, path, name)`.
const OTHER_NAMES: [(u8, &str, &str); 12] = [
    (0, "core::marker", "PhantomData"),
    (0, "core::ops", "Deref"),
    (0, "std::sync", "Arc"),
    (0, "std::sync", "Mutex"),
    (1, "oxidroid_jni::handle", "Forwarder"),
    (1, "oxidroid_jni::handle", "Forwarding"),
    (1, "oxidroid_jni::raw", "JNIEnv"),
    (1, "oxidroid_jni::raw", "jboolean"),
    (1, "oxidroid_jni::raw", "jint"),
    (1, "oxidroid_jni::raw", "jlong"),
    (1, "oxidroid_jni::raw", "jobject"),
    (1, "oxidroid_jni::sig", "Erased"),
];

/// The generator's view: the model, the list, and what is bound.
pub struct Gen<'a> {
    model: &'a Model,
    list: &'a List,
    /// Rust's name of every class bound or identified, by dotted name.
    bound: BTreeMap<String, String>,
    /// Where each Rust name of the crate is: `(module path, file)`.
    homes: BTreeMap<String, (String, String)>,
}

/// A method as written: its declaration, where it is called through, its names and level.
struct Bind<'m> {
    m: &'m Member,
    /// Its key in the model (`name(descriptor)`).
    key: String,
    /// Rust's names of its parameters.
    names: Vec<String>,
    /// The parameters' names as the list gives them (Java's case).
    java_names: Vec<String>,
    /// Its Rust name (overloads resolved).
    rust: String,
    /// The type it is called through (`Context`, or `Self` for a generic class).
    call_as: String,
    /// Its level, and its class's.
    level: Level,
    class_level: Level,
    /// The list's words.
    note: Option<String>,
    /// The list's `keeps-name`.
    keeps_name: bool,
    /// For an override emitted on its own class (rule 24): the class and level of the one it
    /// overrides.
    beside: Option<(String, Level)>,
    /// The type variables in scope: `(name, erasure's Rust name, erasure's dotted name)`.
    tvars: Vec<(String, String, String)>,
    /// Whether its class is an interface (`public` and `abstract` are not written).
    in_interface: bool,
    /// The dotted name of the class it is emitted on (`android.os.Bundle`).
    owner: String,
    /// How far up the class that declares it is: 0 for the class it is emitted on, 1 for its
    /// superclass (an unbound ancestor's member, rule 20).
    depth: usize,
}

impl<'a> Gen<'a> {
    /// The generator over the model; refuses a list that names what the model has not.
    pub fn new(model: &'a Model, list: &'a List) -> Result<Gen<'a>, String> {
        // Below the oldest text nothing is known of a level: a guard could not be written.
        if let Some(floor) = model.sources.iter().filter_map(|s| s.level).min()
            && floor.above(list.min_sdk)
        {
            return Err(format!(
                "`min-sdk {}` is below the model's oldest text, level {}'s, which cannot say what a \
                 device before it lacks: give one of {} (inputs.txt)",
                list.min_sdk,
                floor.number(),
                list.min_sdk
            ));
        }
        let mut g = Gen {
            model,
            list,
            bound: BTreeMap::new(),
            homes: BTreeMap::new(),
        };
        for (d, r) in RUNTIME {
            g.bound.insert(d.into(), r.into());
        }
        for id in &list.identities {
            let c = g.class(&id.name)?;
            let rust = rust_type_name(&c.name());
            let (module, file) = package_file(&c.package());
            g.bound.insert(id.name.clone(), rust.clone());
            g.homes.insert(rust, (module, file));
        }
        for entry in &list.classes {
            let c = g.class(&entry.name)?;
            let rust = rust_type_name(&c.name());
            let (module, file) = class_file(&c.package(), &rust);
            g.bound.insert(entry.name.clone(), rust.clone());
            g.homes.insert(rust.clone(), (module.clone(), file.clone()));
            for id in &entry.identities {
                let ic = g.class(&id.name)?;
                let r = rust_type_name(&ic.name());
                g.bound.insert(id.name.clone(), r.clone());
                g.homes.insert(r, (module.clone(), file.clone()));
            }
            if entry.extend.is_some() || entry.implement {
                for name in [format!("{rust}Rust"), format!("{rust}Impl")] {
                    g.homes.insert(name, (module.clone(), file.clone()));
                }
            }
            if entry.answers {
                for name in ["Once", "Outcome"] {
                    g.homes.insert(name.into(), (module.clone(), file.clone()));
                }
            }
        }
        Ok(g)
    }

    fn class(&self, dotted: &str) -> Result<&'a ClassDecl, String> {
        self.model.class(dotted)
    }

    /// `android/view/WindowInsets$Type` of `android.view.WindowInsets.Type`.
    fn binary(&self, dotted: &str) -> String {
        self.model.binary(dotted)
    }

    /// The level of a class (1 if the model has it not).
    fn class_level(&self, dotted: &str) -> Level {
        self.model.classes.get(dotted).map_or(LEVEL_1, |c| c.since)
    }

    /// The superclasses of `dotted`, nearest first, `java.lang.Object` left out.
    fn ancestors(&self, dotted: &str) -> Vec<String> {
        self.model.ancestors(dotted)
    }

    /// The member a list entry names, on `dotted` or up its ancestors (a constructor on `dotted`
    /// only): the member, its key and the class that declares it.
    fn find(&self, dotted: &str, e: &MemberEntry) -> Result<(&'a Member, String, String), String> {
        let types: Option<Vec<String>> = e
            .params
            .as_ref()
            .map(|ps| ps.iter().map(|(t, _)| t.clone()).collect());
        let (m, key, declared) = self.model.find(dotted, &e.name, types.as_deref())?;
        Ok((m, key.to_string(), declared))
    }

    /// The level of the member of key `key` as seen on `class`.
    fn member_level(&self, class: &str, key: &str) -> Level {
        self.model.since_on(class, key)
    }

    fn guarded(&self, level: Level) -> bool {
        level.above(self.list.min_sdk)
    }

    /// `, added in API level 35`, for a doc.
    fn added(level: Level) -> String {
        format!(", added in API level {}", level.words())
    }

    /// Type variables as the emitter uses them: `(name, erasure's Rust name, erasure's dotted
    /// name)`.
    /// A bound the list does not bind is refused: its erasure is what Java's descriptors say, so
    /// `Object` in its place would ask for a method that is not there (rule 32).
    fn erasures(
        &self,
        tvars: &[crate::model::TypeVar],
    ) -> Result<Vec<(String, String, String)>, String> {
        tvars
            .iter()
            .map(|v| {
                let bound = v
                    .bound
                    .dotted()
                    .unwrap_or_else(|| "java.lang.Object".into());
                let rust = match self.bound.get(&bound) {
                    Some(r) => r.clone(),
                    None if bound == "java.lang.Object" => "Object".into(),
                    None => {
                        return Err(format!(
                            "`{}` is bounded by `{bound}`, which Java's descriptors erase it to: \
                             bind `{bound}` (`class` or `identity`)",
                            v.name
                        ));
                    }
                };
                Ok((v.name.clone(), rust, bound))
            })
            .collect()
    }

    /// The type variables of a class: `(name, erasure's Rust name, erasure's dotted name)`.
    fn tvars(&self, c: &ClassDecl) -> Result<Vec<(String, String, String)>, String> {
        self.erasures(&c.tvars)
    }

    /// `R: Class, E: Is<Throwable>` of a class's type variables.
    fn tvar_bounds(tvars: &[(String, String, String)]) -> String {
        tvars
            .iter()
            .map(|(n, r, _)| {
                if r == "Object" {
                    format!("{n}: Class")
                } else {
                    format!("{n}: Is<{r}>")
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Rust's type of a Java type: `i32`, `JString`, `OutcomeReceiver<Void, Throwable>`, `R`.
    fn rust_type(&self, ty: &Type, tvars: &[(String, String, String)]) -> Result<String, String> {
        let unbound = |t: &str| format!("`{t}` names a class with no bindings");
        match ty {
            Type::Base(_) => primitive(ty)
                .map(str::to_string)
                .ok_or_else(|| unbound(&ty.java())),
            Type::Var(n) if tvars.iter().any(|t| t.0 == *n) => Ok(n.clone()),
            Type::Var(n) => Err(unbound(n)),
            // Rule 34: `byte[]` is oxidroid_jni's `ByteArray`, an object like any other.
            Type::Array(e) if matches!(**e, Type::Base(Base::Byte)) => Ok("ByteArray".into()),
            Type::Array(e) => self.rust_type(e, tvars),
            Type::Class { args, .. } => {
                let dotted = ty.dotted().unwrap_or_default();
                let name = self.bound.get(&dotted).ok_or_else(|| unbound(&ty.java()))?;
                // `Class<?>`, `Class<? extends X>`: oxidroid_jni's `JClass` takes no type argument (a
                // `Class<T>` of a method's own `T` is given by Rust's type instead, rule 23).
                if name == "JClass" || args.is_empty() {
                    return Ok(name.clone());
                }
                let args = args
                    .iter()
                    .map(|a| match a {
                        crate::model::Arg::Is(t) => self.rust_type(t, tvars),
                        other => Err(unbound(&other.java())),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(format!("{name}<{}>", args.join(", ")))
            }
        }
    }

    /// A parameter's Rust type (rule 10).
    fn arg_type(&self, p: &Param, tvars: &[(String, String, String)]) -> Result<String, String> {
        let (elem, dims) = p.ty.element();
        if dims > 0 && !is_byte_array(&p.ty) {
            return self.array_arg(p, elem, dims, tvars).map(|(ty, _)| ty);
        }
        let t = self.rust_type(&p.ty, tvars)?;
        if primitive(&p.ty).is_some() {
            Ok(t)
        } else if p.annotated("NonNull") && !tvars.iter().any(|v| p.ty.is_var(&v.0)) {
            Ok(format!("&{t}"))
        } else {
            Ok(format!("Option<&{t}>"))
        }
    }

    /// Rule 25: a parameter that is an array of objects is a slice of references in Rust, made
    /// into Java's array for the call (`ObjectArray`). Its Rust type, and its element's.
    fn array_arg(
        &self,
        p: &Param,
        elem: &Type,
        dims: usize,
        tvars: &[(String, String, String)],
    ) -> Result<(String, String), String> {
        if dims > 1
            || p.varargs
            || primitive(elem).is_some()
            || tvars.iter().any(|t| elem.is_var(&t.0))
        {
            return Err(format!(
                "`{}`: of arrays, only a parameter of objects of one class, of one dimension, is bound yet",
                p.java()
            ));
        }
        let t = self.rust_type(elem, tvars)?;
        let ty = if p.annotated("NonNull") {
            format!("&[&{t}]")
        } else {
            format!("Option<&[&{t}]>")
        };
        Ok((ty, t))
    }

    /// A result's Rust type (rule 10).
    fn ret_type(&self, m: &Member, tvars: &[(String, String, String)]) -> Result<String, String> {
        let ty = match &m.returns {
            None | Some(Type::Base(Base::Void)) => return Ok("()".into()),
            Some(t) => t,
        };
        // Rule 25 makes an array for a call. One that is answered has no type in oxidroid_jni to read it by.
        if ty.element().1 > 0 && !is_byte_array(ty) {
            return Err(format!(
                "`{}` answers `{}`, and an array but of bytes can only be given",
                m.name,
                ty.java()
            ));
        }
        let t = self.rust_type(ty, tvars)?;
        if primitive(ty).is_some() {
            Ok(t)
        } else if m.annotated("NonNull") {
            Ok(format!("Local<'l, {t}>"))
        } else {
            Ok(format!("Option<Local<'l, {t}>>"))
        }
    }

    /// Every file of the crate's bound part, by path under `src/`, unformatted.
    pub fn files(&self) -> Result<BTreeMap<String, String>, String> {
        let mut files = BTreeMap::new();
        // Exports per file: (file, (name, crate-only)).
        let mut exports: BTreeMap<String, Vec<(String, bool)>> = BTreeMap::new();
        for entry in &self.list.classes {
            let c = self.class(&entry.name)?;
            let rust = &self.bound[&entry.name];
            let (_, file) = &self.homes[rust];
            files.insert(file.clone(), self.class_file(entry, c)?);
            let mut ex = vec![(rust.clone(), false)];
            for id in &entry.identities {
                ex.push((self.bound[&id.name].clone(), false));
            }
            if entry.extend.is_some() || entry.implement {
                ex.push((format!("{rust}Rust"), false));
                ex.push((format!("{rust}Impl"), false));
            }
            if let Some(over) = &entry.extend {
                for o in over {
                    let (m, _, _) = self.find(&entry.name, o)?;
                    if m.annotated("CallSuper") {
                        ex.push((called_token(&m.name), false));
                    }
                }
            }
            if entry.answers {
                ex.push(("Outcome".into(), false));
                ex.push(("Once".into(), true));
            }
            exports.insert(file.clone(), ex);
        }
        let mut packages: BTreeSet<String> = BTreeSet::new();
        for entry in &self.list.classes {
            packages.insert(self.class(&entry.name)?.package());
        }
        let mut id_packages: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, id) in self.list.identities.iter().enumerate() {
            id_packages
                .entry(self.class(&id.name)?.package())
                .or_default()
                .push(i);
        }
        for (pkg, ids) in &id_packages {
            if packages.contains(pkg) {
                return Err(format!(
                    "identities of `{pkg}` go in a class's file: put them after its class"
                ));
            }
            let (_, file) = package_file(pkg);
            let mut items = Vec::new();
            for &i in ids {
                let id = &self.list.identities[i];
                items.push(self.frame(&id.name, id.note.as_deref(), None)?);
            }
            let doc = format!(
                "Java package `{pkg}`: the classes a bound member names that `oxidroid_jni` does not have. \
                 Each is a type identity only: no member of it is bound."
            );
            files.insert(file.clone(), self.assemble(&file, &doc, &items));
        }
        // A directory module per package with class files, and the modules above them.
        let mut dirs: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for pkg in packages.iter().chain(id_packages.keys()) {
            let parts: Vec<&str> = pkg.split('.').collect();
            for n in 1..parts.len() {
                dirs.entry(parts[..n].join("."))
                    .or_default()
                    .insert(parts[n].into());
            }
        }
        let dir_doc = |dir: &str| match dir {
            "android" => "Android's own packages.".to_string(),
            "java" => "Java's own packages, as far as the framework's bound members name them."
                .to_string(),
            other => format!("Java package `{other}`."),
        };
        let submodules = |children: &BTreeSet<String>| -> String {
            children
                .iter()
                .map(|ch| format!("pub mod {ch};\n"))
                .collect()
        };
        for (dir, children) in &dirs {
            // A package with classes of its own and packages under it is written below.
            if packages.contains(dir) {
                continue;
            }
            let mut s = comment(0, "//!", &dir_doc(dir));
            s.push('\n');
            s.push_str(&submodules(children));
            files.insert(format!("{}/mod.rs", dir.replace('.', "/")), s);
        }
        for pkg in &packages {
            let dir = pkg.replace('.', "/");
            let mut s = match dirs.get(pkg) {
                Some(children) => {
                    let doc = match pkg.as_str() {
                        "android" | "java" => format!(
                            "{}, and the classes of Java package `{pkg}`.",
                            dir_doc(pkg).trim_end_matches('.')
                        ),
                        _ => dir_doc(pkg),
                    };
                    let mut s = comment(0, "//!", &doc);
                    s.push('\n');
                    s.push_str(&submodules(children));
                    s.push('\n');
                    s
                }
                None => {
                    let mut s = comment(0, "//!", &format!("Java package `{pkg}`."));
                    s.push('\n');
                    s
                }
            };
            let mine: Vec<(&String, &Vec<(String, bool)>)> = exports
                .iter()
                .filter(|(f, _)| f.rsplit_once('/').map(|(d, _)| d) == Some(dir.as_str()))
                .collect();
            for (f, _) in &mine {
                let stem = file_stem(f);
                // The class `View` of the package `android.view`: its file keeps the class's name.
                if Some(stem) == pkg.rsplit('.').next() {
                    s.push_str(
                        "#[allow(clippy::module_inception, reason = \"the class of the package's \
                         own name\")]\n",
                    );
                }
                s.push_str(&format!("mod {stem};\n"));
            }
            s.push('\n');
            for (f, ex) in &mine {
                let stem = file_stem(f);
                for crate_only in [false, true] {
                    let names: Vec<&str> = ex
                        .iter()
                        .filter(|(_, c)| *c == crate_only)
                        .map(|(n, _)| n.as_str())
                        .collect();
                    if names.is_empty() {
                        continue;
                    }
                    let vis = if crate_only { "pub(crate)" } else { "pub" };
                    if names.len() == 1 {
                        s.push_str(&format!("{vis} use {stem}::{};\n", names[0]));
                    } else {
                        s.push_str(&format!("{vis} use {stem}::{{{}}};\n", names.join(", ")));
                    }
                }
            }
            files.insert(format!("{dir}/mod.rs"), s);
        }
        Ok(files)
    }

    /// The forwarders as a list, for whoever writes their classes into an app: each with the methods it takes over
    /// (rules 15, 16, 21 and 26). `oxidroid-dex` reads it.
    pub fn forwarders(&self) -> Result<String, String> {
        let mut out = String::from(
            "# The classes that hand Android's calls to Rust, and which: written by `oxidroid-bindgen`.\n",
        );
        for entry in &self.list.classes {
            let (how, methods) = match &entry.extend {
                Some(over) => ("extend", over.iter().map(|e| (&entry.name, e)).collect()),
                None if entry.implement => {
                    let own = entry.members.iter().map(|e| (&entry.name, e));
                    ("implement", own.collect::<Vec<_>>())
                }
                None => continue,
            };
            let inherited = match how {
                "implement" => self.inherited(entry)?,
                _ => Vec::new(),
            };
            let by_name = if entry.made_by_name { " by-name" } else { "" };
            out.push_str(&format!("{how} {}{by_name}\n", self.binary(&entry.name)));
            for (on, e) in methods
                .into_iter()
                .chain(inherited.iter().map(|(on, e)| (on, e)))
            {
                let (m, key, _) = self.find(on, e)?;
                let who = if m.has("protected") {
                    "protected"
                } else {
                    "public"
                };
                out.push_str(&format!("  {who} {key}\n"));
            }
        }
        Ok(out)
    }

    /// A file: its first lines, the imports of what its items use (each name of the crate from its
    /// package's module, unless it is in this file), the items.
    fn assemble(&self, file: &str, doc: &str, items: &[String]) -> String {
        let body = items.join("\n");
        let used = used_words(&body);
        let mut out = comment(0, "//!", doc);
        out.push('\n');
        let mut groups: [BTreeMap<String, Vec<String>>; 3] = Default::default();
        for (g, path, name) in OTHER_NAMES {
            if used.contains(name) {
                groups[g as usize]
                    .entry(path.into())
                    .or_default()
                    .push(name.into());
            }
        }
        for name in RUNTIME_NAMES {
            if used.contains(name) {
                groups[1]
                    .entry("oxidroid_jni".into())
                    .or_default()
                    .push(name.into());
            }
        }
        for (name, (m, f)) in &self.homes {
            if f != file && used.contains(name.as_str()) {
                groups[2].entry(m.clone()).or_default().push(name.clone());
            }
        }
        for g in &groups {
            if g.is_empty() {
                continue;
            }
            for (path, names) in g {
                if names.len() == 1 {
                    out.push_str(&format!("use {path}::{};\n", names[0]));
                } else {
                    out.push_str(&format!("use {path}::{{{}}};\n", names.join(", ")));
                }
            }
            out.push('\n');
        }
        out.push_str(&body);
        out
    }

    /// The file of a class bound with members.
    fn class_file(&self, entry: &ClassEntry, c: &ClassDecl) -> Result<String, String> {
        let (_, file) = &self.homes[&self.bound[&entry.name]];
        let tp = if c.tvars.is_empty() {
            String::new()
        } else {
            format!("<{}>", tvars_java(&c.tvars))
        };
        let mut doc = format!(
            "`{}{tp}`{}",
            entry.name,
            entry.about.as_deref().unwrap_or("")
        );
        if entry.extend.is_some() || entry.implement {
            let how = if entry.extend.is_some() {
                "extends"
            } else {
                "implements"
            };
            doc.push_str(&format!(
                ", and `{}`, through which Rust {how} it",
                forwarder_dotted(c)
            ));
        }
        match entry.identities.as_slice() {
            [] => {}
            [one] => doc.push_str(&format!(", and `{}` (a type identity only)", one.name)),
            many => {
                let names: Vec<String> = many.iter().map(|i| format!("`{}`", i.name)).collect();
                doc.push_str(&format!(
                    ", and {} (type identities only)",
                    and_list(&names)
                ));
            }
        }
        doc.push_str(entry.module_end.as_deref().unwrap_or("."));

        let mut items = vec![self.frame(&entry.name, entry.note.as_deref(), Some(entry))?];
        items.push(self.members(entry, c)?);
        if let Some(over) = &entry.extend {
            items.extend(self.class_forwarder(entry, c, over)?);
        }
        if entry.implement {
            if !c.tvars.is_empty() {
                items.extend(self.interface_forwarder(entry, c)?);
            } else {
                items.extend(self.plain_interface_forwarder(entry, c)?);
            }
        }
        for id in &entry.identities {
            items.push(self.frame(&id.name, id.note.as_deref(), None)?);
        }
        Ok(self.assemble(file, &doc, &items))
    }

    /// Rules 1 to 4: the struct, `Class`, `Is` and `Deref` of a class.
    fn frame(
        &self,
        dotted: &str,
        note: Option<&str>,
        entry: Option<&ClassEntry>,
    ) -> Result<String, String> {
        let c = self.class(dotted)?;
        let rust = &self.bound[dotted];
        let tvars = self.tvars(c)?;
        let ancestors = self.ancestors(dotted);
        let nearest = ancestors.iter().position(|a| self.bound.contains_key(a));
        let (sup, gap) = match nearest {
            Some(i) => (self.bound[&ancestors[i]].clone(), ancestors[..i].to_vec()),
            None => ("Object".to_string(), ancestors.clone()),
        };
        let kind = match c.kind {
            Kind::Class => "class",
            Kind::Interface => "interface",
            Kind::Enum => "enum",
            Kind::Annotation => "@interface",
        };
        let tp = if c.tvars.is_empty() {
            String::new()
        } else {
            format!("<{}>", tvars_java(&c.tvars))
        };
        let mut doc = format!("`{} {kind} {dotted}{tp}`", c.modifiers.join(" "));
        let level = self.class_level(dotted);
        // `34 or before` is said of no class of a crate for 34 and up: it is always there.
        let told = level.how != How::OrBefore || self.guarded(level);
        if level > LEVEL_1 && told && entry.is_some() {
            doc.push_str(&Self::added(level));
        }
        if !gap.is_empty() && sup != "Object" {
            let (n, plural) = count_words(gap.len());
            let names: Vec<String> = gap.iter().map(|g| format!("`{}`", simple_of(g))).collect();
            doc.push_str(&format!(
                ", a `{sup}` across {n} ancestor{} with no bindings ({})",
                if plural { "s" } else { "" },
                names.join(", ")
            ));
        }
        doc.push_str(note.unwrap_or("."));
        if !tvars.is_empty() {
            let erased: Vec<String> = tvars
                .iter()
                .map(|(n, r, _)| format!("`{n}` to `{r}`"))
                .collect();
            let (they, types) = if tvars.len() == 1 {
                ("it is", "a type")
            } else {
                ("they are", "types")
            };
            doc.push_str(&format!(
                "\nJava erases {}; here {they} {types}, and what Java hands Rust as one is checked.",
                and_list(&erased)
            ));
        }
        let doc = doc.replace(".\nJava", ".  Java");
        let mut s = comment(0, "///", &doc.replace(".  Java", ". Java"));
        s.push_str("#[repr(transparent)]\n");
        let binary = self.binary(dotted);
        if tvars.is_empty() {
            s.push_str(&format!("pub struct {rust}({sup});\n\n"));
            let whose = if gap.is_empty() {
                "its superclass"
            } else {
                "its nearest bound superclass"
            };
            s.push_str(&comment(
                0,
                "//",
                &format!(
                    "SAFETY: generated from `{binary}.class`: `#[repr(transparent)]` over `{sup}`, \
                     {whose}; its own cell."
                ),
            ));
            s.push_str(&format!(
                "unsafe impl Class for {rust} {{\n    const NAME: &'static str = \"{binary}\";\n    \
                 type Super = {sup};\n    fn cell() -> &'static ClassCell {{\n        static CELL: \
                 ClassCell = ClassCell::new({rust}::NAME);\n        &CELL\n    }}\n}}\n\n"
            ));
            // Rule 4: itself, each bound ancestor and each bound interface.
            let bound_up: Vec<String> = ancestors
                .iter()
                .filter_map(|a| self.bound.get(a).cloned())
                .filter(|r| r != "Object")
                .collect();
            let ifaces: Vec<String> = self
                .bound_interfaces(dotted)
                .into_iter()
                .map(|(i, _)| self.bound[&i].clone())
                .collect();
            if bound_up.is_empty() && ifaces.is_empty() {
                s.push_str("// SAFETY: itself.\n");
            } else {
                let unbound: Vec<String> = c
                    .implements
                    .iter()
                    .filter_map(Type::dotted)
                    .filter(|d| !self.bound.contains_key(d))
                    .collect();
                let tail = match (unbound.as_slice(), ifaces.is_empty()) {
                    ([], _) => String::new(),
                    ([one], _) => format!(" (`{}` has no bindings)", simple_of(one)),
                    (_, true) => " (its interfaces have no bindings)".to_string(),
                    (_, false) => " (its other interfaces have no bindings)".to_string(),
                };
                let mut parts = vec!["itself".to_string()];
                let tick = |v: &[String]| v.iter().map(|b| format!("`{b}`")).collect::<Vec<_>>();
                if !bound_up.is_empty() {
                    let anc = if bound_up.len() == 1 {
                        "ancestor"
                    } else {
                        "ancestors"
                    };
                    parts.push(format!("its bound {anc} {}", and_list(&tick(&bound_up))));
                }
                if !ifaces.is_empty() {
                    let i = if ifaces.len() == 1 {
                        "interface"
                    } else {
                        "interfaces"
                    };
                    parts.push(format!("its {i} {}", and_list(&tick(&ifaces))));
                }
                s.push_str(&comment(
                    0,
                    "//",
                    &format!("SAFETY: from the class file: {}{tail}.", and_list(&parts)),
                ));
            }
            s.push_str(&format!("unsafe impl Is<{rust}> for {rust} {{}}\n"));
            for b in bound_up.iter().chain(&ifaces) {
                s.push_str(&format!(
                    "// SAFETY: as above.\nunsafe impl Is<{b}> for {rust} {{}}\n"
                ));
            }
            // Rule 4 from the other side: a class `oxidroid_jni` binds by hand that implements this one
            // (`String` a `CharSequence`) is one here, where both names are in reach.
            for (jdotted, jrust) in RUNTIME {
                if jdotted != dotted
                    && self
                        .bound_interfaces(jdotted)
                        .iter()
                        .any(|(i, _)| i == dotted)
                {
                    s.push_str(&comment(
                        0,
                        "//",
                        &format!(
                            "SAFETY: from `{}.class`, which implements `{dotted}`.",
                            self.binary(jdotted)
                        ),
                    ));
                    s.push_str(&format!("unsafe impl Is<{rust}> for {jrust} {{}}\n"));
                }
            }
            s.push('\n');
            s.push_str(&format!(
                "impl Deref for {rust} {{\n    type Target = {sup};\n    fn deref(&self) -> &{sup} \
                 {{\n        &self.0\n    }}\n}}\n"
            ));
        } else {
            let bounds = Self::tvar_bounds(&tvars);
            let args: Vec<&str> = tvars.iter().map(|t| t.0.as_str()).collect();
            let args = args.join(", ");
            let marker = if tvars.len() == 1 {
                args.clone()
            } else {
                format!("({args})")
            };
            s.push_str(&format!(
                "pub struct {rust}<{bounds}>(Object, PhantomData<fn() -> {marker}>);\n\n"
            ));
            let every: Vec<String> = tvars.iter().map(|t| format!("`{}`", t.0)).collect();
            s.push_str(&comment(
                0,
                "//",
                &format!(
                    "SAFETY: generated from `{binary}.class`: `#[repr(transparent)]` over `Object` \
                     (the marker is zero-sized); one cell for every {}, as Java has one class.",
                    and_list(&every)
                ),
            ));
            s.push_str(&format!(
                "unsafe impl<{bounds}> Class for {rust}<{args}> {{\n    const NAME: &'static str = \
                 \"{binary}\";\n    type Super = Object;\n    fn cell() -> &'static ClassCell {{\n        \
                 static CELL: ClassCell = ClassCell::new(\"{binary}\");\n        &CELL\n    }}\n}}\n\n"
            ));
            s.push_str("// SAFETY: itself (Java has no type arguments at run time).\n");
            s.push_str(&format!(
                "unsafe impl<{bounds}> Is<{rust}<{args}>> for {rust}<{args}> {{}}\n\n"
            ));
            s.push_str(&format!(
                "impl<{bounds}> Deref for {rust}<{args}> {{\n    type Target = Object;\n    fn \
                 deref(&self) -> &Object {{\n        &self.0\n    }}\n}}\n"
            ));
        }
        Ok(s)
    }

    /// The impl block of a class's members: constants, upcasts to its interfaces (rule 4),
    /// constructors, methods and fields in the list's order, overrides at their own level
    /// (rule 24) and answers as futures (rule 17).
    fn members(&self, entry: &ClassEntry, c: &ClassDecl) -> Result<String, String> {
        let rust = &self.bound[&entry.name];
        let tvars = self.tvars(c)?;
        let mut consts = Vec::new();
        let mut binds = Vec::new();
        // The list's order: a method by its index in `binds`, a field by its text.
        let mut order: Vec<Result<usize, String>> = Vec::new();
        let class_level = self.class_level(&entry.name);
        let call_as = if tvars.is_empty() {
            rust.clone()
        } else {
            "Self".to_string()
        };
        let ancestors = self.ancestors(&entry.name);
        for e in &entry.members {
            let (m, key, declared) = self.find(&entry.name, e)?;
            if m.kind == MemberKind::Field {
                if m.value.is_some() {
                    consts.push(self.constant(m)?);
                } else {
                    order.push(Err(self.field(entry, rust, m)?));
                }
                continue;
            }
            let names = param_names(e)?;
            order.push(Ok(binds.len()));
            binds.push(Bind {
                m,
                key: key.clone(),
                rust: String::new(),
                names: names.iter().map(|n| rust_name(snake(n))).collect(),
                java_names: names,
                call_as: call_as.clone(),
                level: self.member_level(&entry.name, &key),
                class_level,
                note: e.note.clone(),
                keeps_name: e.keeps_name,
                beside: None,
                tvars: tvars.clone(),
                in_interface: c.kind == Kind::Interface,
                owner: entry.name.clone(),
                depth: ancestors
                    .iter()
                    .position(|a| *a == declared)
                    .map_or(0, |i| i + 1),
            });
        }
        // Rule 24: a method bound on an ancestor that this class lists at a lower level. Rule 8:
        // what bound ancestors bind, by name and key.
        let mut inherited: BTreeSet<(String, String)> = BTreeSet::new();
        for a in &ancestors {
            let Some(ae) = self.list.classes.iter().find(|x| x.name == *a) else {
                continue;
            };
            let ac = self.class(a)?;
            for e in &ae.members {
                let (m, key, _) = self.find(a, e)?;
                if m.kind != MemberKind::Method {
                    continue;
                }
                inherited.insert((m.name.clone(), key.clone()));
                let theirs = self.member_level(a, &key);
                if let Some(mine) = self.model.own(&entry.name, &key)
                    && mine < theirs
                {
                    let names = param_names(e)?;
                    order.push(Ok(binds.len()));
                    binds.push(Bind {
                        m,
                        key: key.clone(),
                        rust: String::new(),
                        names: names.iter().map(|n| rust_name(snake(n))).collect(),
                        java_names: names,
                        call_as: call_as.clone(),
                        level: mine,
                        class_level,
                        note: None,
                        keeps_name: e.keeps_name,
                        beside: Some((self.bound[&ac.dotted()].clone(), theirs)),
                        tvars: tvars.clone(),
                        in_interface: false,
                        owner: entry.name.clone(),
                        depth: 0,
                    });
                }
            }
        }
        name_overloads(&mut binds, &inherited, |b| b.key.clone());
        let mut methods = self.upcasts(&entry.name, rust)?;
        for o in &order {
            match o {
                Ok(i) => methods.push(self.method(&binds[*i])?),
                Err(text) => methods.push(text.clone()),
            }
        }
        // Rule 17: a method whose last parameter is an interface that answers.
        for b in &binds {
            if let Some(a) = self.answer_param(b.m) {
                methods.push(self.async_method(rust, b, a)?);
            }
        }
        if consts.is_empty() && methods.is_empty() {
            return Ok(String::new());
        }
        let generics = if tvars.is_empty() {
            String::new()
        } else {
            format!("<{}>", Self::tvar_bounds(&tvars))
        };
        let args = if tvars.is_empty() {
            String::new()
        } else {
            let a: Vec<&str> = tvars.iter().map(|t| t.0.as_str()).collect();
            format!("<{}>", a.join(", "))
        };
        let mut s = format!("impl{generics} {rust}{args} {{\n");
        s.push_str(&consts.concat());
        if !consts.is_empty() && !methods.is_empty() {
            s.push('\n');
        }
        s.push_str(&methods.join("\n"));
        s.push_str("}\n");
        Ok(s)
    }

    /// The bound interfaces of `dotted` and of its ancestors, transitively: `(dotted, whether a
    /// bound ancestor implements it already)`.
    fn bound_interfaces(&self, dotted: &str) -> Vec<(String, bool)> {
        let mut out: Vec<(String, bool)> = Vec::new();
        let chain: Vec<String> = std::iter::once(dotted.to_string())
            .chain(self.ancestors(dotted))
            .collect();
        for (depth, c) in chain.iter().enumerate() {
            let mut todo: Vec<String> = self
                .model
                .classes
                .get(c)
                .map(|d| d.implements.iter().filter_map(Type::dotted).collect())
                .unwrap_or_default();
            while let Some(i) = todo.pop() {
                if let Some(d) = self.model.classes.get(&i) {
                    todo.extend(d.implements.iter().filter_map(Type::dotted));
                }
                if !self.bound.contains_key(&i) || out.iter().any(|(o, _)| *o == i) {
                    continue;
                }
                let above = chain
                    .iter()
                    .skip(depth.max(1))
                    .any(|a| self.bound.contains_key(a) && *a != chain[0]);
                out.push((i, depth > 0 && above));
            }
        }
        out.sort();
        out
    }

    /// Rule 4: `as_<interface>()` for each bound interface this class is the first to implement.
    fn upcasts(&self, dotted: &str, rust: &str) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for (i, inherited) in self.bound_interfaces(dotted) {
            if inherited {
                continue;
            }
            let ir = &self.bound[&i];
            let mut s = comment(
                4,
                "///",
                &format!("This `{rust}` as the interface `{i}` it implements."),
            );
            s.push_str(&format!(
                "    pub fn as_{}(&self) -> &{ir} {{\n        oxidroid_jni::up(self)\n    }}\n",
                snake(ir)
            ));
            out.push(s);
        }
        Ok(out)
    }

    /// Rule 13: a field that is no constant, read by `<name>_field`; written by
    /// `set_<name>_field` only when it is not `final` and holds a primitive.
    fn field(&self, entry: &ClassEntry, rust: &str, m: &Member) -> Result<String, String> {
        let ty = m.returns.as_ref().ok_or("a field of no type")?;
        let statik = m.has("static");
        // `_field` follows, so a keyword (`TRUE`) needs no escape of its own: `true_field`.
        let name = snake(&m.name);
        let annotations: Vec<String> = m
            .annotations
            .iter()
            .filter(|a| annotation_name(a) != "FlaggedApi")
            .cloned()
            .collect();
        let mut words = m.modifiers.clone();
        words.extend(annotations);
        words.push(ty.java());
        words.push(m.name.clone());
        let decl = words.join(" ");
        let level = self.member_level(&entry.name, &m.name);
        let mut doc = format!("`{decl}`");
        if level > self.class_level(&entry.name) {
            doc.push_str(&Self::added(level));
        }
        doc.push('.');
        let this = if statik { "" } else { "&self, " };
        let self_arg = if statik { "" } else { "self, " };
        let mut s = comment(4, "///", &doc);
        let (ret, get) = match primitive(ty) {
            Some(p) => (
                p.to_string(),
                if statik {
                    "get_static_field"
                } else {
                    "get_field"
                },
            ),
            None => (
                format!("Option<Local<'l, {}>>", self.rust_type(ty, &[])?),
                if statik {
                    "get_static_object_field"
                } else {
                    "get_object_field"
                },
            ),
        };
        s.push_str(&format!(
            "    pub fn {name}_field<'l>({this}env: &mut Env<'l>) -> Result<{ret}, Error<'l>> {{\n        \
             static F: Field = Field::new(\"{}\");\n        env.{get}::<{rust}, _>({self_arg}&F)\n    }}\n",
            m.name
        ));
        if !m.has("final") && primitive(ty).is_some() && !statik {
            s.push('\n');
            s.push_str(&comment(4, "///", &format!("Sets `{decl}`.")));
            s.push_str(&format!(
                "    pub fn set_{name}_field<'l>(&self, env: &mut Env<'l>, value: {ret}) -> Result<(), \
                 Error<'l>> {{\n        static F: Field = Field::new(\"{}\");\n        \
                 env.set_field::<{rust}, _>(self, &F, value)\n    }}\n",
                m.name
            ));
        }
        Ok(s)
    }

    /// Rule 12: a constant.
    fn constant(&self, m: &Member) -> Result<String, String> {
        let ty = m.returns.as_ref().ok_or("a constant of no type")?;
        let value = m
            .value
            .as_deref()
            .ok_or_else(|| format!("`{}` has no constant value", m.name))?;
        let rust_ty = match ty.dotted().as_deref() {
            Some("java.lang.String") => "&'static str",
            _ => primitive(ty).ok_or_else(|| format!("a constant of `{}`", ty.java()))?,
        };
        let rust_value = value.trim_end_matches(['L', 'l', 'f', 'F']);
        let decl = format!(
            "{} {} {} = {value}",
            m.modifiers.join(" "),
            ty.java(),
            m.name
        );
        let mut s = comment(4, "///", &format!("`{decl}`."));
        s.push_str(&format!(
            "    pub const {}: {rust_ty} = {rust_value};\n",
            const_name(&m.name)
        ));
        Ok(s)
    }

    /// The interface an answer comes by, if `m`'s last parameter is one the list says answers:
    /// its type.
    fn answer_param<'m>(&self, m: &'m Member) -> Option<&'m Type> {
        let last = m.params.last()?;
        let d = last.ty.dotted()?;
        self.list
            .classes
            .iter()
            .any(|c| c.name == d && c.answers)
            .then_some(&last.ty)
    }

    /// The documentation's declaration of a method.
    fn doc_sig(&self, b: &Bind) -> String {
        let m = b.m;
        let mut parts: Vec<String> = m
            .modifiers
            .iter()
            .filter(|x| !(b.in_interface && (*x == "public" || *x == "abstract")))
            .cloned()
            .collect();
        parts.extend(
            m.annotations
                .iter()
                .filter(|a| annotation_name(a) != "FlaggedApi")
                .cloned(),
        );
        if !m.tvars.is_empty() {
            parts.push(format!("<{}>", tvars_java(&m.tvars)));
        }
        if m.kind != MemberKind::Ctor {
            parts.push(m.returns.as_ref().map_or_else(|| "void".into(), Type::java));
        }
        let params: Vec<String> = m
            .params
            .iter()
            .zip(&b.java_names)
            .map(|(p, n)| {
                let mut w = p.annotations.clone();
                w.push(p.java());
                w.push(n.clone());
                w.join(" ")
            })
            .collect();
        let throws = if m.throws.is_empty() {
            String::new()
        } else {
            let t: Vec<String> = m.throws.iter().filter_map(Type::dotted).collect();
            format!(" throws {}", t.join(", "))
        };
        format!(
            "{} {}({}){throws}",
            parts.join(" "),
            m.name,
            params.join(", ")
        )
    }

    /// The method's own type variables: `(name, erasure's Rust name, erasure's dotted name)`.
    fn method_tvars(&self, m: &Member) -> Result<Vec<(String, String, String)>, String> {
        self.erasures(&m.tvars)
    }

    /// Rules 6, 10, 11, 18, 23: a method or a constructor.
    fn method(&self, b: &Bind) -> Result<String, String> {
        let m = b.m;
        let ctor = m.kind == MemberKind::Ctor;
        let mtv = self.method_tvars(m)?;
        // The method's type variable given by a `Class<T>` argument (rule 23), and the one its
        // result is, if any.
        let class_t = mtv
            .iter()
            .find(|t| m.params.iter().any(|p| class_of(&p.ty, &t.0)))
            .cloned();
        // A result that is the class's type variable is checked the same way (rule 32): its
        // descriptor says the erasure, never the type argument.
        let result_t = mtv
            .iter()
            .chain(b.tvars.iter())
            .find(|t| m.returns.as_ref().is_some_and(|r| r.is_var(&t.0)))
            .cloned();
        let mut doc = format!("`{}`", self.doc_sig(b));
        if b.level > b.class_level {
            doc.push_str(&Self::added(b.level));
        }
        let guard = self.guarded(b.level);
        if guard {
            doc.push_str(": on a device below it, [`Error::Newer`]");
            if b.level.how == How::Flagged {
                doc.push_str(", and on one whose flag is off, [`Error::Missing`]");
            }
        } else if let Some((other, level)) = &b.beside {
            doc.push_str(&format!(
                ": `{}`'s own, beside `{other}`'s of {} (an override below the level of the \
                 method it overrides is emitted on its class, with its own level)",
                b.call_as,
                level.words()
            ));
        }
        doc.push_str(b.note.as_deref().unwrap_or("."));
        match (&class_t, &result_t) {
            (Some(t), _) => doc.push_str(&format!(
                " `{0}`'s class is given by Rust's type; what Java returns is checked to be a `{0}`.",
                t.0
            )),
            (None, Some(t)) => doc.push_str(&format!(
                " What Java returns is checked to be a `{}`.",
                t.0
            )),
            _ => {}
        }
        let mut s = comment(4, "///", &doc);
        let statik = m.has("static") || ctor;
        let this = if statik { "" } else { "&self, " };
        let mut generics = String::from("<'l");
        for t in &mtv {
            if t.1 == "Object" {
                generics.push_str(&format!(", {}: Class", t.0));
            } else {
                generics.push_str(&format!(", {}: Is<{}>", t.0, t.1));
            }
        }
        generics.push('>');
        let mut params = String::new();
        let mut args = Vec::new();
        let mut before = String::new();
        let mut class_var = None;
        for (p, n) in m.params.iter().zip(&b.names) {
            if let Some(t) = &class_t
                && class_of(&p.ty, &t.0)
            {
                before.push_str(&format!(
                    "        let {n} = env.class_object::<{}>()?;\n",
                    t.0
                ));
                args.push(format!("&*{n}"));
                class_var = Some(n.clone());
                continue;
            }
            let (elem, dims) = p.ty.element();
            if dims > 0 && !is_byte_array(&p.ty) {
                let (ty, t) = self.array_arg(p, elem, dims, &b.tvars)?;
                params.push_str(&format!(", {n}: {ty}"));
                if p.annotated("NonNull") {
                    before.push_str(&format!(
                        "        let {n} = ObjectArray::<{t}>::of(env, {n})?;\n"
                    ));
                    args.push(format!("&{n}"));
                } else {
                    before.push_str(&format!(
                        "        let {n} = match {n} {{\n            Some(a) => \
                         Some(ObjectArray::<{t}>::of(env, a)?),\n            None => None,\n        \
                         }};\n"
                    ));
                    args.push(format!("{n}.as_ref()"));
                }
                continue;
            }
            params.push_str(&format!(", {n}: {}", self.arg_type(p, &b.tvars)?));
            match b.tvars.iter().find(|t| p.ty.is_var(&t.0)) {
                Some((_, erasure, _)) => args.push(format!("Erased::<{erasure}>::new({n})")),
                None => args.push(n.clone()),
            }
        }
        let tuple = tuple(&args);
        if ctor {
            let me = if b.call_as == "Self" {
                "Self"
            } else {
                &b.call_as
            };
            s.push_str(&format!(
                "    pub fn {}{generics}(env: &mut Env<'l>{params}) -> Result<Local<'l, {me}>, \
                 Error<'l>> {{\n        static M: Constructor = Constructor::new();\n{before}        \
                 env.new_object::<{me}, _>(&M, {tuple})\n    }}\n",
                b.rust
            ));
            return Ok(s);
        }
        let ident = if guard {
            format!(
                "Method::since(\"{}\", Level::new({}, {}))",
                m.name, b.level.major, b.level.minor
            )
        } else {
            format!("Method::new(\"{}\")", m.name)
        };
        let call = if statik {
            format!("env.call_static::<{}, _, _>(&M, {tuple})", b.call_as)
        } else {
            format!("env.call::<{}, _, _>(self, &M, {tuple})", b.call_as)
        };
        if let Some(t) = result_t {
            let res = class_var
                .as_deref()
                .map(|v| v.strip_suffix("_class").unwrap_or(v).to_string())
                .unwrap_or_else(|| "value".to_string());
            s.push_str(&format!(
                "    pub fn {}{generics}({this}env: &mut Env<'l>{params}) -> Result<Option<Local<'l, {t}>>, \
                 Error<'l>> {{\n        static M: Method = {ident};\n{before}        let {res}: \
                 Option<Local<'l, {e}>> = {call}?;\n        env.checked::<{t}, {e}>({res}, \
                 \"{owner}.{name}\")\n    }}\n",
                b.rust,
                t = t.0,
                e = t.1,
                owner = b.owner,
                name = m.name
            ));
            return Ok(s);
        }

        let ret = self.ret_type(m, &b.tvars)?;
        s.push_str(&format!(
            "    pub fn {}{generics}({this}env: &mut Env<'l>{params}) -> Result<{ret}, Error<'l>> {{\n        \
             static M: Method = {ident};\n{before}        {call}\n    }}\n",
            b.rust
        ));
        Ok(s)
    }

    /// Rule 17: `<name>_async`, which passes a forwarder that gives its first answer to a future.
    fn async_method(&self, rust: &str, b: &Bind, answer_ty: &Type) -> Result<String, String> {
        let iface = self.rust_type(answer_ty, &b.tvars)?;
        let name = answer_ty
            .dotted()
            .and_then(|d| self.bound.get(&d))
            .ok_or_else(|| format!("`{}` names a class with no bindings", answer_ty.java()))?;
        let type_args = iface.strip_prefix(name.as_str()).unwrap_or("").to_string();
        let fwd = format!("{name}Rust");
        let mut s = comment(
            4,
            "///",
            &format!(
                "[`{rust}::{}`] with its answer as a future: the first answer its callback is \
                 given, which then closes itself.",
                b.rust
            ),
        );
        let mut params = String::new();
        let mut args = Vec::new();
        let n = b.m.params.len();
        for (p, name) in b.m.params.iter().zip(&b.names).take(n - 1) {
            params.push_str(&format!(", {name}: {}", self.arg_type(p, &b.tvars)?));
            args.push(name.clone());
        }
        // The receiver as its plain method takes it: `Option<&_>` where Java may take null.
        let last = b.m.params.last().ok_or("an answer with no parameter")?;
        if self.arg_type(last, &b.tvars)?.starts_with("Option<") {
            args.push("Some(&callback)".into());
        } else {
            args.push("&callback".into());
        }
        let outcome = format!("Outcome{type_args}");
        s.push_str(&format!(
            "    pub fn {}_async<'l>(&self, env: &mut Env<'l>{params}) -> Result<Answer<{outcome}>, \
             Error<'l>> {{\n        let (answerer, answer) = oxidroid_jni::answer();\n        let callback = \
             {fwd}::new(env, Once::new(answerer))?;\n        self.{}(env, {})?;\n        \
             Ok(answer)\n    }}\n",
            b.rust,
            b.rust,
            args.join(", ")
        ));
        Ok(s)
    }

    /// A forwarder Android makes by name: what sets the factory of its state.
    fn set_factory(&self, fwd: &str, fshort: &str, imp: &str) -> String {
        let mut f = comment(
            4,
            "///",
            &format!(
                "Sets what makes the state of the `{fshort}` that Android makes by name. Set it in \
                 `JNI_OnLoad`, which runs first (the forwarder's static initializer loads the \
                 library).\nOnly the first is kept: whether this was it."
            ),
        );
        f.push_str(&format!(
            "    pub fn set_factory<S: {imp}>(factory: impl Fn() -> S + Send + Sync + 'static) -> bool \
             {{\n        oxidroid_jni::handle::set_factory::<{fwd}>(move || {{\n            \
             Arc::new(factory()) as Arc<dyn {imp}>\n        }})\n    }}\n"
        ));
        f.push_str(&comment(
            4,
            "///",
            &format!(
                "Sets what makes the state of `{fshort}`'s subclass `name`, which Android makes by \
                 name too: a class of the app's DEX that extends `{fshort}` with nothing but a \
                 constructor, so that one forwarder serves two components of a manifest, each with \
                 a state of its own (rule 35). Only the first for a name is kept: whether this was it."
            ),
        ));
        f.push_str(&format!(
            "    pub fn set_factory_as<S: {imp}>(name: &'static str, factory: impl Fn() -> S + Send + \
             Sync + 'static) -> bool {{\n        oxidroid_jni::handle::set_factory_as::<{fwd}>(name, move || {{\n            \
             Arc::new(factory()) as Arc<dyn {imp}>\n        }})\n    }}\n"
        ));
        f
    }

    /// Rules 14, 15, 19, 20, 21, 22: the forwarder of a class Rust extends.
    fn class_forwarder(
        &self,
        entry: &ClassEntry,
        c: &ClassDecl,
        over: &[MemberEntry],
    ) -> Result<Vec<String>, String> {
        let base = &self.bound[&entry.name];
        let fwd = format!("{base}Rust");
        let imp = format!("{base}Impl");
        let fdotted = forwarder_dotted(c);
        let fbinary = fdotted.replace('.', "/");
        let fshort = format!("{}$Rust", c.name().replace('.', "$"));
        let mut items = Vec::new();

        let mut s = comment(
            0,
            "///",
            &format!(
                "`{fdotted}`, which the generator writes: {a} `{base}` whose overridden methods \
                 forward to Rust ([`{imp}`]). This view of it is the subclass's: it has the \
                 protected members and the `super_` calls, which a `&{base}` has not.",
                a = article(base)
            ),
        );
        s.push_str(&format!(
            "#[repr(transparent)]\npub struct {fwd}({base});\n\n"
        ));
        s.push_str(&comment(
            0,
            "//",
            &format!(
                "SAFETY: generated: `#[repr(transparent)]` over `{base}`, its superclass; its own cell."
            ),
        ));
        s.push_str(&format!(
            "unsafe impl Class for {fwd} {{\n    const NAME: &'static str = \"{fbinary}\";\n    type \
             Super = {base};\n    fn cell() -> &'static ClassCell {{\n        static CELL: ClassCell = \
             ClassCell::new({fwd}::NAME);\n        &CELL\n    }}\n}}\n\n"
        ));
        let mut up = vec![base.clone()];
        up.extend(
            self.ancestors(&entry.name)
                .iter()
                .filter_map(|a| self.bound.get(a).cloned())
                .filter(|r| r != "Object"),
        );
        let mut all = vec![fwd.clone()];
        all.extend(up.iter().cloned());
        let names: Vec<String> = up.iter().map(|u| format!("`{u}`")).collect();
        s.push_str(&comment(
            0,
            "//",
            &format!(
                "SAFETY: from the class it extends: itself, {}.",
                and_list(&names)
            ),
        ));
        for (i, t) in all.iter().enumerate() {
            if i > 0 {
                s.push_str("// SAFETY: as above.\n");
            }
            s.push_str(&format!("unsafe impl Is<{t}> for {fwd} {{}}\n"));
        }
        s.push('\n');
        s.push_str(&format!(
            "impl Deref for {fwd} {{\n    type Target = {base};\n    fn deref(&self) -> &{base} {{\n        \
             &self.0\n    }}\n}}\n"
        ));
        items.push(s);
        items.push(format!(
            "impl Forwarder for {fwd} {{\n    type State = Arc<dyn {imp}>;\n    fn forwarding() -> \
             &'static Forwarding<Self::State> {{\n        static F: Forwarding<Arc<dyn {imp}>> = \
             Forwarding::new();\n        &F\n    }}\n}}\n"
        ));

        // Each override: the member, where it is declared, names.
        struct Over<'m> {
            m: &'m Member,
            declared: String,
            names: Vec<String>,
            java_names: Vec<String>,
            rust: String,
            note: Option<String>,
        }
        let mut overs = Vec::new();
        for o in over {
            let (m, _, declared) = self.find(&entry.name, o)?;
            let java_names = param_names(o)?;
            overs.push(Over {
                m,
                declared,
                names: java_names.iter().map(|n| rust_name(snake(n))).collect(),
                java_names,
                rust: rust_name(snake(&o.name)),
                note: o.note.clone(),
            });
        }
        // Tokens of `@CallSuper` methods.
        let mut first_token: Option<String> = None;
        for o in &overs {
            if !o.m.annotated("CallSuper") {
                continue;
            }
            let token = called_token(&o.m.name);
            let doc = match &first_token {
                None => format!(
                    "What only [`{fwd}::super_{}`] gives: `{}` is `@CallSuper`, so its override \
                     returns this, and cannot without calling the one it replaces.",
                    o.rust, o.m.name
                ),
                Some(f) => format!("What only [`{fwd}::super_{}`] gives, as [`{f}`].", o.rust),
            };
            let mut t = comment(0, "///", &doc);
            t.push_str(&format!("pub struct {token}(());\n"));
            items.push(t);
            first_token.get_or_insert(token);
        }

        let sig_of = |o: &Over| -> Result<(String, Vec<String>, String), String> {
            let mut params = String::new();
            let mut args = Vec::new();
            for (p, n) in o.m.params.iter().zip(&o.names) {
                params.push_str(&format!(", {n}: {}", self.arg_type(p, &[])?));
                args.push(n.clone());
            }
            let ret = if o.m.annotated("CallSuper") {
                called_token(&o.m.name)
            } else {
                self.ret_type(o.m, &[])?
            };
            Ok((params, args, ret))
        };
        let doc_of = |o: &Over| {
            self.doc_sig(&Bind {
                m: o.m,
                key: String::new(),
                names: o.names.clone(),
                java_names: o.java_names.clone(),
                rust: o.rust.clone(),
                call_as: base.clone(),
                level: LEVEL_1,
                class_level: LEVEL_1,
                note: None,
                keeps_name: false,
                beside: None,
                tvars: Vec::new(),
                in_interface: false,
                owner: String::new(),
                depth: 0,
            })
        };

        let mut t = comment(
            0,
            "///",
            &format!(
                "Rust's subclass of `{base}`: one method per method the forwarder overrides (the ones \
                 the generator was told to). Each calls the one it replaces unless given{}",
                if overs.iter().any(|o| o.m.has("abstract")) {
                    "; an abstract one replaces none, so it is always given."
                } else {
                    "."
                }
            ),
        );
        t.push_str(&format!("pub trait {imp}: Send + Sync + 'static {{\n"));
        let mut bodies = Vec::new();
        for o in &overs {
            let (params, args, ret) = sig_of(o)?;
            let of = if o.declared == entry.name {
                String::new()
            } else if self.bound.contains_key(&o.declared) {
                format!(" (of `{}`)", simple_of(&o.declared))
            } else {
                format!(" (of `{}`, which has no bindings)", simple_of(&o.declared))
            };
            let mut d = comment(
                4,
                "///",
                &format!("`{}`{of}{}", doc_of(o), o.note.as_deref().unwrap_or(".")),
            );
            if o.m.has("abstract") {
                // Nothing to call in its place: Rust's type gives it.
                d.push_str(&format!(
                    "    fn {}<'l>(&self, env: &mut Env<'l>, this: &{fwd}{params}) -> Result<{ret}, \
                     Error<'l>>;\n",
                    o.rust
                ));
            } else {
                d.push_str(&format!(
                    "    fn {}<'l>(&self, env: &mut Env<'l>, this: &{fwd}{params}) -> Result<{ret}, \
                     Error<'l>> {{\n        this.super_{}(env{})\n    }}\n",
                    o.rust,
                    o.rust,
                    args.iter().map(|a| format!(", {a}")).collect::<String>()
                ));
            }
            bodies.push(d);
        }
        t.push_str(&bodies.join("\n"));
        t.push_str("}\n");
        items.push(t);

        // The view's own: `new`, `set_factory`, protected members, `super_` calls.
        let mut v = format!("impl {fwd} {{\n");
        let mut fns = Vec::new();
        let mut f = comment(
            4,
            "///",
            &if entry.made_by_name {
                format!(
                    "A new `{fshort}` whose overridden methods are `state`'s. Android makes the one \
                     an app runs as itself, by name: see [`{fwd}::set_factory`]."
                )
            } else {
                format!("A new `{fshort}` whose overridden methods are `state`'s.")
            },
        );
        f.push_str(&format!(
            "    pub fn new<'l>(env: &mut Env<'l>, state: impl {imp}) -> Result<Local<'l, {fwd}>, \
             Error<'l>> {{\n        oxidroid_jni::handle::make::<{fwd}>(env, Arc::new(state))\n    }}\n"
        ));
        fns.push(f);
        if entry.made_by_name {
            fns.push(self.set_factory(&fwd, &fshort, &imp));
        }
        for o in &overs {
            let (params, args, ret) = sig_of(o)?;
            let jname = &o.m.name;
            let tuple = tuple(&args);
            if o.m.has("protected") {
                let of = if o.declared == entry.name {
                    String::new()
                } else {
                    format!(" (of `{}`)", simple_of(&o.declared))
                };
                let mut f = comment(4, "///", &format!("`{}`{of}, called virtually.", doc_of(o)));
                let plain = self.ret_type(o.m, &[])?;
                f.push_str(&format!(
                    "    pub fn {}<'l>(&self, env: &mut Env<'l>{params}) -> Result<{plain}, Error<'l>> \
                     {{\n        static M: Method = Method::new(\"{jname}\");\n        \
                     env.call::<{base}, _, _>(self, &M, {tuple})\n    }}\n",
                    o.rust
                ));
                fns.push(f);
            }
            if o.m.has("abstract") {
                // No `super_`: there is no method of the superclass to call.
                continue;
            }
            let own = simple_of(&o.declared);
            let mut f = comment(
                4,
                "///",
                &format!(
                    "`super.{jname}({})`: `{own}`'s own.",
                    o.java_names.join(", ")
                ),
            );
            if o.m.annotated("CallSuper") {
                f.push_str(&format!(
                    "    pub fn super_{}<'l>(&self, env: &mut Env<'l>{params}) -> Result<{ret}, \
                     Error<'l>> {{\n        static M: Method = Method::new(\"{jname}\");\n        \
                     env.call_nonvirtual::<{base}, _, ()>(self, &M, {tuple})?;\n        \
                     Ok({ret}(()))\n    }}\n",
                    o.rust
                ));
            } else {
                f.push_str(&format!(
                    "    pub fn super_{}<'l>(&self, env: &mut Env<'l>{params}) -> Result<{ret}, \
                     Error<'l>> {{\n        static M: Method = Method::new(\"{jname}\");\n        \
                     env.call_nonvirtual::<{base}, _, _>(self, &M, {tuple})\n    }}\n",
                    o.rust
                ));
            }
            fns.push(f);
        }
        v.push_str(&fns.join("\n"));
        v.push_str("}\n");
        items.push(v);

        // Natives (rule 19).
        let abstract_ = overs.iter().any(|o| o.m.has("abstract"));
        let mut n = comment(
            0,
            "//",
            &format!(
                "The natives of `{fdotted}`: each finds the state and calls it; once it is closed, {}",
                if abstract_ {
                    "an abstract one is refused in words and every other runs the one it overrides."
                } else {
                    "every one runs the one it overrides (none is abstract)."
                }
            ),
        );
        n.push('\n');
        if entry.made_by_name {
            n.push_str(&comment(0, "///", "`private static native long rust$made()`.\n\n# Safety\nCalled by Java only, as that native method."));
            n.push_str(&format!(
            "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn Java_{}_{}(env: *mut JNIEnv, _class: \
             jobject) -> jlong {{\n    // SAFETY: Java calls this with its environment, on this \
             thread.\n    unsafe {{ oxidroid_jni::native::call(env, |_| oxidroid_jni::handle::made::<{fwd}>()) }}\n}}\n",
            mangle(&fbinary),
            mangle("rust$made")
        ));
            n.push_str(&comment(0, "///", "`private static native long rust$madeAs(String name)`: the state of the subclass `name` (rule 35).\n\n# Safety\nCalled by Java only, as that native method."));
            n.push_str(&format!(
            "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn Java_{}_{}(env: *mut JNIEnv, _class: \
             jobject, name: jobject) -> jlong {{\n    // SAFETY: Java calls this with its environment, on this \
             thread; `name` is a `String` or null.\n    unsafe {{\n        let name = oxidroid_jni::native::arg::<JString>(&name);\n        \
             oxidroid_jni::native::call(env, |env| {{\n            let name = name.ok_or_else(|| Error::Null(\"rust$madeAs's name\".into()))?.to_rust(env)?;\n            \
             oxidroid_jni::handle::made_as::<{fwd}>(&name)\n        }})\n    }}\n}}\n",
            mangle(&fbinary),
            mangle("rust$madeAs")
        ));
        }
        items.push(n);
        for (i, o) in overs.iter().enumerate() {
            let vis = if o.m.has("protected") {
                "protected"
            } else {
                "public"
            };
            let jparams: Vec<String> = o.m.params.iter().map(|p| simple_java(&p.ty)).collect();
            let ret =
                o.m.returns
                    .as_ref()
                    .map_or_else(|| "void".into(), Type::java);
            let refs: String =
                o.m.params
                    .iter()
                    .zip(&o.names)
                    .filter(|(p, _)| primitive(&p.ty).is_none())
                    .map(|(p, n)| format!("; `{n}` is {} or null", a_type(&simple_java(&p.ty))))
                    .collect();
            let (safety, inner) = if i == 0 {
                (
                    format!("Called by Java only, as that native method of `{fdotted}`{refs}."),
                    format!(
                        "SAFETY: Java calls this with its environment, on an instance of \
                         `{fdotted}`{refs}."
                    ),
                )
            } else {
                (format!("As above{refs}."), "SAFETY: as above.".to_string())
            };
            let mut f = comment(
                0,
                "///",
                &format!(
                    "`{vis} native {ret} {}({})`.\n\n# Safety\n{safety}",
                    o.m.name,
                    jparams.join(", ")
                ),
            );
            let mut sig = String::new();
            let mut conv = String::new();
            for (p, name) in o.m.params.iter().zip(&o.names) {
                match primitive(&p.ty) {
                    Some(_) => sig.push_str(&format!(", {name}: {}", jni_type(&p.ty))),
                    None => {
                        sig.push_str(&format!(", {name}: jobject"));
                        let t = self.rust_type(&p.ty, &[])?;
                        conv.push_str(&format!(
                            "        let {name} = oxidroid_jni::native::arg::<{t}>(&{name});\n"
                        ));
                    }
                }
            }
            let args: String = o.names.iter().map(|a| format!(", {a}")).collect();
            // What it returns to Java, and the entry that gives it back: a reference by `object`.
            let (jret, entry_fn) = match &o.m.returns {
                None | Some(Type::Base(Base::Void)) => (String::new(), "call"),
                Some(t) if primitive(t).is_some() => (format!(" -> {}", jni_type(t)), "call"),
                Some(_) => (" -> jobject".to_string(), "object"),
            };
            // A `@NonNull` result is a `Local`, which `object` takes as `Some`.
            let some = if entry_fn == "object" && o.m.annotated("NonNull") {
                ".map(Some)"
            } else {
                ""
            };
            let none = if o.m.has("abstract") {
                format!("Err(Error::Closed(\"{fdotted}.{}\"))", o.m.name)
            } else {
                format!("this.super_{}(env{args}){some}", o.rust)
            };
            let body = if o.m.annotated("CallSuper") {
                format!(
                    "oxidroid_jni::native::call(env, |env| {{\n            match oxidroid_jni::handle::state(env, \
                     this)? {{\n                Some(its) => its.{r}(env, this{args})?,\n                \
                     None => this.super_{r}(env{args})?,\n            }};\n            Ok(())\n        \
                     }})",
                    r = o.rust
                )
            } else {
                format!(
                    "oxidroid_jni::native::{entry_fn}(env, |env| match oxidroid_jni::handle::state(env, this)? {{\n            \
                     Some(its) => its.{r}(env, this{args}){some},\n            None => {none},\n        }})",
                    r = o.rust
                )
            };
            f.push_str(&format!(
                "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn Java_{}_{}(env: *mut JNIEnv, this: \
                 jobject{sig}){jret} {{\n{}    unsafe {{\n        let this = \
                 oxidroid_jni::native::this::<{fwd}>(&this);\n{conv}        {body}\n    }}\n}}\n",
                mangle(&fbinary),
                mangle(&o.m.name),
                comment(4, "//", &inner)
            ));
            items.push(f);
        }
        Ok(items)
    }

    /// Rules 16 and 17: the forwarder of a generic interface Rust implements, its checked
    /// erasure, and for an interface that answers, the future's `Once`.
    fn interface_forwarder(
        &self,
        entry: &ClassEntry,
        c: &ClassDecl,
    ) -> Result<Vec<String>, String> {
        let base = &self.bound[&entry.name];
        let fwd = format!("{base}Rust");
        let imp = format!("{base}Impl");
        let erased_tr = format!("{base}Erased");
        let fdotted = forwarder_dotted(c);
        let fbinary = fdotted.replace('.', "/");
        let fshort = format!("{}$Rust", c.name().replace('.', "$"));
        let tvars = self.tvars(c)?;
        if tvars.is_empty() {
            return Err(format!(
                "`{}`: only a generic interface is implemented yet",
                entry.name
            ));
        }
        if let Some((from, e)) = self.inherited(entry)?.first() {
            return Err(format!(
                "`{}`: `{from}.{}`, inherited by an interface with type variables, not yet",
                entry.name, e.name
            ));
        }
        let bounds = Self::tvar_bounds(&tvars);
        let targs: Vec<&str> = tvars.iter().map(|t| t.0.as_str()).collect();
        let targs = targs.join(", ");
        let every: Vec<String> = tvars.iter().map(|t| format!("`{}`", t.0)).collect();
        let every = and_list(&every);

        struct M<'m> {
            m: &'m Member,
            rust: String,
            pname: String,
            java_pname: String,
            tvar: String,
            erasure: String,
            default: bool,
        }
        let mut ms = Vec::new();
        for e in &entry.members {
            let (m, _, _) = self.find(&entry.name, e)?;
            let names = param_names(e)?;
            let [p] = m.params.as_slice() else {
                return Err(format!("`{}`: one parameter is implemented yet", m.name));
            };
            let Some(tv) = tvars.iter().find(|t| p.ty.is_var(&t.0)) else {
                return Err(format!(
                    "`{}`: a parameter of a type variable only, yet",
                    m.name
                ));
            };
            ms.push(M {
                m,
                rust: rust_name(snake(&m.name)),
                pname: rust_name(snake(&names[0])),
                java_pname: names[0].clone(),
                tvar: tv.0.clone(),
                erasure: tv.1.clone(),
                default: m.has("default"),
            });
        }
        let mut items = Vec::new();

        let mut s = comment(
            0,
            "///",
            &format!(
                "`{fdotted}`, which the generator writes: a raw `{base}` whose methods forward to \
                 Rust ([`{imp}`]), after checking that what Java passes is of Rust's types."
            ),
        );
        s.push_str(&format!(
            "#[repr(transparent)]\npub struct {fwd}(Object);\n\n"
        ));
        s.push_str(&comment(
            0,
            "//",
            "SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.",
        ));
        s.push_str(&format!(
            "unsafe impl Class for {fwd} {{\n    const NAME: &'static str = \"{fbinary}\";\n    type \
             Super = Object;\n    fn cell() -> &'static ClassCell {{\n        static CELL: ClassCell = \
             ClassCell::new({fwd}::NAME);\n        &CELL\n    }}\n}}\n\n"
        ));
        s.push_str(&format!(
            "// SAFETY: itself.\nunsafe impl Is<{fwd}> for {fwd} {{}}\n"
        ));
        s.push_str(&comment(
            0,
            "//",
            &format!(
                "SAFETY: it implements `{base}`, which has no type arguments at run time: to JNI it \
                 is a `{base}<{targs}>` for every {every}, and its natives check what they are given."
            ),
        ));
        s.push_str(&format!(
            "unsafe impl<{bounds}> Is<{base}<{targs}>> for {fwd} {{}}\n\n"
        ));
        s.push_str(&format!(
            "impl Deref for {fwd} {{\n    type Target = Object;\n    fn deref(&self) -> &Object {{\n        \
             &self.0\n    }}\n}}\n"
        ));
        items.push(s);

        let mut t = comment(
            0,
            "///",
            "What the natives call: the methods with Java's erased types.",
        );
        t.push_str(&format!(
            "#[doc(hidden)]\npub trait {erased_tr}: Send + Sync + 'static {{\n"
        ));
        for m in &ms {
            t.push_str(&format!(
                "    fn {}<'l>(&self, env: &mut Env<'l>, this: &{fwd}, {}: Option<&{}>) -> Result<(), \
                 Error<'l>>;\n",
                m.rust, m.pname, m.erasure
            ));
        }
        t.push_str("}\n");
        items.push(t);
        items.push(format!(
            "impl Forwarder for {fwd} {{\n    type State = Arc<dyn {erased_tr}>;\n    fn forwarding() \
             -> &'static Forwarding<Self::State> {{\n        static F: Forwarding<Arc<dyn {erased_tr}>> \
             = Forwarding::new();\n        &F\n    }}\n}}\n"
        ));

        let doc_of = |m: &M| {
            self.doc_sig(&Bind {
                m: m.m,
                key: String::new(),
                names: vec![m.pname.clone()],
                java_names: vec![m.java_pname.clone()],
                rust: m.rust.clone(),
                call_as: "Self".into(),
                level: LEVEL_1,
                class_level: LEVEL_1,
                note: None,
                keeps_name: false,
                beside: None,
                tvars: tvars.clone(),
                in_interface: true,
                owner: String::new(),
                depth: 0,
            })
        };
        let mut t = comment(
            0,
            "///",
            &format!("Rust's implementation of `{base}<{targs}>`."),
        );
        t.push_str(&format!(
            "pub trait {imp}<{bounds}>: Send + Sync + 'static {{\n"
        ));
        let mut fns = Vec::new();
        for m in &ms {
            let sig = format!(
                "    fn {}<'l>(&self, env: &mut Env<'l>, this: &{fwd}, {}: Option<&{}>) -> Result<(), \
                 Error<'l>>",
                m.rust, m.pname, m.tvar
            );
            if m.default {
                let mut f = comment(
                    4,
                    "///",
                    &format!("`{}`: `{base}`'s unless given.", doc_of(m)),
                );
                f.push_str(&format!(
                    "{sig} {{\n        this.super_{}(env, {}.map(oxidroid_jni::up::<{}, {}>))\n    }}\n",
                    m.rust, m.pname, m.erasure, m.tvar
                ));
                fns.push(f);
            } else {
                let mut f = comment(4, "///", &format!("`{}`.", doc_of(m)));
                f.push_str(&format!("{sig};\n"));
                fns.push(f);
            }
        }
        t.push_str(&fns.join("\n"));
        t.push_str("}\n");
        items.push(t);

        let marker = if tvars.len() == 1 {
            targs.clone()
        } else {
            format!("({targs})")
        };
        let mut t = comment(
            0,
            "///",
            &format!(
                "An implementation for given {every}, as the natives call it: what Java erased, \
                 checked."
            ),
        );
        t.push_str(&format!(
            "struct Typed<{targs}, I>(I, PhantomData<fn() -> {marker}>);\n"
        ));
        items.push(t);
        let mut t = comment(
            0,
            "///",
            "`obj` as a `T`, or an error in words saying what was wanted.",
        );
        t.push_str(&format!(
            "fn checked<'a, 'l, T: Class>(env: &mut Env<'l>, obj: Option<&'a Object>, method: &str) \
             -> Result<Option<&'a T>, Error<'l>> {{\n    let Some(obj) = obj else {{ return Ok(None) \
             }};\n    match env.cast::<T, Object>(obj)? {{\n        Some(t) => Ok(Some(t)),\n        \
             None => Err(Error::WrongType(format!(\n            \"{}.{{method}} was given an object \
             that is not a {{}}\",\n            T::NAME.replace('/', \".\")\n        ))),\n    }}\n}}\n",
            entry.name
        ));
        items.push(t);
        let mut t = format!(
            "impl<{bounds}, I: {imp}<{targs}>> {erased_tr}\n    for Typed<{targs}, I>\n{{\n"
        );
        for m in &ms {
            let arg = if m.erasure == "Object" {
                m.pname.clone()
            } else {
                let first = m.pname.chars().next().unwrap_or('x');
                format!("{}.map(|{first}| &**{first})", m.pname)
            };
            t.push_str(&format!(
                "    fn {r}<'l>(&self, env: &mut Env<'l>, this: &{fwd}, {p}: Option<&{e}>) -> \
                 Result<(), Error<'l>> {{\n        let {p} = checked::<{tv}>(env, {arg}, \"{j}\")?;\n        \
                 self.0.{r}(env, this, {p})\n    }}\n",
                r = m.rust,
                p = m.pname,
                e = m.erasure,
                tv = m.tvar,
                j = m.m.name
            ));
        }
        t.push_str("}\n");
        items.push(t);

        let abstracts: Vec<&M> = ms.iter().filter(|m| !m.default).collect();
        let defaults: Vec<&M> = ms.iter().filter(|m| m.default).collect();
        let mut v = format!("impl {fwd} {{\n");
        let mut fns = Vec::new();
        let mut f = comment(
            4,
            "///",
            &format!("A new `{fshort}` whose methods are `state`'s, as an `{base}<{targs}>`."),
        );
        f.push_str(&format!(
            "    #[allow(clippy::new_ret_no_self)]\n    pub fn new<'l, {bounds}>(env: &mut Env<'l>, \
             state: impl {imp}<{targs}>) -> Result<Local<'l, {base}<{targs}>>, Error<'l>> {{\n        \
             let made =\n            oxidroid_jni::handle::make::<{fwd}>(env, Arc::new(Typed(state, \
             PhantomData)))?;\n        Ok(Local::up(made))\n    }}\n"
        ));
        fns.push(f);
        if let [one] = abstracts.as_slice() {
            let dflt: Vec<String> = defaults.iter().map(|d| format!("`{}`", d.m.name)).collect();
            let tail = if dflt.is_empty() {
                String::new()
            } else {
                format!(
                    ", and whose {} {} the interface's default{}",
                    and_list(&dflt),
                    if dflt.len() == 1 { "is" } else { "are" },
                    if dflt.len() == 1 { "" } else { "s" }
                )
            };
            let mut f = comment(
                4,
                "///",
                &format!(
                    "A new `{fshort}` whose one abstract method, `{}`, is `f`{tail}.",
                    one.m.name
                ),
            );
            f.push_str(&format!(
                "    pub fn from_fn<'l, {bounds}, F>(env: &mut Env<'l>, f: F) -> Result<Local<'l, \
                 {base}<{targs}>>, Error<'l>>\n    where\n        F: for<'i> Fn(&mut Env<'i>, \
                 Option<&{}>) -> Result<(), Error<'i>> + Send + Sync + 'static,\n    {{\n        \
                 Self::new(env, {}(f))\n    }}\n",
                one.tvar,
                fn_struct(&one.m.name)
            ));
            fns.push(f);
        }
        for d in &defaults {
            let erased_args: Vec<String> = tvars.iter().map(|t| t.1.clone()).collect();
            let erased_args = erased_args.join(", ");
            let mut f = comment(
                4,
                "///",
                &format!(
                    "`{base}.super.{}({})`: the interface's default.",
                    d.m.name, d.java_pname
                ),
            );
            f.push_str(&format!(
                "    pub fn super_{r}<'l>(&self, env: &mut Env<'l>, {p}: Option<&{e}>) -> Result<(), \
                 Error<'l>> {{\n        static M: Method = Method::new(\"{j}\");\n        let this: \
                 &{base}<{erased_args}> = oxidroid_jni::up(self);\n        \
                 env.call_nonvirtual::<{base}<{erased_args}>, _, _>(\n            this,\n            \
                 &M,\n            (Erased::<{e}>::new({p}),),\n        )\n    }}\n",
                r = d.rust,
                p = d.pname,
                e = d.erasure,
                j = d.m.name
            ));
            fns.push(f);
        }
        v.push_str(&fns.join("\n"));
        v.push_str("}\n");
        items.push(v);

        if entry.answers {
            let (Some(res), Some(err)) = (abstracts.first(), defaults.first()) else {
                return Err(format!(
                    "`{}` answers: one abstract and one default method",
                    entry.name
                ));
            };
            let mut t = comment(
                0,
                "///",
                &format!(
                    "What an answer by `{base}` is: the result, or the error, each as Java gave it \
                     (null is `None`)."
                ),
            );
            let (r, e) = (&res.tvar, &err.tvar);
            t.push_str(&format!(
                "pub type Outcome<{r}, {e}> = Result<Option<Global<{r}>>, Option<Global<{e}>>>;\n"
            ));
            items.push(t);
            let mut t = comment(
                0,
                "///",
                &format!(
                    "An `{base}` that gives its first answer to a future, then closes itself: what \
                     `_async` methods pass."
                ),
            );
            t.push_str(&format!(
                "pub(crate) struct Once<{bounds}>(Mutex<Option<Answerer<Outcome<{targs}>>>>);\n"
            ));
            items.push(t);
            items.push(format!(
                "impl<{bounds}> Once<{targs}> {{\n    pub(crate) fn new(answerer: \
                 Answerer<Outcome<{targs}>>) -> Self {{\n        Self(Mutex::new(Some(answerer)))\n    \
                 }}\n\n    fn give<'l>(&self, env: &mut Env<'l>, this: &{fwd}, outcome: \
                 Outcome<{targs}>) -> Result<(), Error<'l>> {{\n        let answerer = \
                 self.0.lock().unwrap_or_else(|p| p.into_inner()).take();\n        if let Some(a) = \
                 answerer {{\n            a.give(outcome);\n        }}\n        \
                 oxidroid_jni::handle::close(env, this)?;\n        Ok(())\n    }}\n}}\n"
            ));
            let mut t = format!("impl<{bounds}> {imp}<{targs}> for Once<{targs}> {{\n");
            for (m, wrap) in [(res, "Ok"), (err, "Err")] {
                t.push_str(&format!(
                    "    fn {r}<'l>(&self, env: &mut Env<'l>, this: &{fwd}, {p}: Option<&{tv}>) -> \
                     Result<(), Error<'l>> {{\n        let {p} = {p}.map(|{c}| Global::new(env, \
                     {c})).transpose()?;\n        self.give(env, this, {wrap}({p}))\n    }}\n",
                    r = m.rust,
                    p = m.pname,
                    tv = m.tvar,
                    c = m.pname.chars().next().unwrap_or('x')
                ));
            }
            t.push_str("}\n");
            items.push(t);
        }

        // Natives (rule 19).
        let mut first = true;
        for m in &ms {
            let what = a_type(&simple(&self.java_of(&m.erasure)));
            let refs = format!("; `{}` is {what} or null", m.pname);
            let (safety, inner) = if first {
                (
                    format!("Called by Java only, as that native method of `{fdotted}`{refs}."),
                    format!(
                        "SAFETY: Java calls this with its environment, on an instance of \
                         `{fdotted}`{refs}."
                    ),
                )
            } else {
                (format!("As above{refs}."), "SAFETY: as above.".to_string())
            };
            let mut f = String::new();
            if first {
                f.push_str(&comment(
                    0,
                    "//",
                    &format!(
                        "The natives of `{fdotted}`: each finds the state and calls it; once it is \
                         closed, {}",
                        if abstracts.is_empty() {
                            "every one runs the one it overrides (none is abstract)."
                        } else {
                            "an abstract one is refused in words and every other runs the one it \
                             overrides."
                        }
                    ),
                ));
                f.push('\n');
            }
            first = false;
            f.push_str(&comment(
                0,
                "///",
                &format!(
                    "`public native void {}({})`.\n\n# Safety\n{safety}",
                    m.m.name,
                    simple(&self.java_of(&m.erasure))
                ),
            ));
            let none = if m.default {
                format!("this.super_{}(env, {})", m.rust, m.pname)
            } else {
                format!("Err(Error::Closed(\"{fdotted}.{}\"))", m.m.name)
            };
            f.push_str(&format!(
                "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn Java_{}_{}(env: *mut JNIEnv, this: \
                 jobject, {p}: jobject) {{\n{}    unsafe {{\n        let this = \
                 oxidroid_jni::native::this::<{fwd}>(&this);\n        let {p} = \
                 oxidroid_jni::native::arg::<{e}>(&{p});\n        oxidroid_jni::native::callback(env, \"{iface}.{j}\", |env| match \
                 oxidroid_jni::handle::state(env, this)? {{\n            Some(its) => its.{r}(env, this, {p}),\n            \
                 None => {none},\n        }})\n    }}\n}}\n",
                mangle(&fbinary),
                mangle(&m.m.name),
                comment(4, "//", &inner),
                p = m.pname,
                e = m.erasure,
                r = m.rust,
                iface = entry.name,
                j = m.m.name
            ));
            items.push(f);
        }

        if let [one] = abstracts.as_slice() {
            let st = fn_struct(&one.m.name);
            let mut t = comment(
                0,
                "///",
                &format!(
                    "A closure as the one abstract method of `{base}`: what [`{fwd}::from_fn`] makes."
                ),
            );
            t.push_str(&format!("struct {st}<F>(F);\n"));
            items.push(t);
            items.push(format!(
                "impl<{bounds}, F> {imp}<{targs}> for {st}<F>\nwhere\n    F: for<'i> Fn(&mut Env<'i>, \
                 Option<&{tv}>) -> Result<(), Error<'i>> + Send + Sync + 'static,\n{{\n    fn {r}<'l>(\n        \
                 &self,\n        env: &mut Env<'l>,\n        _this: &{fwd},\n        {p}: Option<&{tv}>,\n    \
                 ) -> Result<(), Error<'l>> {{\n        (self.0)(env, {p})\n    }}\n}}\n",
                tv = one.tvar,
                r = one.rust,
                p = one.pname
            ));
        }
        Ok(items)
    }

    /// The methods an interface Rust implements asks for beyond those its entry names: the abstract
    /// ones of the interfaces it extends, each with the interface that declares it and its entry there.
    /// One that a default method of a nearer interface answers is not asked for. One that is bound
    /// nowhere is refused: on a device its call would be an `AbstractMethodError`.
    fn inherited(&self, entry: &ClassEntry) -> Result<Vec<(String, MemberEntry)>, String> {
        let up = self.model.super_interfaces(&entry.name);
        let mut each: Vec<(String, Vec<(String, &Member)>)> = Vec::new();
        for d in std::iter::once(&entry.name).chain(&up) {
            for (key, m) in self.model.classes.get(d).iter().flat_map(|c| &c.members) {
                let params: Vec<String> = m.params.iter().map(|p| p.simple()).collect();
                if !m.of_each() || crate::model::objects(&m.name, &params) {
                    continue;
                }
                // The result is left out: a nearer declaration may narrow it.
                let key = key.split(')').next().unwrap_or(key);
                match each.iter_mut().find(|(k, _)| k == key) {
                    Some((_, declared)) => declared.push((d.clone(), m)),
                    None => each.push((key.to_string(), vec![(d.clone(), m)])),
                }
            }
        }
        let extends = |a: &str, b: &str| self.model.super_interfaces(a).iter().any(|s| s == b);
        let mut out = Vec::new();
        for (_, declared) in each {
            let near = crate::model::nearest(declared, extends);
            let Some((from, m)) = near.into_iter().find(|(_, m)| !m.has("default")) else {
                continue;
            };
            let names = |of: &ClassEntry, e: &&MemberEntry| {
                self.find(&of.name, e)
                    .is_ok_and(|(x, _, _)| std::ptr::eq(x, m))
            };
            if entry.members.iter().any(|e| names(entry, &e)) {
                continue;
            }
            let there = self.list.classes.iter().find(|c| c.name == from);
            let bound = there.and_then(|c| c.members.iter().find(|e| names(c, e)));
            let Some(e) = bound else {
                let (name, of) = (&m.name, &entry.name);
                return Err(format!(
                    "`{of}` is implemented, and `{from}.{name}` is abstract and not bound: name it \
                     (`member {name}(...)`) on either"
                ));
            };
            out.push((from, e.clone()));
        }
        Ok(out)
    }

    /// The forwarder of an interface with no type variables (rule 16): its state is Rust's
    /// implementation itself, what Java passes is of the declared classes or primitive (rule 29),
    /// and a method may return an object (its native is `oxidroid_jni::native::object`) or a primitive
    /// (`oxidroid_jni::native::call`). A default method the
    /// list names is Rust's to give as any other; one it does not name stays the interface's own.
    fn plain_interface_forwarder(
        &self,
        entry: &ClassEntry,
        c: &ClassDecl,
    ) -> Result<Vec<String>, String> {
        let base = &self.bound[&entry.name];
        let fwd = format!("{base}Rust");
        let imp = format!("{base}Impl");
        let fdotted = forwarder_dotted(c);
        let fbinary = fdotted.replace('.', "/");
        let fshort = format!("{}$Rust", c.name().replace('.', "$"));
        let shown = c.name();

        struct M<'m> {
            m: &'m Member,
            b: Bind<'m>,
            params: Vec<(String, String)>,
            /// Per parameter, its primitive Rust type, or `None` for an object.
            prims: Vec<Option<&'static str>>,
            ret: String,
            object: bool,
            /// The JNI type of a primitive result.
            gives: Option<&'static str>,
            non_null: bool,
        }
        let mut ms = Vec::new();
        let inherited = self.inherited(entry)?;
        let own = entry.members.iter().map(|e| (&entry.name, e));
        for (on, e) in own.chain(inherited.iter().map(|(on, e)| (on, e))) {
            let (m, _, _) = self.find(on, e)?;
            let names = param_names(e)?;
            let mut params = Vec::new();
            let mut prims = Vec::new();
            for (p, n) in m.params.iter().zip(&names) {
                let prim = primitive(&p.ty);
                let ty = match prim {
                    Some(t) => t.to_string(),
                    // With its type arguments where it has them (`Consumer<Boolean>`).
                    None => self
                        .rust_type(&p.ty, &[])
                        .or_else(|_| self.rust_type(&raw(&p.ty), &[]))?,
                };
                params.push((rust_name(snake(n)), ty));
                prims.push(prim);
            }
            let ret = self.ret_type(m, &[])?;
            let object = ret.starts_with("Option<Local") || ret.starts_with("Local<");
            let non_null = ret.starts_with("Local<");
            let gives = m
                .returns
                .as_ref()
                .filter(|ty| primitive(ty).is_some())
                .map(jni_type);
            ms.push(M {
                m,
                b: Bind {
                    m,
                    key: String::new(),
                    names: names.iter().map(|n| rust_name(snake(n))).collect(),
                    java_names: names,
                    rust: rust_name(snake(&m.name)),
                    call_as: "Self".into(),
                    level: LEVEL_1,
                    class_level: LEVEL_1,
                    note: None,
                    keeps_name: false,
                    beside: None,
                    tvars: Vec::new(),
                    in_interface: true,
                    owner: entry.name.clone(),
                    depth: 0,
                },
                params,
                prims,
                ret,
                object,
                gives,
                non_null,
            });
        }
        let mut items = Vec::new();

        let mut s = comment(
            0,
            "///",
            &format!(
                "`{fdotted}`, which the generator writes: a raw `{base}` whose methods forward to \
                 Rust ([`{imp}`])."
            ),
        );
        s.push_str(&format!(
            "#[repr(transparent)]\npub struct {fwd}(Object);\n\n"
        ));
        s.push_str(&comment(
            0,
            "//",
            "SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.",
        ));
        s.push_str(&format!(
            "unsafe impl Class for {fwd} {{\n    const NAME: &'static str = \"{fbinary}\";\n    type \
             Super = Object;\n    fn cell() -> &'static ClassCell {{\n        static CELL: ClassCell = \
             ClassCell::new({fwd}::NAME);\n        &CELL\n    }}\n}}\n\n"
        ));
        s.push_str(&format!(
            "// SAFETY: itself.\nunsafe impl Is<{fwd}> for {fwd} {{}}\n// SAFETY: it implements \
             `{shown}`.\nunsafe impl Is<{base}> for {fwd} {{}}\n\n"
        ));
        s.push_str(&format!(
            "impl Deref for {fwd} {{\n    type Target = Object;\n    fn deref(&self) -> &Object {{\n        \
             &self.0\n    }}\n}}\n"
        ));
        items.push(s);
        items.push(format!(
            "impl Forwarder for {fwd} {{\n    type State = Arc<dyn {imp}>;\n    fn forwarding() -> \
             &'static Forwarding<Self::State> {{\n        static F: Forwarding<Arc<dyn {imp}>> = \
             Forwarding::new();\n        &F\n    }}\n}}\n"
        ));

        let sig = |m: &M, this: &str| {
            let ps: Vec<String> = m
                .params
                .iter()
                .zip(&m.prims)
                .map(|((n, t), p)| match p {
                    Some(_) => format!(", {n}: {t}"),
                    None => format!(", {n}: Option<&{t}>"),
                })
                .collect();
            format!(
                "fn {}<'l>(&self, env: &mut Env<'l>, {this}: &{fwd}{}) -> Result<{}, Error<'l>>",
                m.b.rust,
                ps.concat(),
                m.ret
            )
        };
        let mut t = comment(0, "///", &format!("Rust's implementation of `{shown}`."));
        t.push_str(&format!("pub trait {imp}: Send + Sync + 'static {{\n"));
        let mut fns = Vec::new();
        for m in &ms {
            let mut f = comment(4, "///", &format!("`{}`.", self.doc_sig(&m.b)));
            f.push_str(&format!("    {};\n", sig(m, "this")));
            fns.push(f);
        }
        t.push_str(&fns.join("\n"));
        t.push_str("}\n");
        items.push(t);

        let mut v = format!("impl {fwd} {{\n");
        let mut f = comment(
            4,
            "///",
            &format!("A new `{fshort}` whose methods are `state`'s, as a `{base}`."),
        );
        f.push_str(&format!(
            "    #[allow(clippy::new_ret_no_self)]\n    pub fn new<'l>(env: &mut Env<'l>, state: impl \
             {imp}) -> Result<Local<'l, {base}>, Error<'l>> {{\n        let made = \
             oxidroid_jni::handle::make::<{fwd}>(env, Arc::new(state))?;\n        Ok(Local::up(made))\n    \
             }}\n"
        ));
        let one = match ms.as_slice() {
            [one] => Some(one),
            _ => None,
        };
        if let Some(one) = one {
            let ps: Vec<String> = one
                .params
                .iter()
                .zip(&one.prims)
                .map(|((_, t), p)| match p {
                    Some(_) => format!(", {t}"),
                    None => format!(", Option<&{t}>"),
                })
                .collect();
            let ret_i = one.ret.replace("'l", "'i");
            f.push('\n');
            f.push_str(&comment(
                4,
                "///",
                &format!(
                    "A new `{fshort}` whose one method, `{}`, is `f`.",
                    one.m.name
                ),
            ));
            f.push_str(&format!(
                "    pub fn from_fn<'l, F>(env: &mut Env<'l>, f: F) -> Result<Local<'l, {base}>, \
                 Error<'l>>\n    where\n        F: for<'i> Fn(&mut Env<'i>{}) -> Result<{ret_i}, \
                 Error<'i>> + Send + Sync + 'static,\n    {{\n        Self::new(env, {}(f))\n    }}\n",
                ps.concat(),
                fn_struct(&one.m.name)
            ));
        }
        v.push_str(&f);
        v.push_str("}\n");
        items.push(v);

        // Natives (rule 19).
        let mut first = true;
        for m in &ms {
            let refs: Vec<String> = m
                .params
                .iter()
                .zip(&m.m.params)
                .zip(&m.prims)
                .filter(|(_, prim)| prim.is_none())
                .map(|(((n, _), p), _)| format!("`{n}` {} or null", a_type(&simple_java(&p.ty))))
                .collect();
            let refs = if refs.is_empty() {
                String::new()
            } else {
                format!("; {}", and_list(&refs))
            };
            let (safety, inner) = if first {
                (
                    format!("Called by Java only, as that native method of `{fdotted}`{refs}."),
                    format!(
                        "SAFETY: Java calls this with its environment, on an instance of \
                         `{fdotted}`{refs}."
                    ),
                )
            } else {
                (format!("As above{refs}."), "SAFETY: as above.".to_string())
            };
            let mut f = String::new();
            if first {
                f.push_str(&comment(
                    0,
                    "//",
                    &format!(
                        "The natives of `{fdotted}`: each finds the state and calls it; once it is \
                         closed, each is refused in words."
                    ),
                ));
                f.push('\n');
            }
            first = false;
            let java_ret =
                m.m.returns
                    .as_ref()
                    .map(simple_java)
                    .unwrap_or_else(|| "void".into());
            let java_params: Vec<String> = m.m.params.iter().map(|p| simple_java(&p.ty)).collect();
            f.push_str(&comment(
                0,
                "///",
                &format!(
                    "`public native {java_ret} {}({})`.\n\n# Safety\n{safety}",
                    m.m.name,
                    java_params.join(", ")
                ),
            ));
            // A primitive is passed as JNI's own type (a `jboolean` is a byte, read as `!= 0`).
            let raw_params: Vec<String> = m
                .params
                .iter()
                .zip(&m.prims)
                .map(|((n, _), p)| match p {
                    Some("bool") => format!(", {n}: jboolean"),
                    Some(t) => format!(", {n}: {t}"),
                    None => format!(", {n}: jobject"),
                })
                .collect();
            let views: Vec<String> = m
                .params
                .iter()
                .zip(&m.prims)
                .filter_map(|((n, t), p)| match p {
                    Some("bool") => Some(format!("        let {n} = {n} != 0;\n")),
                    Some(_) => None,
                    None => Some(format!(
                        "        let {n} = oxidroid_jni::native::arg::<{t}>(&{n});\n"
                    )),
                })
                .collect();
            let args: Vec<String> = m.params.iter().map(|(n, _)| format!(", {n}")).collect();
            // Rule 33: a `void` callback says its failure and returns; one with a result throws.
            let (ret, body) = if m.object {
                (
                    " -> jobject".to_string(),
                    "oxidroid_jni::native::object(env, ".to_string(),
                )
            } else if let Some(gives) = m.gives {
                (
                    format!(" -> {gives}"),
                    "oxidroid_jni::native::call(env, ".to_string(),
                )
            } else {
                (
                    String::new(),
                    format!(
                        "oxidroid_jni::native::callback(env, \"{}.{}\", ",
                        entry.name, m.m.name
                    ),
                )
            };
            f.push_str(&format!(
                "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn Java_{}_{}(env: *mut JNIEnv, this: \
                 jobject{}){ret} {{\n{}    unsafe {{\n        let this = \
                 oxidroid_jni::native::this::<{fwd}>(&this);\n{}        {body}|env| match \
                 oxidroid_jni::handle::state(env, this)? {{\n            Some(its) => its.{r}(env, this{}){some},\n            \
                 None => Err(Error::Closed(\"{fdotted}.{j}\")),\n        }})\n    }}\n}}\n",
                mangle(&fbinary),
                mangle(&m.m.name),
                raw_params.concat(),
                comment(4, "//", &inner),
                views.concat(),
                args.concat(),
                r = m.b.rust,
                j = m.m.name,
                some = if m.non_null { ".map(Some)" } else { "" },
            ));
            items.push(f);
        }

        if let Some(one) = one {
            let st = fn_struct(&one.m.name);
            let mut t = comment(
                0,
                "///",
                &format!(
                    "A closure as the one method of `{shown}`: what [`{fwd}::from_fn`] makes."
                ),
            );
            t.push_str(&format!("struct {st}<F>(F);\n"));
            items.push(t);
            let ps: Vec<String> = one
                .params
                .iter()
                .zip(&one.prims)
                .map(|((_, t), p)| match p {
                    Some(_) => format!(", {t}"),
                    None => format!(", Option<&{t}>"),
                })
                .collect();
            let names: Vec<String> = one.params.iter().map(|(n, _)| format!(", {n}")).collect();
            items.push(format!(
                "impl<F> {imp} for {st}<F>\nwhere\n    F: for<'i> Fn(&mut Env<'i>{}) -> Result<{}, \
                 Error<'i>> + Send + Sync + 'static,\n{{\n    {} {{\n        (self.0)(env{})\n    \
                 }}\n}}\n",
                ps.concat(),
                one.ret.replace("'l", "'i"),
                sig(one, "_this"),
                names.concat()
            ));
        }
        Ok(items)
    }

    /// The dotted Java name of an erasure given by its Rust name (`Object`, `Throwable`).
    fn java_of(&self, rust: &str) -> String {
        self.bound
            .iter()
            .find(|(_, r)| r.as_str() == rust)
            .map(|(d, _)| d.clone())
            .unwrap_or_else(|| rust.to_string())
    }
}

/// `Some(&callback)` style tuple of call arguments: `()`, `(a,)`, `(a, b)`.
fn tuple(args: &[String]) -> String {
    match args {
        [] => "()".into(),
        [one] => format!("({one},)"),
        many => format!("({})", many.join(", ")),
    }
}

/// `OnCreateCalled` of `onCreate`.
fn called_token(name: &str) -> String {
    let mut c = name.chars();
    let first = c
        .next()
        .map(|f| f.to_uppercase().collect::<String>())
        .unwrap_or_default();
    format!("{first}{}Called", c.as_str())
}

/// `OnResult` of `onResult`: the closure's struct.
fn fn_struct(name: &str) -> String {
    let mut c = name.chars();
    let first = c
        .next()
        .map(|f| f.to_uppercase().collect::<String>())
        .unwrap_or_default();
    format!("{first}{}", c.as_str())
}

/// The parameters' names a list entry gives.
fn param_names(e: &MemberEntry) -> Result<Vec<String>, String> {
    Ok(e.params
        .as_ref()
        .ok_or_else(|| format!("`{}` has no parameter list", e.name))?
        .iter()
        .map(|(_, n)| n.clone())
        .collect())
}

/// Rule 8: within a class, the overload declared highest up the tree, then the one the list says
/// `keeps-name` of, then of the earliest level (then fewest parameters, then descriptor order)
/// keeps the name; every other is
/// `<name>_<parameter types>`. An overload a subclass adds beside one a bound ancestor binds, or
/// beside one an unbound ancestor declares, is always suffixed; an override (the same name and
/// descriptor as an ancestor's) keeps the name. A constructor's name is `new`.
fn name_overloads(
    binds: &mut [Bind],
    inherited: &BTreeSet<(String, String)>,
    key: impl Fn(&Bind) -> String,
) {
    let base_of = |b: &Bind| {
        if b.m.kind == MemberKind::Ctor {
            "new".to_string()
        } else {
            rust_name(snake(&b.m.name))
        }
    };
    let mut by_name: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, b) in binds.iter().enumerate() {
        by_name.entry(base_of(b)).or_default().push(i);
    }
    for (base, idx) in by_name {
        let mut order: Vec<(std::cmp::Reverse<usize>, bool, Level, usize, String, usize)> = idx
            .iter()
            .map(|&i| {
                let b = &binds[i];
                (
                    std::cmp::Reverse(b.depth),
                    !b.keeps_name,
                    b.level,
                    b.m.params.len(),
                    key(b),
                    i,
                )
            })
            .collect();
        order.sort();
        for (n, (_, _, _, _, k, i)) in order.into_iter().enumerate() {
            let java = binds[i].m.name.clone();
            let overrides = inherited.contains(&(java.clone(), k));
            let beside_inherited = inherited.iter().any(|(name, _)| *name == java);
            let keep = overrides || (n == 0 && !beside_inherited);
            binds[i].rust = if keep {
                base.clone()
            } else {
                let suffix: Vec<String> = binds[i]
                    .m
                    .params
                    .iter()
                    // An array by its element, in the plural: `byte[]` as `bytes`.
                    .map(|p| snake(&p.simple().replace("[]", "s")))
                    .collect();
                format!("{base}_{}", suffix.join("_"))
            };
        }
    }
}

/// `a type` in words: `an object` for `Object`, else ``a `T` ``.
fn a_type(java_simple: &str) -> String {
    if java_simple == "Object" {
        "an object".into()
    } else {
        format!("{} `{java_simple}`", article(java_simple))
    }
}

/// The article a class's name takes as English reads it: `an Intent`, `a Service`, `a Uri` (a
/// name that starts with U is read as "you").
fn article(name: &str) -> &'static str {
    match name.chars().next() {
        Some('A' | 'E' | 'I' | 'O') => "an",
        _ => "a",
    }
}

/// The JNI type of a primitive parameter.
fn jni_type(ty: &Type) -> &'static str {
    match ty.base() {
        Some(Base::Long) => "jlong",
        Some(Base::Boolean) => "jboolean",
        _ => "jint",
    }
}

/// Rust's primitive for a Java one (`void` is none).
fn primitive(ty: &Type) -> Option<&'static str> {
    Some(match ty.base()? {
        Base::Int => "i32",
        Base::Long => "i64",
        Base::Boolean => "bool",
        Base::Byte => "i8",
        Base::Short => "i16",
        Base::Char => "u16",
        Base::Float => "f32",
        Base::Double => "f64",
        Base::Void => return None,
    })
}

/// Whether `ty` is `Class<T>` of the type variable `t`.
fn class_of(ty: &Type, t: &str) -> bool {
    match ty {
        Type::Class { binary, args } => {
            binary == "java/lang/Class"
                && matches!(args.as_slice(), [crate::model::Arg::Is(v)] if v.is_var(t))
        }
        _ => false,
    }
}

/// A class type without its type arguments.
fn raw(ty: &Type) -> Type {
    match ty {
        Type::Class { binary, .. } => Type::Class {
            binary: binary.clone(),
            args: Vec::new(),
        },
        other => other.clone(),
    }
}

/// The simple name of a dotted class name (`ContextWrapper`).
fn simple_of(dotted: &str) -> String {
    dotted.rsplit('.').next().unwrap_or(dotted).to_string()
}

/// A Java type as a native's declaration writes it: simple, generics erased.
fn simple_java(ty: &Type) -> String {
    match ty {
        Type::Base(b) => b.java().into(),
        other => simple(&other.java()),
    }
}

/// `WindowInsetsType` of `WindowInsets.Type`, `ManifestPermission` of `Manifest.permission`: the
/// names of a nested class, outer first, each with its first letter upper case.
fn rust_type_name(name: &str) -> String {
    name.split('.')
        .map(|part| {
            let mut cs = part.chars();
            cs.next()
                .map(|c| c.to_uppercase().chain(cs).collect::<String>())
                .unwrap_or_default()
        })
        .collect()
}

/// Whether `ty` is `byte[]` (rule 34): bound as oxidroid_jni's `ByteArray`, not as an array of rule 25.
fn is_byte_array(ty: &Type) -> bool {
    matches!(ty, Type::Array(e) if matches!(**e, Type::Base(Base::Byte)))
}

/// `rust.android.app.Application$Rust` of `android.app.Application`.
fn forwarder_dotted(c: &ClassDecl) -> String {
    format!("rust.{}.{}$Rust", c.package(), c.name().replace('.', "$"))
}

/// The module and file of a class's own file.
fn class_file(package: &str, rust: &str) -> (String, String) {
    (
        format!("crate::{}", package.replace('.', "::")),
        format!("{}/{}.rs", package.replace('.', "/"), snake(rust)),
    )
}

/// The module and file of a package that is one file.
fn package_file(package: &str) -> (String, String) {
    (
        format!("crate::{}", package.replace('.', "::")),
        format!("{}.rs", package.replace('.', "/")),
    )
}

/// `activity` of `android/app/activity.rs`.
fn file_stem(file: &str) -> &str {
    let name = file.rsplit('/').next().unwrap_or(file);
    name.strip_suffix(".rs").unwrap_or(name)
}

/// The identifiers code uses, comments and strings left out.
fn used_words(code: &str) -> BTreeSet<&str> {
    let mut out = BTreeSet::new();
    for line in code.lines() {
        let t = line.trim_start();
        if t.starts_with("//") {
            continue;
        }
        let mut in_str = false;
        let mut start = None;
        for (i, c) in line.char_indices() {
            if c == '"' {
                in_str = !in_str;
            }
            let word = !in_str && (c.is_alphanumeric() || c == '_');
            match (word, start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    out.insert(&line[s..i]);
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(s) = start {
            out.insert(&line[s..]);
        }
    }
    out
}

/// A constant's Rust name: Java's when it is upper case already (`ACTION_VIEW`), else in upper
/// snake case (`stat_sys_upload`, a resource id of `R.drawable`, is `STAT_SYS_UPLOAD`).
fn const_name(name: &str) -> String {
    if name.chars().any(char::is_lowercase) {
        snake(name).to_uppercase()
    } else {
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nested_class_named_outer_first() {
        assert_eq!(rust_type_name("WindowInsets.Type"), "WindowInsetsType");
        assert_eq!(rust_type_name("Manifest.permission"), "ManifestPermission");
        assert_eq!(rust_type_name("R.drawable"), "RDrawable");
        assert_eq!(rust_type_name("Bundle"), "Bundle");
    }

    #[test]
    fn a_constant_named_in_upper_case() {
        assert_eq!(const_name("ACTION_VIEW"), "ACTION_VIEW");
        assert_eq!(const_name("stat_sys_upload"), "STAT_SYS_UPLOAD");
    }

    #[test]
    fn an_article_as_english_reads_it() {
        assert_eq!(a_type("Intent"), "an `Intent`");
        assert_eq!(a_type("Context"), "a `Context`");
        assert_eq!(a_type("Uri"), "a `Uri`");
        assert_eq!(a_type("Object"), "an object");
    }

    /// A model written by hand: `Thing` extends `Base`, which had `go()` before it; `pick` has a
    /// type variable of its own (the first finding).
    const MODEL: &str = "oxidroid-bindgen model 2
licence 00 a/NOTICE a test's
class a/b/Base class 1
  modifiers public
  levels go()V 30
class a/b/Thing class 1
  modifiers public
  extends La/b/Base;
  member go()V 30
    modifiers public
    returns V
  member pick(Ljava/lang/Class;)Ljava/lang/String; 26-flagged
    modifiers public
    tvar T Ljava/lang/String;
    returns TT;
    param Ljava/lang/Class<TT;>;
      annotation @NonNull
  member stop()V 1
    modifiers public final
    returns V
class java/lang/Object class 1
  modifiers public
";

    fn files(list: &str) -> Result<BTreeMap<String, String>, String> {
        let m = crate::form::read(MODEL)?;
        let l = List::parse(list)?;
        Gen::new(&m, &l)?.files()
    }

    fn thing(list: &str) -> String {
        let f = files(list).unwrap();
        f.get("a/b/thing.rs")
            .cloned()
            .unwrap_or_else(|| panic!("no a/b/thing.rs in {:?}", f.keys()))
    }

    const LIST: &str = "min-sdk 24

class a.b.Thing
  note : a thing.
  member go()
  member pick(Class<T> of)
  member stop()
";

    /// The emitter reads the model and the list only: a class, its module, its methods.
    #[test]
    fn a_class_from_a_hand_written_model() {
        let f = files(LIST).unwrap();
        assert_eq!(
            f.keys().map(String::as_str).collect::<Vec<_>>(),
            ["a/b/mod.rs", "a/b/thing.rs", "a/mod.rs"]
        );
        let t = thing(LIST);
        assert!(t.contains("pub struct Thing(Object);"), "{t}");
        assert!(
            t.contains("const NAME: &'static str = \"a/b/Thing\";"),
            "{t}"
        );
        assert!(t.contains("pub fn stop<'l>"), "{t}");
    }

    /// A member newer than its class says its level, and past `min-sdk` the call is guarded; one
    /// behind a flag says what a device whose flag is off answers.
    #[test]
    fn a_member_says_its_level() {
        let t = thing(LIST);
        let go = &t[t.find("`public void go()`").expect(&t)..];
        let go = &go[..go.find("pub fn").expect(go)];
        assert!(
            go.contains("added in API level 30: on a device below it, [`Error::Newer`]."),
            "{go}"
        );
        let pick = &t[t.find("T pick(").expect(&t)..];
        let pick: Vec<&str> = pick[..pick.find("pub fn").expect(pick)]
            .split([' ', '\n'])
            .filter(|w| !w.is_empty() && *w != "///")
            .collect();
        assert!(
            pick.join(" ").contains(
                "level 26, behind a flag there: on a device below it, [`Error::Newer`], and on one \
                           whose flag is off, [`Error::Missing`]"
            ),
            "{pick:?}"
        );
        let stop = &t[t.find("`public final void stop()`").expect(&t)..];
        let stop = &stop[..stop.find("pub fn").expect(stop)];
        assert!(!stop.contains("dded in"), "{stop}");
    }

    /// Below the model's oldest text no guard can be written: refused, not guessed.
    #[test]
    fn a_min_sdk_below_the_oldest_text_is_refused() {
        let m = MODEL.replace("licence", "source 26 a.txt 1 00 https://a/b\nlicence");
        let m = crate::form::read(&m).unwrap();
        let e = Gen::new(&m, &List::parse(LIST).unwrap())
            .map(|_| ())
            .unwrap_err();
        assert!(e.contains("`min-sdk 24` is below"), "{e}");
        let l = List::parse(&LIST.replace("24", "26")).unwrap();
        assert!(Gen::new(&m, &l).is_ok());
    }

    /// The first finding: a method's own type variable goes as its bound (`String`), the method's
    /// key with it.
    #[test]
    fn a_method_s_own_type_variable_goes_as_its_bound() {
        let t = thing(LIST);
        let pick = &t[t.find("<T extends String> T pick").expect(&t)..];
        let pick = &pick[..pick.find("\n    }\n").expect(pick)];
        assert!(pick.contains("T: Is<JString>"), "{pick}");
        assert!(
            pick.contains("let of: Option<Local<'l, JString>>"),
            "{pick}"
        );
    }

    /// Rule 32 (`List.get(I)Landroid/telecom/CallEndpoint;` is in no runtime): what a
    /// method of a generic class returns or takes as the class's type variable goes as its erasure,
    /// and a bound the list does not bind is refused rather than erased to `Object`.
    #[test]
    fn a_class_s_type_variable_goes_as_its_erasure() {
        let model = |bound: &str| {
            format!(
                "oxidroid-bindgen model 2
licence 00 a/NOTICE a test's
class a/b/Base class 1
  modifiers public
class a/b/Box interface 1
  modifiers public
  tvar E {bound}
  member get(I){bound} 1
    modifiers public
    returns TE;
    param I
  member put({bound})V 1
    modifiers public
    returns V
    param TE;
class java/lang/Object class 1
  modifiers public
"
            )
        };
        let list = "min-sdk 24\n\nclass a.b.Box\n  note : a box.\n  member get(int i)\n  member put(E e)\n";
        let m = crate::form::read(&model("Ljava/lang/Object;")).unwrap();
        let f = Gen::new(&m, &List::parse(list).unwrap())
            .unwrap()
            .files()
            .unwrap();
        let b = &f["a/b/box.rs"];
        assert!(
            b.contains(
                "let value: Option<Local<'l, Object>> = env.call::<Self, _, _>(self, &M, (i,))?;"
            ),
            "{b}"
        );
        assert!(
            b.contains("env.checked::<E, Object>(value, \"a.b.Box.get\")"),
            "{b}"
        );
        assert!(b.contains("(Erased::<Object>::new(e),)"), "{b}");
        let m = crate::form::read(&model("La/b/Base;")).unwrap();
        let e = Gen::new(&m, &List::parse(list).unwrap())
            .and_then(|g| g.files())
            .unwrap_err();
        assert!(
            e.contains("bounded by `a.b.Base`") && e.contains("bind `a.b.Base`"),
            "{e}"
        );
    }

    /// Rule 33: a `void` method of an interface Rust implements goes through
    /// `oxidroid_jni::native::callback` under its Java name (said and returned, never thrown); one with a
    /// result, and an override of a class's method, through `object` and `call`, which throw.
    #[test]
    fn a_void_callback_says_and_returns_and_the_rest_throw() {
        let model = "oxidroid-bindgen model 2
licence 00 a/NOTICE a test's
class a/b/Base class 1
  modifiers public
  member go()V 1
    modifiers public
    returns V
class a/b/Ear interface 1
  modifiers public
  member agrees()Z 1
    modifiers public abstract
    returns Z
  member heard(I)V 1
    modifiers public abstract
    returns V
    param I
  member name()Ljava/lang/String; 1
    modifiers public abstract
    returns Ljava/lang/String;
class java/lang/Object class 1
  modifiers public
class java/lang/String class 1
  modifiers public final
";
        let list = "min-sdk 24

class a.b.Ear
  about : what hears.
  member heard(int n)
  member name()
  member agrees()
  implement

class a.b.Base
  module-end : a base.
  extend
  override go()
";
        let m = crate::form::read(model).unwrap();
        let f = Gen::new(&m, &List::parse(list).unwrap())
            .unwrap()
            .files()
            .unwrap();
        let ear = &f["a/b/ear.rs"];
        let native = |name: &str| {
            let at = ear
                .find(&format!("fn Java_rust_a_b_Ear_00024Rust_{name}"))
                .expect(ear);
            let n = &ear[at..];
            n[..n.find("\n}\n").expect(n)].to_string()
        };
        let heard = native("heard");
        assert!(
            heard.contains("oxidroid_jni::native::callback(env, \"a.b.Ear.heard\", |env|"),
            "{heard}"
        );
        assert!(
            native("name").contains("oxidroid_jni::native::object(env, |env|"),
            "{ear}"
        );
        let agrees = native("agrees");
        assert!(agrees.contains(") -> jboolean {"), "{agrees}");
        assert!(
            agrees.contains("oxidroid_jni::native::call(env, |env|"),
            "{agrees}"
        );
        let base = &f["a/b/base.rs"];
        assert!(!base.contains("native::callback"), "{base}");
        assert!(
            base.contains("oxidroid_jni::native::call(env, |env|"),
            "{base}"
        );
    }

    /// An array of objects that is answered is refused, not bound as if it were one of them.
    #[test]
    fn an_array_of_objects_is_not_answered() {
        let model = "oxidroid-bindgen model 2
licence 00 a/NOTICE a test's
class a/b/Box class 1
  modifiers public
  member all()[La/b/Box; 1
    modifiers public
    returns [La/b/Box;
class java/lang/Object class 1
  modifiers public
";
        let list = "min-sdk 24\n\nclass a.b.Box\n  note : a box.\n  member all()\n";
        let m = crate::form::read(model).unwrap();
        let refused = Gen::new(&m, &List::parse(list).unwrap()).and_then(|g| g.files().map(drop));
        let why = refused.unwrap_err();
        assert!(why.contains("`all` answers `a.b.Box[]`"), "{why}");
    }

    /// Rule 34: `byte[]` is oxidroid_jni's `ByteArray`, given and returned as an object, and an overload
    /// that takes one is named by its element in the plural.
    #[test]
    fn bytes_go_as_a_byte_array() {
        let model = "oxidroid-bindgen model 2
licence 00 a/NOTICE a test's
class a/b/Box class 1
  modifiers public
  member get(Ljava/lang/String;)[B 1
    modifiers public
    returns [B
    param Ljava/lang/String;
  member put(Ljava/lang/String;Ljava/lang/String;)V 1
    modifiers public
    returns V
    param Ljava/lang/String;
    param Ljava/lang/String;
  member put(Ljava/lang/String;[B)V 1
    modifiers public
    returns V
    param Ljava/lang/String;
    param [B
class java/lang/Object class 1
  modifiers public
class java/lang/String class 1
  modifiers public final
";
        let list = "min-sdk 24\n\nclass a.b.Box\n  note : a box.\n  member get(String key)\n  member put(String key, String value)\n  member put(String key, byte[] value)\n";
        let m = crate::form::read(model).unwrap();
        let f = Gen::new(&m, &List::parse(list).unwrap())
            .unwrap()
            .files()
            .unwrap();
        let b = &f["a/b/box.rs"];
        assert!(
            b.contains("-> Result<Option<Local<'l, ByteArray>>, Error<'l>>"),
            "{b}"
        );
        assert!(b.contains("pub fn put_string_bytes<'l>"), "{b}");
        assert!(b.contains("value: Option<&ByteArray>"), "{b}");
        assert!(!b.contains("ObjectArray"), "{b}");
        // The list may say which overload keeps the name.
        let kept = format!("{list}  keeps-name\n");
        let f = Gen::new(&m, &List::parse(&kept).unwrap())
            .unwrap()
            .files()
            .unwrap();
        let b = &f["a/b/box.rs"];
        assert!(b.contains("pub fn put_string_string<'l>"), "{b}");
        assert!(!b.contains("put_string_bytes"), "{b}");
    }

    /// Rule 35: a forwarder Android makes by name also makes the state of a named subclass, by
    /// the factory set for that name.
    #[test]
    fn a_class_made_by_name_serves_named_subclasses() {
        let model = "oxidroid-bindgen model 2
licence 00 a/NOTICE a test's
class a/b/Base class 1
  modifiers public
  member go()V 1
    modifiers public
    returns V
class java/lang/Object class 1
  modifiers public
";
        let list = "min-sdk 24\n\nclass a.b.Base\n  module-end : a base.\n  extend\n  made-by-name\n  override go()\n";
        let m = crate::form::read(model).unwrap();
        let f = Gen::new(&m, &List::parse(list).unwrap())
            .unwrap()
            .files()
            .unwrap();
        let b = &f["a/b/base.rs"];
        assert!(
            b.contains("pub fn set_factory_as<S: BaseImpl>(name: &'static str"),
            "{b}"
        );
        assert!(
            b.contains("fn Java_rust_a_b_Base_00024Rust_rust_00024madeAs("),
            "{b}"
        );
        assert!(
            b.contains("oxidroid_jni::handle::made_as::<BaseRust>(&name)"),
            "{b}"
        );
    }

    /// Interfaces that extend one another, as a signature file has them, cut for `list` and written:
    /// `Ear` with two abstract methods; `NearEar`, which answers one of them by a default method and
    /// has two of its own; `BackEar`, which makes that one abstract again; and `Shape`, which declares
    /// what every object has.
    fn ears(list: &str) -> Result<BTreeMap<String, String>, String> {
        let text = "// Signature format: 2.0
package a.b {
  public interface Ear {
    method public void heard(int);
    method public void lost();
  }
  public interface NearEar extends a.b.Ear {
    method public default void lost();
    method public default void near(int);
    method public default void far();
    method public static void none();
  }
  public interface BackEar extends a.b.NearEar {
    method public void lost();
  }
  public interface Shape {
    method public boolean equals(Object);
    method public void turn();
  }
}
package java.lang {
  public class Object {
  }
}
";
        let mut texts = crate::levels::Texts::default();
        crate::signature::parse(text, texts.at(crate::model::Level::parse("37.0")?))?;
        let list = List::parse(&format!("min-sdk 24\n\n{list}"))?;
        let model = crate::cut::cut(&texts, &list, Vec::new(), Vec::new())?;
        Gen::new(&model, &list)?.files()
    }

    /// The methods of `trait`, which Rust has to give, and the natives the forwarder has: the same.
    fn given(file: &str) -> Vec<String> {
        let start = file.find("pub trait ").expect(file);
        let body = &file[start..];
        let body = &body[..body.find("\n}\n").expect(body)];
        let after = |line: &str, word: &str| {
            let rest = line.trim().strip_prefix(word)?;
            Some(rest.split(['<', '(']).next()?.to_string())
        };
        let names: Vec<String> = body.lines().filter_map(|l| after(l, "fn ")).collect();
        let natives: Vec<String> = file
            .lines()
            .filter_map(|l| after(l, "pub unsafe extern \"C\" fn "))
            .filter_map(|n| n.rsplit('_').next().map(str::to_string))
            .collect();
        assert_eq!(names, natives, "{file}");
        names
    }

    const EAR: &str = "class a.b.Ear\n  about : an ear.\n  member heard(int n)\n";
    const NEAR: &str = "class a.b.NearEar\n  about : a near ear.\n  implement\n";

    /// A default method the list names is Rust's to give, one it does not name stays the interface's;
    /// an inherited abstract method comes with the interface that is bound with it, and one a nearer
    /// default method answers is not asked for, bound or not.
    #[test]
    fn a_default_method_is_given_where_named_and_an_inherited_one_joins() {
        let near = |list: &str| given(&ears(list).unwrap()["a/b/near_ear.rs"]);
        assert_eq!(near(&format!("{EAR}\n{NEAR}")), ["heard"]);
        let named = format!("{NEAR}  member near(int n)\n");
        assert_eq!(near(&format!("{EAR}\n{named}")), ["near", "heard"]);
        // Bound on the interface above, and answered all the same.
        let lost = format!("{EAR}  member lost()\n");
        assert_eq!(near(&format!("{lost}\n{named}")), ["near", "heard"]);
        // Named where it is implemented, without the interface above being bound.
        assert_eq!(near(&format!("{NEAR}  member heard(int n)\n")), ["heard"]);
        assert_eq!(
            near(&format!("{EAR}\n{NEAR}  member lost()\n")),
            ["lost", "heard"]
        );
        // What each object has is not asked for either.
        let shape = "class a.b.Shape\n  about : a shape.\n  member turn()\n  implement\n";
        assert_eq!(given(&ears(shape).unwrap()["a/b/shape.rs"]), ["turn"]);
    }

    /// A closure takes a number as a number where it is given and where it is kept.
    #[test]
    fn a_closure_takes_a_number() {
        let near = &ears(&format!("{EAR}\n{NEAR}")).unwrap()["a/b/near_ear.rs"];
        assert_eq!(
            near.matches("Fn(&mut Env<'i>, i32) ->").count(),
            2,
            "{near}"
        );
    }

    /// An abstract method nothing binds is refused by its name, own or inherited, and also where a
    /// default method answered it and a nearer interface makes it abstract again.
    #[test]
    fn an_abstract_method_that_is_not_bound_is_refused() {
        let back = "class a.b.BackEar\n  about : another.\n  implement\n";
        let own = "class a.b.Ear\n  about : an ear.\n  member heard(int n)\n  implement\n";
        for (list, method) in [
            (NEAR.to_string(), "a.b.Ear.heard"),
            (own.to_string(), "a.b.Ear.lost"),
            (format!("{EAR}\n{back}"), "a.b.BackEar.lost"),
        ] {
            let e = ears(&list).unwrap_err();
            assert!(
                e.contains(&format!("`{method}` is abstract and not bound")),
                "{e}"
            );
        }
        let bound = format!("{EAR}\n{back}  member lost()\n");
        let bound = ears(&bound).unwrap();
        assert_eq!(given(&bound["a/b/back_ear.rs"]), ["lost", "heard"]);
    }

    /// A list that asks for what the model has not says to cut it again.
    #[test]
    fn a_list_beyond_the_model_says_to_cut_again() {
        for list in [
            LIST.replace("member stop()", "member start()"),
            format!("{LIST}\nclass a.b.Other\n  note : x.\n"),
        ] {
            let e = files(&list).unwrap_err();
            assert!(
                e.contains("cut it again with `oxidroid-bindgen model`"),
                "{e}"
            );
        }
    }
}
