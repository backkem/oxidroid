//! The classes that hand Android's calls to Rust: for each class or interface of Android's that Rust takes
//! the part of, one whose methods are all native. They are all the Java there is in an app, and nobody writes
//! them: the bindings say in a list which there are, and [`classes`] makes them of it.
//!
//! As Java (which is not what is written):
//!
//! ```java
//! package rust.android.app;
//! public class Service$Rust extends android.app.Service {
//!     static { System.loadLibrary("app"); }
//!     private final long rust$handle;
//!     public Service$Rust() { this(rust$made()); }            // made by Android, by its name
//!     public Service$Rust(long h) { rust$handle = h; super(); oxidroid.Handle.watch(this, h); }
//!     private static native long rust$made();
//!     protected static native long rust$madeAs(String name);  // for a class named after this one
//!     public native void onCreate();
//!     // ...
//! }
//!
//! package rust.java.lang;
//! public final class Runnable$Rust implements Runnable {
//!     static { System.loadLibrary("app"); }
//!     private final long rust$handle;
//!     public Runnable$Rust(long h) { rust$handle = h; super(); oxidroid.Handle.watch(this, h); }
//!     public native void run();
//! }
//! ```
//!
//! `rust$handle` is set before `super()`, which Java the language forbids and its bytecode allows: when a
//! constructor of Android's calls a method that is overridden, Rust's state is found. `oxidroid.Handle` is the
//! runtime's own class: it tells Rust that an object is gone, so that its state can go.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::{
    Class, Code, Field, FieldRef, Insn, Invoke, Kind, Method, MethodRef, Proto, Value, access,
};

const OBJECT: &str = "Ljava/lang/Object;";
const STRING: &str = "Ljava/lang/String;";
const RUNNABLE: &str = "Ljava/lang/Runnable;";
const SYSTEM: &str = "Ljava/lang/System;";
const CLEANER: &str = "Ljava/lang/ref/Cleaner;";
const CLEANABLE: &str = "Ljava/lang/ref/Cleaner$Cleanable;";
const HANDLE: &str = "Loxidroid/Handle;";

const PUBLIC: u32 = access::PUBLIC;
const STATIC: u32 = access::PUBLIC | access::STATIC;
const CTOR: u32 = access::PUBLIC | access::CONSTRUCTOR;

/// A class or an interface of Android's that Rust takes the part of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forwarder {
    /// Its name, as `android/view/View$OnClickListener`.
    pub name: String,
    /// Whether it is an interface, which is implemented, and not a class, which is extended.
    pub interface: bool,
    /// Whether Android makes one by its name, which is in the manifest.
    pub by_name: bool,
    /// The methods Rust takes over.
    pub methods: Vec<Forwarded>,
}

/// A method whose calls Rust answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forwarded {
    /// Its name.
    pub name: String,
    /// What it takes and gives.
    pub proto: Proto,
    /// Whether it is protected; it is public if not.
    pub protected: bool,
}

/// Reads a list of forwarders, a line each, with its methods in the lines after it:
///
/// ```text
/// extend android/app/Service by-name
///   public onStartCommand(Landroid/content/Intent;II)I
/// implement java/lang/Runnable
///   public run()V
/// ```
///
/// `#` begins a line that says nothing.
///
/// # Errors
/// Names the first line that is none of these.
pub fn parse(text: &str) -> Result<Vec<Forwarder>, String> {
    let mut all: Vec<Forwarder> = Vec::new();
    for (at, line) in text.lines().enumerate() {
        let bad = || format!("line {}: `{line}` is no forwarder and no method", at + 1);
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [] => {}
            [first, ..] if first.starts_with('#') => {}
            [how @ ("extend" | "implement"), name, rest @ ..] => {
                let interface = *how == "implement";
                let by_name = match rest {
                    [] => false,
                    ["by-name"] if !interface => true,
                    _ => return Err(bad()),
                };
                all.push(Forwarder {
                    name: (*name).to_owned(),
                    interface,
                    by_name,
                    methods: Vec::new(),
                });
            }
            [who @ ("public" | "protected"), method] => {
                let (name, proto) = method.split_once('(').ok_or_else(bad)?;
                let (params, ret) = proto.split_once(')').ok_or_else(bad)?;
                let params = types(params).ok_or_else(bad)?;
                if ret != "V" && types(ret).is_none_or(|r| r.len() != 1) {
                    return Err(bad());
                }
                let method = Forwarded {
                    name: name.to_owned(),
                    proto: Proto::new(ret, &params),
                    protected: *who == "protected",
                };
                all.last_mut().ok_or_else(bad)?.methods.push(method);
            }
            _ => return Err(bad()),
        }
    }
    Ok(all)
}

/// The types in a descriptor's text, one after the other.
fn types(mut text: &str) -> Option<Vec<&str>> {
    let mut all = Vec::new();
    while !text.is_empty() {
        let inner = text.trim_start_matches('[');
        let last = match inner.chars().next()? {
            'L' => inner.find(';')?,
            'Z' | 'B' | 'S' | 'C' | 'I' | 'J' | 'F' | 'D' => 0,
            _ => return None,
        };
        let (one, rest) = text.split_at_checked(text.len() - inner.len() + last + 1)?;
        all.push(one);
        text = rest;
    }
    Some(all)
}

impl Forwarder {
    /// The name of the class made for it, in Java's own form: `rust.android.app.Service$Rust`.
    pub fn class(&self) -> String {
        format!("rust.{}$Rust", self.name.replace('/', "."))
    }

    fn make(&self, library: &str) -> Class {
        let name = descriptor(&self.class());
        let theirs = format!("L{};", self.name);
        // One that Android makes by its name may be extended by those named after it.
        let kind = if self.by_name {
            PUBLIC
        } else {
            PUBLIC | access::FINAL
        };
        let mut class = if self.interface {
            frame(&name, kind, OBJECT, &[&theirs], library)
        } else {
            frame(&name, kind, &theirs, &[], library)
        };
        if self.by_name {
            class.methods.extend(made_by_name(&name));
        }
        class.methods.extend(self.methods.iter().map(|m| {
            let who = if m.protected {
                access::PROTECTED
            } else {
                PUBLIC
            };
            Method {
                name: m.name.clone(),
                proto: m.proto.clone(),
                access: who | access::NATIVE,
                code: None,
            }
        }));
        class
    }
}

/// `Lrust/android/app/Service$Rust;` of `rust.android.app.Service$Rust`.
fn descriptor(name: &str) -> String {
    format!("L{};", name.replace('.', "/"))
}

/// The classes of `all`, each of which loads `lib<library>.so`, and the runtime's own; none for none. `named`
/// are the classes the manifest names, in Java's form. One of them can be a forwarder's with one more name
/// after it, `rust.android.app.Service$Rust$Second`: a class of its own, for a second service.
///
/// # Errors
/// One of `named` is neither.
pub fn classes(
    all: &[Forwarder],
    named: &BTreeSet<&str>,
    library: &str,
) -> Result<Vec<Class>, String> {
    let mut classes: Vec<Class> = all.iter().map(|f| f.make(library)).collect();
    for name in named {
        let made = all.iter().filter(|f| f.by_name).find_map(|f| {
            let base = f.class();
            let rest = name.strip_prefix(base.as_str())?;
            let tag = rest.strip_prefix('$').unwrap_or_default();
            let fits = !tag.is_empty() && tag.chars().all(|c| c.is_ascii_alphanumeric());
            match rest {
                "" => Some(None),
                _ => fits.then(|| Some(named_after(&descriptor(&base), tag))),
            }
        });
        match made {
            Some(class) => classes.extend(class),
            None => {
                return Err(format!(
                    "the manifest names `{name}`, a class there is none of"
                ));
            }
        }
    }
    if !classes.is_empty() {
        classes.push(handle());
    }
    Ok(classes)
}

struct Asm(Vec<Insn>);

impl Asm {
    fn new() -> Self {
        Self(Vec::new())
    }

    fn i(&mut self, insn: Insn) -> &mut Self {
        self.0.push(insn);
        self
    }

    fn call(
        &mut self,
        kind: Invoke,
        class: &str,
        name: &str,
        ret: &str,
        params: &[&str],
        args: &[u16],
    ) -> &mut Self {
        self.i(Insn::Invoke {
            kind,
            method: MethodRef::new(class, name, ret, params),
            args: args.to_vec(),
        })
    }

    fn code(&mut self, registers: u16) -> Option<Code> {
        Some(Code {
            registers,
            insns: core::mem::take(&mut self.0),
            tries: vec![],
        })
    }
}

fn method(name: &str, ret: &str, params: &[&str], access: u32, code: Option<Code>) -> Method {
    Method {
        name: name.into(),
        proto: Proto::new(ret, params),
        access,
        code,
    }
}

fn native(name: &str, ret: &str, params: &[&str], access: u32) -> Method {
    method(name, ret, params, access | access::NATIVE, None)
}

fn field(name: &str, ty: &str, access: u32) -> Field {
    Field {
        name: name.into(),
        ty: ty.into(),
        access,
    }
}

/// A forwarder's frame: its handle field, `<clinit>` loading the library, and `<init>(long)`.
fn frame(name: &str, access: u32, superclass: &str, interfaces: &[&str], library: &str) -> Class {
    let mut c = Class::new(name, access, superclass);
    c.interfaces = interfaces.iter().map(|&i| i.into()).collect();
    c.fields = vec![field("rust$handle", "J", access::PRIVATE | access::FINAL)];
    let clinit = Asm::new()
        .i(Insn::ConstString {
            dst: 0,
            value: library.into(),
        })
        .call(Invoke::Static, SYSTEM, "loadLibrary", "V", &[STRING], &[0])
        .i(Insn::ReturnVoid)
        .code(1);
    // this v0, handle v1-v2.
    let init = Asm::new()
        .i(Insn::Iput {
            kind: Kind::Wide,
            src: 1,
            object: 0,
            field: FieldRef::new(name, "rust$handle", "J"),
        })
        .call(Invoke::Direct, superclass, "<init>", "V", &[], &[0])
        .call(
            Invoke::Static,
            HANDLE,
            "watch",
            "V",
            &[OBJECT, "J"],
            &[0, 1, 2],
        )
        .i(Insn::ReturnVoid)
        .code(3);
    c.methods = vec![
        method(
            "<clinit>",
            "V",
            &[],
            access::STATIC | access::CONSTRUCTOR,
            clinit,
        ),
        method("<init>", "V", &["J"], CTOR, init),
    ];
    c
}

/// What a forwarder Android makes by name has beside its frame: `<init>()`, which asks Rust for
/// a state (`this(rust$made())`), and that native.
fn made_by_name(name: &str) -> [Method; 3] {
    // v0-v1 handle, this v2.
    let init = Asm::new()
        .call(Invoke::Static, name, "rust$made", "J", &[], &[])
        .i(Insn::MoveResult {
            value: Value::Wide,
            dst: 0,
        })
        .call(Invoke::Direct, name, "<init>", "V", &["J"], &[2, 0, 1])
        .i(Insn::ReturnVoid)
        .code(3);
    [
        method("<init>", "V", &[], CTOR, init),
        native("rust$made", "J", &[], access::PRIVATE | access::STATIC),
        native(
            "rust$madeAs",
            "J",
            &[STRING],
            access::PROTECTED | access::STATIC,
        ),
    ]
}

/// A class named after a forwarder: `<base without ;>$<tag>;`, extending `base` with
/// nothing but `<init>()`, which is `super(rust$madeAs(tag))`: a second component of the
/// manifest served by the same forwarder, its state made by the factory set for `tag`.
fn named_after(base: &str, tag: &str) -> Class {
    let name = format!("{}${tag};", base.trim_end_matches(';'));
    // v0-v1 the name, then the handle; this v2.
    let init = Asm::new()
        .i(Insn::ConstString {
            dst: 0,
            value: tag.into(),
        })
        .call(Invoke::Static, base, "rust$madeAs", "J", &[STRING], &[0])
        .i(Insn::MoveResult {
            value: Value::Wide,
            dst: 0,
        })
        .call(Invoke::Direct, base, "<init>", "V", &["J"], &[2, 0, 1])
        .i(Insn::ReturnVoid)
        .code(3);
    let mut c = Class::new(&name, access::PUBLIC | access::FINAL, base);
    c.methods = vec![method("<init>", "V", &[], CTOR, init)];
    c
}

/// `oxidroid.Handle`, the runtime's: the Cleaner's action for a forwarder, which holds its number.
fn handle() -> Class {
    let cleaner = FieldRef::new(HANDLE, "CLEANER", CLEANER);
    let id = FieldRef::new(HANDLE, "id", "J");
    let mut c = Class::new(HANDLE, access::PUBLIC | access::FINAL, OBJECT);
    c.interfaces = vec![RUNNABLE.into()];
    c.fields = vec![
        field(
            "CLEANER",
            CLEANER,
            access::PRIVATE | access::STATIC | access::FINAL,
        ),
        field("id", "J", access::PRIVATE | access::FINAL),
    ];
    let clinit = Asm::new()
        .call(Invoke::Static, CLEANER, "create", CLEANER, &[], &[])
        .i(Insn::MoveResult {
            value: Value::Object,
            dst: 0,
        })
        .i(Insn::Sput {
            kind: Kind::Object,
            src: 0,
            field: cleaner.clone(),
        })
        .i(Insn::ReturnVoid)
        .code(1);
    // this v0, id v1-v2.
    let init = Asm::new()
        .call(Invoke::Direct, OBJECT, "<init>", "V", &[], &[0])
        .i(Insn::Iput {
            kind: Kind::Wide,
            src: 1,
            object: 0,
            field: id.clone(),
        })
        .i(Insn::ReturnVoid)
        .code(3);
    // v0 cleaner, v1 handle, owner v2, id v3-v4.
    let watch = Asm::new()
        .i(Insn::Sget {
            kind: Kind::Object,
            dst: 0,
            field: cleaner,
        })
        .i(Insn::NewInstance {
            dst: 1,
            ty: HANDLE.into(),
        })
        .call(Invoke::Direct, HANDLE, "<init>", "V", &["J"], &[1, 3, 4])
        .call(
            Invoke::Virtual,
            CLEANER,
            "register",
            CLEANABLE,
            &[OBJECT, RUNNABLE],
            &[0, 2, 1],
        )
        .i(Insn::ReturnVoid)
        .code(5);
    // v0-v1 id, this v2.
    let run = Asm::new()
        .i(Insn::Iget {
            kind: Kind::Wide,
            dst: 0,
            object: 2,
            field: id,
        })
        .call(Invoke::Static, HANDLE, "release", "V", &["J"], &[0, 1])
        .i(Insn::ReturnVoid)
        .code(3);
    c.methods = vec![
        method(
            "<clinit>",
            "V",
            &[],
            access::STATIC | access::CONSTRUCTOR,
            clinit,
        ),
        method(
            "<init>",
            "V",
            &["J"],
            access::PRIVATE | access::CONSTRUCTOR,
            init,
        ),
        method("watch", "V", &[OBJECT, "J"], STATIC, watch),
        method("run", "V", &[], PUBLIC, run),
        native("release", "V", &["J"], access::PRIVATE | access::STATIC),
    ];
    c
}

/// The function of the library that each native method of `classes` is bound to, by the name JNI looks for it
/// under (its specification, "Resolving Native Method Names"). None of a forwarder's has an overload.
pub fn natives(classes: &[Class]) -> Vec<String> {
    let mangled = |name: &str| {
        let mut out = String::new();
        for unit in name.encode_utf16() {
            match u8::try_from(unit) {
                Ok(b'/') => out.push('_'),
                Ok(b'_') => out.push_str("_1"),
                Ok(b) if b.is_ascii_alphanumeric() => out.push(char::from(b)),
                _ => out.push_str(&format!("_0{unit:04x}")),
            }
        }
        out
    };
    let mut all = Vec::new();
    for class in classes {
        let name = class.name.trim_start_matches('L').trim_end_matches(';');
        let natives = class.methods.iter();
        for method in natives.filter(|m| m.access & access::NATIVE != 0) {
            let (class, method) = (mangled(name), mangled(&method.name));
            all.push(format!("Java_{class}_{method}"));
        }
    }
    all
}

/// Why `classes` do more than forward, one line each; none when they only forward.
///
/// A forwarder (`Lrust/...$Rust;`) holds one field, `rust$handle`; every method it has with
/// code is a constructor or its static initializer, and that code only stores the handle, calls
/// its superclass's constructor or its own, asks Rust for a state (`rust$made`), gives itself to
/// `oxidroid.Handle.watch`, or loads the library; every other method is native. `oxidroid.Handle` calls
/// only `Cleaner.create`, `Cleaner.register`, `Object.<init>`, its own constructor and its own
/// `release`. Nothing else is in the DEX.
pub fn only_forwards(classes: &[Class], library: &str) -> Vec<String> {
    let mut why = Vec::new();
    for c in classes {
        let is_forwarder = c.name.starts_with("Lrust/") && c.name.ends_with("$Rust;");
        // One named after a forwarder: it extends a forwarder of the set, named after it.
        let named_tag = c.superclass.as_ref().and_then(|s| {
            let tag = c
                .name
                .strip_prefix(s.trim_end_matches(';'))?
                .strip_prefix('$')?;
            let tag = tag.strip_suffix(';')?;
            (s.ends_with("$Rust;") && classes.iter().any(|o| o.name == *s)).then_some(tag)
        });
        if let (Some(tag), Some(sup)) = (named_tag, &c.superclass) {
            let names: Vec<&str> = c.methods.iter().map(|m| m.name.as_str()).collect();
            if !c.fields.is_empty() || names != ["<init>"] {
                why.push(format!(
                    "{}: a named subclass with more than its constructor",
                    c.name
                ));
            }
            for insn in c
                .methods
                .iter()
                .flat_map(|m| m.code.iter().flat_map(|k| &k.insns))
            {
                let fine = match insn {
                    Insn::Invoke { method, .. } => {
                        method.class == *sup
                            && (method.name == "rust$madeAs" || method.name == "<init>")
                    }
                    Insn::ConstString { value, .. } => value == tag,
                    Insn::MoveResult { .. } | Insn::ReturnVoid => true,
                    _ => false,
                };
                if !fine {
                    why.push(format!("{}.<init>: {insn:?}", c.name));
                }
            }
            continue;
        }
        let allowed: BTreeSet<(String, String)> = if is_forwarder {
            let superclass = c.superclass.clone().unwrap_or_default();
            [
                (superclass, "<init>".into()),
                (c.name.clone(), "<init>".into()),
                (c.name.clone(), "rust$made".into()),
                (HANDLE.into(), "watch".into()),
                (SYSTEM.into(), "loadLibrary".into()),
            ]
            .into_iter()
            .collect()
        } else if c.name == HANDLE {
            [
                (CLEANER.into(), "create".into()),
                (CLEANER.into(), "register".into()),
                (OBJECT.into(), "<init>".into()),
                (HANDLE.into(), "<init>".into()),
                (HANDLE.into(), "release".into()),
            ]
            .into_iter()
            .collect()
        } else {
            why.push(format!(
                "{}: neither a forwarder nor oxidroid.Handle",
                c.name
            ));
            continue;
        };
        if is_forwarder {
            let fields: Vec<&str> = c.fields.iter().map(|f| f.name.as_str()).collect();
            if fields != ["rust$handle"] {
                why.push(format!(
                    "{}: fields {fields:?}, not rust$handle alone",
                    c.name
                ));
            }
        }
        for m in &c.methods {
            let Some(code) = &m.code else {
                if m.access & access::NATIVE == 0 && m.access & access::ABSTRACT == 0 {
                    why.push(format!("{}.{}: no code and not native", c.name, m.name));
                }
                continue;
            };
            if is_forwarder && m.name != "<init>" && m.name != "<clinit>" {
                why.push(format!(
                    "{}.{}: code in a method of a forwarder",
                    c.name, m.name
                ));
            }
            for insn in &code.insns {
                match insn {
                    Insn::Invoke { method, .. } => {
                        if !allowed.contains(&(method.class.clone(), method.name.clone())) {
                            why.push(format!(
                                "{}.{} calls {}.{}",
                                c.name, m.name, method.class, method.name
                            ));
                        }
                    }
                    Insn::Iput { field, .. }
                    | Insn::Iget { field, .. }
                    | Insn::Sput { field, .. }
                    | Insn::Sget { field, .. } => {
                        if field.class != c.name {
                            why.push(format!(
                                "{}.{} touches {}.{}",
                                c.name, m.name, field.class, field.name
                            ));
                        }
                    }
                    Insn::ConstString { value, .. } => {
                        if value != library {
                            why.push(format!("{}.{}: the string {value:?}", c.name, m.name));
                        }
                    }
                    Insn::NewInstance { ty, .. } if c.name == HANDLE && ty == HANDLE => {}
                    Insn::MoveResult { .. } | Insn::ReturnVoid => {}
                    other => why.push(format!("{}.{}: {other:?}", c.name, m.name)),
                }
            }
        }
    }
    why
}

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeSet;
    use alloc::string::String;
    use alloc::vec::Vec;

    use super::{
        Asm, PUBLIC, SYSTEM, access, classes, field, method, natives, only_forwards, parse,
    };
    use crate::{Insn, Invoke, write};

    const LIST: &str = "\
# A few.
extend android/app/Service by-name
  public onBind(Landroid/content/Intent;)Landroid/os/IBinder;
  protected attachBaseContext(Landroid/content/Context;)V

implement java/lang/Runnable
  public run()V
";

    fn names(named: &[&str]) -> Result<Vec<String>, String> {
        let named: BTreeSet<&str> = named.iter().copied().collect();
        let classes = classes(&parse(LIST)?, &named, "app")?;
        assert_eq!(only_forwards(&classes, "app"), Vec::<String>::new());
        Ok(classes.into_iter().map(|c| c.name).collect())
    }

    #[test]
    fn a_list_becomes_madethat_only_forward() {
        const EACH: [&str; 2] = [
            "Lrust/android/app/Service$Rust;",
            "Lrust/java/lang/Runnable$Rust;",
        ];
        let own = names(&["rust.android.app.Service$Rust"]).unwrap();
        assert_eq!(own, [EACH[0], EACH[1], "Loxidroid/Handle;"]);
        let two = names(&["rust.android.app.Service$Rust$Second"]).unwrap();
        let second = "Lrust/android/app/Service$Rust$Second;";
        assert_eq!(two, [EACH[0], EACH[1], second, "Loxidroid/Handle;"]);
        let made = classes(&parse(LIST).unwrap(), &BTreeSet::new(), "app").unwrap();
        let natives = natives(&made);
        assert_eq!(natives.len(), 6);
        for name in [
            "Java_rust_android_app_Service_00024Rust_rust_00024made",
            "Java_oxidroid_Handle_release",
        ] {
            assert!(natives.iter().any(|n| n == name), "{natives:?}");
        }
        assert!(write(&made).is_ok());
        assert_eq!(classes(&[], &BTreeSet::new(), "app"), Ok(Vec::new()));
    }

    #[test]
    fn a_class_there_is_none_of_is_named() {
        for name in [
            "rust.android.app.Activity$Rust",
            "rust.java.lang.Runnable$Rust",
            "rust.android.app.Service$Rust$",
            "rust.android.app.Service$Rust$a.b",
            "rust.android.app.Service$RustSecond",
        ] {
            let why = names(&[name]).unwrap_err();
            assert_eq!(
                why,
                alloc::format!("the manifest names `{name}`, a class there is none of")
            );
        }
    }

    #[test]
    fn a_line_that_is_neither_is_named() {
        for text in [
            "public run()V",
            "implement a/B by-name",
            "extend a/B\npublic run",
            "extend a/B\npublic run()",
            "extend a/B\npublic run(Q)V",
            "extend a/B\npublic run(Lx)V",
            "extend a/B\npublic run()II",
            "extend a/B\nprivate run()V",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }

    /// One named after a forwarder is its constructor alone, asking for the state of its own name.
    #[test]
    fn a_class_that_does_more_is_named() {
        let named = BTreeSet::from(["rust.android.app.Service$Rust$Second"]);
        let all = classes(&parse(LIST).unwrap(), &named, "app").unwrap();

        let mut more = all.clone();
        let call = Asm::new()
            .call(Invoke::Static, SYSTEM, "exit", "V", &["I"], &[0])
            .i(Insn::ReturnVoid)
            .code(1);
        more[0].methods.push(method("quit", "V", &[], PUBLIC, call));
        more[1].fields.push(field("extra", "I", access::PRIVATE));
        for insn in &mut more[2].methods[0].code.as_mut().unwrap().insns {
            if let Insn::ConstString { value, .. } = insn {
                *value = "Other".into();
            }
        }
        assert_eq!(
            only_forwards(&more, "app"),
            [
                "Lrust/android/app/Service$Rust;.quit: code in a method of a forwarder",
                "Lrust/android/app/Service$Rust;.quit calls Ljava/lang/System;.exit",
                "Lrust/java/lang/Runnable$Rust;: fields [\"rust$handle\", \"extra\"], not rust$handle alone",
                "Lrust/android/app/Service$Rust$Second;.<init>: ConstString { dst: 0, value: \"Other\" }",
            ]
        );
        assert_eq!(only_forwards(&all, "other").len(), 2);
    }
}
