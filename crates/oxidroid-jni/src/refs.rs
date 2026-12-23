//! References, by where they may go: a [`Local`] lives in one call on one thread, a [`Global`]
//! anywhere until dropped. Both hand out `&T`, a view of the object as its class.

use core::fmt;
use core::marker::PhantomData;
use core::ops::Deref;

use crate::class::{Class, ClassCell, Is};
use crate::raw::{JNIEnv, Jni, jobject};
use crate::{Env, Error, vm};

/// `java.lang.Object`: what every class's type views in the end. It holds the reference; every
/// other class's type is `#[repr(transparent)]` over it, through its superclasses.
#[repr(transparent)]
pub struct Object {
    raw: jobject,
}

// SAFETY: `Object` is the reference itself; its cell is its own; `java/lang/Object` is every
// object's class.
unsafe impl Class for Object {
    const NAME: &'static str = "java/lang/Object";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Object::NAME);
        &CELL
    }
}

/// The reference a class's type holds.
pub(crate) fn raw<T: Class>(t: &T) -> jobject {
    const { assert!(size_of::<T>() == size_of::<jobject>()) };
    // SAFETY: `T` is `#[repr(transparent)]` over `Object`, which is over a `jobject` (`Class`'s
    // contract), so the first bytes of a `T` are its reference.
    unsafe { *(t as *const T).cast::<jobject>() }
}

/// `raw` viewed as a `T`, for as long as `raw` is borrowed.
///
/// # Safety
/// `raw` is a live reference to an instance of `T::NAME`, not null, and stays live while the
/// view is used.
pub(crate) unsafe fn view<T: Class>(raw: &jobject) -> &T {
    const { assert!(size_of::<T>() == size_of::<jobject>()) };
    // SAFETY: `T` is `#[repr(transparent)]` over a `jobject` (`Class`'s contract); what it views
    // is the caller's guarantee.
    unsafe { &*(raw as *const jobject).cast::<T>() }
}

/// A `T` holding `raw`.
///
/// # Safety
/// As [`view`].
pub(crate) unsafe fn wrap<T: Class>(raw: jobject) -> T {
    const { assert!(size_of::<T>() == size_of::<jobject>()) };
    // SAFETY: as `view`.
    unsafe { core::mem::transmute_copy::<jobject, T>(&raw) }
}

/// `t` seen as `B`, with no call into Java: a superclass or an interface it implements.
pub fn up<B: Class, T: Is<B>>(t: &T) -> &B {
    let r = (t as *const T).cast::<jobject>();
    // SAFETY: every `T` is a `B` (`Is`'s contract) and both are `#[repr(transparent)]` over a
    // `jobject`; the view lives as long as `t`.
    unsafe { view::<B>(&*r) }
}

/// A local reference: valid in the native call (or attached closure, or local frame) that made
/// it, on its thread, until dropped, when it is deleted. It cannot leave either: it is neither
/// `Send` nor `'static`, and its lifetime `'l` is the frame's.
///
/// ```compile_fail,E0277
/// fn leak<'l>(s: oxidroid_jni::Local<'l, oxidroid_jni::JString>) {
///     std::thread::spawn(move || drop(s)); // a local reference cannot go to another thread
/// }
/// ```
///
/// ```compile_fail
/// static mut KEPT: Option<oxidroid_jni::Local<'static, oxidroid_jni::JString>> = None;
/// fn keep<'l>(s: oxidroid_jni::Local<'l, oxidroid_jni::JString>) {
///     unsafe { KEPT = Some(s) } // nor outlive its frame
/// }
/// ```
///
/// Dropped in its own frame, it is deleted there. Moved into an inner frame ([`Env::frame`](crate::Env::frame))
/// and dropped there, it cannot be: JNI deletes only a reference of the frame on top, so ART
/// logs `JNI WARNING: DeleteLocalRef(...) failed to find entry` and the reference stays until its
/// own frame ends. That is harmless once, and a leak in a loop: make what a loop needs in the
/// frame the loop runs in.
///
/// Its methods are its class's, through `Deref`; it has none of its own, so no Java method
/// can be hidden by one. What it offers is in associated functions, called as
/// `Local::into_global(l, env)`.
pub struct Local<'l, T: Class> {
    obj: T,
    env: *mut JNIEnv,
    _frame: PhantomData<&'l ()>,
}

impl<'l, T: Class> Local<'l, T> {
    /// Takes `raw`, a new local reference of this thread's environment, or `None` for null.
    ///
    /// # Safety
    /// `raw` is null or a local reference to an instance of `T::NAME` that nothing else
    /// deletes, made in the frame `'l` of `jni`'s thread.
    pub(crate) unsafe fn from_raw(jni: Jni, raw: jobject) -> Option<Self> {
        (!raw.is_null()).then(|| Self {
            // SAFETY: the caller's guarantee.
            obj: unsafe { wrap(raw) },
            env: jni.0,
            _frame: PhantomData,
        })
    }

    /// The reference, given away: Java takes it as a native method's result, or a frame's.
    pub(crate) fn into_raw(this: Self) -> jobject {
        let r = raw(&this.obj);
        core::mem::forget(this);
        r
    }

    /// The same reference, as a superclass or an interface: the local moves, nothing is asked.
    pub fn up<B: Class>(this: Self) -> Local<'l, B>
    where
        T: Is<B>,
    {
        let env = this.env;
        let r = Self::into_raw(this);
        Local {
            // SAFETY: a `T` is a `B` (`Is`'s contract); the reference moves from `this`.
            obj: unsafe { wrap(r) },
            env,
            _frame: PhantomData,
        }
    }

    /// A global reference to the same object, which may go anywhere.
    pub fn into_global(this: Self, env: &mut Env<'l>) -> Result<Global<T>, Error<'l>> {
        Global::new(env, &*this)
    }
}

impl<T: Class> Deref for Local<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.obj
    }
}

impl<T: Class> Drop for Local<'_, T> {
    fn drop(&mut self) {
        // SAFETY: `env` is this thread's environment (a `Local` never leaves its thread) and the
        // reference is a live local one of it, deleted once, here. `DeleteLocalRef` may be called
        // with an exception pending.
        unsafe { Jni(self.env).delete_local_ref(raw(&self.obj)) }
    }
}

impl<T: Class> fmt::Debug for Local<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Local<{}>", crate::class::dotted(T::NAME))
    }
}

/// A global reference: valid on every thread until dropped, when it is deleted (on a thread
/// that is not attached, by attaching it for the moment). It is `Send` and `Sync`; the `&T` it
/// hands out is used on each thread with that thread's [`Env`].
///
/// ```
/// fn share(g: oxidroid_jni::Global<oxidroid_jni::JString>) {
///     std::thread::spawn(move || drop(g)); // a global reference may go anywhere
/// }
/// ```
pub struct Global<T: Class> {
    obj: T,
}

// SAFETY: a global reference is valid on every attached thread; `&T` is not `Send`, so each
// thread uses it with its own environment; deletion attaches a thread that is not.
unsafe impl<T: Class> Send for Global<T> {}
// SAFETY: as above.
unsafe impl<T: Class> Sync for Global<T> {}

impl<T: Class> Global<T> {
    /// A global reference to `obj`.
    pub fn new<'l>(env: &mut Env<'l>, obj: &T) -> Result<Self, Error<'l>> {
        // SAFETY: `obj` is a live reference (a view only exists of one) of this thread or a
        // global one.
        let g = unsafe { env.jni().new_global_ref(raw(obj)) };
        if g.is_null() {
            return Err(Error::Jni("NewGlobalRef returned null: out of memory"));
        }
        Ok(Self {
            // SAFETY: `g` is a new global reference to the same object, of `T`'s class.
            obj: unsafe { wrap(g) },
        })
    }

    /// Takes `raw`, a new global reference to an instance of `T::NAME`.
    ///
    /// # Safety
    /// As said, and nothing else deletes it.
    pub(crate) unsafe fn from_raw(raw: jobject) -> Self {
        Self {
            // SAFETY: the caller's guarantee.
            obj: unsafe { wrap(raw) },
        }
    }

    /// The same reference, as a superclass or an interface.
    pub fn up<B: Class>(this: Self) -> Global<B>
    where
        T: Is<B>,
    {
        let r = raw(&this.obj);
        core::mem::forget(this);
        // SAFETY: a `T` is a `B`; the reference moves from `this`.
        unsafe { Global::from_raw(r) }
    }
}

impl<T: Class> Deref for Global<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.obj
    }
}

impl<T: Class> Drop for Global<T> {
    fn drop(&mut self) {
        let r = raw(&self.obj);
        vm::with_any_env(|jni| {
            // SAFETY: a live global reference, deleted once, here, on an attached thread.
            unsafe { jni.delete_global_ref(r) }
        });
    }
}

impl<T: Class> fmt::Debug for Global<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Global<{}>", crate::class::dotted(T::NAME))
    }
}
