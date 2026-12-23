//! What a Java class is to Rust: a type that views a reference ([`Class`]), what it is an
//! instance of besides ([`Is`]), and the identities the runtime looks up once and keeps
//! ([`ClassCell`], [`Method`], [`Field`]).

use std::ffi::CString;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::Object;
use crate::level::Level;
use crate::raw::{jfieldID, jmethodID, jobject};

/// A Rust type that views a reference to an instance of the Java class [`Class::NAME`].
///
/// Such a type is only ever seen behind a reference: `&Leaf`, from a [`Local`](crate::Local), a
/// [`Global`](crate::Global) or a cast. Up the tree it dereferences to [`Class::Super`] (by
/// `Deref`, which the bindings write); down and across, [`Env::cast`](crate::Env::cast) asks
/// Java.
///
/// # Safety
///
/// The implementer promises:
/// - the type is `#[repr(transparent)]` over its superclass's type, and so, down the chain,
///   over [`Object`], which holds the reference;
/// - every reference the runtime hands out as this type is to an instance of `NAME` (what the
///   runtime checks at the class's first lookup: `NAME` is a subclass of `Super::NAME`);
/// - [`Class::cell`] returns a cell of this class's own, made with `ClassCell::new(NAME)`.
pub unsafe trait Class: Sized + 'static {
    /// The binary name, with slashes: `java/lang/String`, `proof/Base$Rust`.
    const NAME: &'static str;
    /// The nearest superclass with bindings: what `Deref` goes to. `Object` for an interface,
    /// and for `Object` itself.
    type Super: Class;
    /// Where the class, once looked up, is kept.
    fn cell() -> &'static ClassCell;
}

/// Every instance of `Self` is an instance of `B`: a superclass, an interface, or the class
/// itself. What a static upcast ([`up`](crate::up)) and a bounded type parameter rely on.
///
/// # Safety
///
/// It must be true of the Java classes: `B::NAME` is assignable from `Self::NAME`.
pub unsafe trait Is<B: Class>: Class {}

// SAFETY: every object is an `Object`.
unsafe impl<T: Class> Is<Object> for T {}

/// How many classes, methods and fields this process has looked up through the runtime. Each
/// identity is looked up once and kept, so this stops growing once every call has been made.
pub fn lookups() -> u64 {
    LOOKUPS.load(Ordering::Relaxed)
}

pub(crate) static LOOKUPS: AtomicU64 = AtomicU64::new(0);

/// A global reference that may be used from any thread.
#[derive(Clone, Copy)]
pub(crate) struct Shared(pub(crate) jobject);
// SAFETY: a global reference may be used from any attached thread (JNI, "Global and Local
// References"); it is never deleted while shared.
unsafe impl Send for Shared {}
// SAFETY: as above.
unsafe impl Sync for Shared {}

/// A class kept as a global reference, with what `java.lang.Class.getModifiers` said of it.
pub(crate) struct Loaded {
    pub(crate) class: Shared,
    pub(crate) modifiers: i32,
}

/// `abstract` and `interface` in `getModifiers()`.
pub(crate) const NOT_INSTANTIABLE: i32 = 0x0400 | 0x0200;
/// `public` and `protected`: what code outside a class's package may reach, and so all the
/// runtime calls or writes.
pub(crate) const REACHABLE: i32 = 0x0001 | 0x0004;
/// `final`.
pub(crate) const FINAL: i32 = 0x0010;

/// Where a class is kept once looked up: one per bound class, in a `static`.
pub struct ClassCell {
    pub(crate) name: &'static str,
    pub(crate) loaded: OnceLock<Loaded>,
}

impl ClassCell {
    /// A cell for the class `name` (the class's [`Class::NAME`]).
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            loaded: OnceLock::new(),
        }
    }
}

/// A method's identity, looked up at its first call and kept: one per bound method, in a
/// `static`. Its signature is written from the Rust types of the call, so the two cannot
/// disagree; a cell used again with other types is refused in words. A constructor is not a
/// method: it has a cell of its own, [`Constructor`], and a name that starts with `<`
/// (`<init>`, `<clinit>`) is refused at the call. Only a `public` or `protected` method is
/// called.
pub struct Method {
    pub(crate) name: &'static str,
    pub(crate) since: Option<Level>,
    pub(crate) id: OnceLock<Id<jmethodID>>,
}

/// A constructor's identity, as [`Method`]: what [`Env::new_object`](crate::Env::new_object) takes,
/// and nothing else does, so a constructor is never called on an object that has been made, and
/// no other method makes one. Only a `public` or `protected` constructor is called.
///
/// ```compile_fail,E0308
/// static NOTIFY: oxidroid_jni::Method = oxidroid_jni::Method::new("notify");
/// fn wrong<'l>(env: &mut oxidroid_jni::Env<'l>) -> Result<oxidroid_jni::Local<'l, oxidroid_jni::Object>, oxidroid_jni::Error<'l>> {
///     env.new_object::<oxidroid_jni::Object, _>(&NOTIFY, ())
/// }
/// ```
///
/// ```compile_fail,E0308
/// static INIT: oxidroid_jni::Constructor = oxidroid_jni::Constructor::new();
/// fn wrong<'l>(env: &mut oxidroid_jni::Env<'l>, o: &oxidroid_jni::Object) -> Result<(), oxidroid_jni::Error<'l>> {
///     env.call(o, &INIT, ())
/// }
/// ```
pub struct Constructor {
    pub(crate) id: OnceLock<Id<jmethodID>>,
}

impl Constructor {
    /// A class's constructor; which one is said by the types of the arguments it is given.
    pub const fn new() -> Self {
        Self {
            id: OnceLock::new(),
        }
    }
}

impl Default for Constructor {
    fn default() -> Self {
        Self::new()
    }
}

/// A field's identity, as [`Method`]. A field is read whatever its access, and written only when it is `public` or
/// `protected`, and not `final`.
pub struct Field {
    pub(crate) name: &'static str,
    pub(crate) id: OnceLock<Id<jfieldID>>,
}

impl Method {
    /// The method `name`, there at every API level the app runs on.
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            since: None,
            id: OnceLock::new(),
        }
    }

    /// The method `name`, added in API level `since`: on a device at a lower level it is
    /// refused in words ([`Error::Newer`](crate::Error::Newer)) before it is looked up, whether
    /// or not the device's classes have something of that name.
    pub const fn since(name: &'static str, since: Level) -> Self {
        Self {
            name,
            since: Some(since),
            id: OnceLock::new(),
        }
    }
}

impl Field {
    /// The field `name`.
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            id: OnceLock::new(),
        }
    }
}

/// An identity with what it was looked up for: the class, static or not, the signature.
pub(crate) struct Id<T> {
    pub(crate) id: T,
    pub(crate) class: &'static str,
    pub(crate) is_static: bool,
    pub(crate) sig: String,
    /// What `java.lang.reflect.Member.getModifiers()` said of it.
    pub(crate) modifiers: i32,
}

// SAFETY: method and field identities are valid on every thread while their class is loaded,
// and the runtime keeps every class it looked up.
unsafe impl Send for Id<jmethodID> {}
// SAFETY: as above.
unsafe impl Sync for Id<jmethodID> {}
// SAFETY: as above.
unsafe impl Send for Id<jfieldID> {}
// SAFETY: as above.
unsafe impl Sync for Id<jfieldID> {}

/// `name` with dots: what `ClassLoader.loadClass` and messages use.
pub(crate) fn dotted(name: &str) -> String {
    name.replace('/', ".")
}

/// `s` as a C string; a name with a NUL in it (none in a class file) becomes one that no class
/// or member has.
pub(crate) fn c(s: &str) -> CString {
    CString::new(s).unwrap_or_default()
}
