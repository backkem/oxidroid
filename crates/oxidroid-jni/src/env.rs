//! A thread's environment for one frame: every call into Java goes through it.

use core::marker::PhantomData;
use std::sync::atomic::Ordering;

use crate::class::{
    Class, Constructor, FINAL, Field, Id, LOOKUPS, Loaded, Method, NOT_INSTANTIABLE, REACHABLE,
    Shared, c, dotted,
};
use crate::raw::{JNIEnv, Jni, jint, jobject};
use crate::refs::{raw, view};
use crate::sig::{Args, Ret, Seal, Sig, returned};
use crate::{Error, JClass, JString, Local, Object, Throwable, vm};

/// This thread's JNI environment, for the frame `'l`: a native call, an attached closure
/// ([`attach`](crate::attach)) or a local frame ([`Env::frame`]). Local references it makes live
/// in that frame (`Local<'l, _>`).
///
/// It is neither `Send` nor `Sync`, and is only ever lent (`&mut Env<'l>`) to a closure that is
/// generic over `'l`, so nothing made in the frame can outlive it. Every call that makes a
/// reference takes it by `&mut`: inside an inner frame the outer one is borrowed, and no
/// reference of it can be made there by mistake.
///
/// ```compile_fail,E0500
/// fn wrong<'l>(env: &mut oxidroid_jni::Env<'l>) -> Result<(), oxidroid_jni::Error<'l>> {
///     let mut kept = None;
///     env.frame(4, |inner| {
///         kept = Some(env.string("made in the inner frame, as the outer one's")?);
///         let _ = inner;
///         Ok(())
///     })
/// }
/// ```
pub struct Env<'l> {
    jni: Jni,
    _frame: PhantomData<fn(&'l ()) -> &'l ()>,
}

/// What is looked up: a method, or a constructor.
#[derive(Clone, Copy)]
enum Member {
    Method(&'static Method),
    Constructor(&'static Constructor),
}

/// Whose lookup it is: the bindings' (only what is `public` or `protected`), or the runtime's
/// own, of members it knows (the reflection the check itself calls).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Access {
    Bindings,
    Runtime,
}

/// What a method's call is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    Virtual,
    Nonvirtual,
    Static,
}

impl<'l> Env<'l> {
    /// # Safety
    /// `jni` is this thread's environment, and the frame `'l` (chosen by the caller, a closure
    /// generic over it) lasts while the value is used.
    pub(crate) unsafe fn new(jni: Jni) -> Self {
        Self {
            jni,
            _frame: PhantomData,
        }
    }

    pub(crate) fn jni(&self) -> Jni {
        self.jni
    }

    /// This thread's environment and the reference to `obj` as they are, for a function of a native library that
    /// takes them (`ANativeWindow_fromSurface`). Both are good for as long as `call` runs, on this thread; the
    /// reference is not `call`'s to delete, and an exception it leaves pending is met by the next call of Java.
    pub fn lend<T: Class, R>(
        &mut self,
        obj: &T,
        call: impl FnOnce(*mut JNIEnv, jobject) -> R,
    ) -> R {
        call(self.jni.0, raw(obj))
    }

    /// `Ok`, or the pending exception taken (cleared) as an error.
    pub(crate) fn check(&mut self) -> Result<(), Error<'l>> {
        // SAFETY: this thread's environment; these three may be called with an exception
        // pending.
        unsafe {
            if !self.jni.exception_check() {
                return Ok(());
            }
            let t = self.jni.exception_occurred();
            self.jni.exception_clear();
            // SAFETY: `ExceptionOccurred` gives a new local reference to a `Throwable`.
            match Local::from_raw(self.jni, t) {
                Some(t) => Err(Error::Thrown(t)),
                None => Err(Error::Jni("an exception was pending, then none")),
            }
        }
    }

    /// The class `T`, looked up once through the app's class loader and kept.
    pub(crate) fn class<T: Class>(&mut self) -> Result<&'static Loaded, Error<'l>> {
        let cell = T::cell();
        if cell.name != T::NAME {
            return Err(Error::Bindings(format!(
                "{} keeps its class in the cell of {}",
                dotted(T::NAME),
                dotted(cell.name)
            )));
        }
        if let Some(loaded) = cell.loaded.get() {
            return Ok(loaded);
        }
        let local = vm::load_class(self, T::NAME)?;
        // The bindings' tree must be Java's: `T` is a subclass of what it dereferences to.
        if T::NAME != <T::Super as Class>::NAME {
            let sup = self.class::<T::Super>()?.class.0;
            // SAFETY: two live class references.
            if !unsafe { self.jni.is_assignable_from(raw(&*local), sup) } {
                return Err(Error::Bindings(format!(
                    "{} is not a subclass of {}",
                    dotted(T::NAME),
                    dotted(<T::Super as Class>::NAME)
                )));
            }
        }
        let modifiers = self.modifiers(&local)?;
        // SAFETY: a live local reference to the class.
        let global = unsafe { self.jni.new_global_ref(raw(&*local)) };
        if global.is_null() {
            return Err(Error::Jni("NewGlobalRef returned null: out of memory"));
        }
        let loaded = Loaded {
            class: Shared(global),
            modifiers,
        };
        if let Err(lost) = cell.loaded.set(loaded) {
            // Another thread kept it first: this one's reference is not needed.
            // SAFETY: the global reference just made, never shared.
            unsafe { self.jni.delete_global_ref(lost.class.0) };
        }
        cell.loaded
            .get()
            .ok_or(Error::Jni("a class was kept and then not"))
    }

    /// `java.lang.Class.getModifiers()` of `class`.
    fn modifiers(&mut self, class: &Object) -> Result<i32, Error<'l>> {
        static GET_MODIFIERS: Method = Method::new("getModifiers");
        let class_class = self.class_raw_by_name(c"java/lang/Class")?;
        let id = self.method_id::<(), i32>(
            Member::Method(&GET_MODIFIERS),
            "java/lang/Class",
            class_class,
            How::Virtual,
            Access::Runtime,
        )?;
        // SAFETY: `class` is a live `Class`; the method takes nothing and returns an `int`.
        let m: jint = unsafe { self.jni.call_virtual(raw(class), id, core::ptr::null()) };
        self.check()?;
        Ok(m)
    }

    /// `java.lang.reflect.Member.getModifiers()` of `member`, a reflected method, constructor or
    /// field (a local reference, deleted here).
    fn member_modifiers(&mut self, member: jobject) -> Result<i32, Error<'l>> {
        static GET_MODIFIERS: Method = Method::new("getModifiers");
        // SAFETY: a new local reference, or null with an exception pending.
        let member = unsafe { Local::<Object>::from_raw(self.jni, member) };
        self.check()?;
        let member = member.ok_or(Error::Jni("a member could not be reflected"))?;
        let member_class = self.class_raw_by_name(c"java/lang/reflect/Member")?;
        let id = self.method_id::<(), i32>(
            Member::Method(&GET_MODIFIERS),
            "java/lang/reflect/Member",
            member_class,
            How::Virtual,
            Access::Runtime,
        )?;
        // SAFETY: `member` is a live `Member`; the method takes nothing and returns an `int`.
        let m: jint = unsafe { self.jni.call_virtual(raw(&*member), id, core::ptr::null()) };
        self.check()?;
        Ok(m)
    }

    /// A system class by `FindClass`, which every class loader sees; a local reference.
    fn class_raw_by_name(&mut self, name: &core::ffi::CStr) -> Result<jobject, Error<'l>> {
        // SAFETY: no exception is pending (the runtime clears each); a valid name.
        let c = unsafe { self.jni.find_class(name.as_ptr()) };
        self.check()?;
        if c.is_null() {
            return Err(Error::Missing(name.to_string_lossy().into_owned()));
        }
        Ok(c)
    }

    /// The identity of `member` in `class` (named `class_name`), for the call `how` with the
    /// signature of `A` and `R`: looked up once, then compared. A method named like a constructor
    /// is refused, and, for bindings, one that is neither `public` nor `protected`.
    fn method_id<A: Args, R: Seal>(
        &mut self,
        member: Member,
        class_name: &'static str,
        class: jobject,
        how: How,
        access: Access,
    ) -> Result<crate::raw::jmethodID, Error<'l>> {
        let (name, cell) = match member {
            Member::Method(m) => {
                if m.name.starts_with('<') {
                    return Err(Error::Bindings(format!(
                        "{}.{} is not a method: a constructor is called by Env::new_object, \
                         with a Constructor",
                        dotted(class_name),
                        m.name
                    )));
                }
                (m.name, &m.id)
            }
            Member::Constructor(c) => ("<init>", &c.id),
        };
        let is_static = how == How::Static;
        if let Some(id) = cell.get() {
            let mut sig = Sig::compare(&id.sig);
            sig.method::<A, R>();
            if id.class != class_name || id.is_static != is_static || !sig.same() {
                return Err(Error::Bindings(format!(
                    "the method cell of {}.{}{} is used for another signature or class",
                    dotted(id.class),
                    name,
                    id.sig
                )));
            }
            return Ok(id.id);
        }
        let mut sig = Sig::write();
        sig.method::<A, R>();
        let sig = sig.written();
        // A member newer than the device is refused before it is looked up: a method of that
        // name the device has (a draft of the API, or another member) is never called for it.
        if let Member::Method(Method {
            since: Some(since), ..
        }) = member
            && let Some(device) = crate::level::device_level(self)
            && let Some(words) = crate::level::refusal(
                &format!(
                    "{}{}.{name}{sig}",
                    if is_static { "static " } else { "" },
                    dotted(class_name)
                ),
                *since,
                device,
            )
        {
            return Err(Error::Newer(words));
        }
        LOOKUPS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: `class` is a live class reference; the strings are NUL-terminated; no
        // exception is pending.
        let id = unsafe {
            self.jni
                .get_method_id(class, c(name).as_ptr(), c(&sig).as_ptr(), is_static)
        };
        if id.0.is_null() {
            // `NoSuchMethodError`, pending: taken, and said in words.
            let _ = self.check();
            return Err(Error::Missing(format!(
                "{}{}.{name}{sig}",
                if is_static { "static " } else { "" },
                dotted(class_name),
            )));
        }
        let modifiers = match access {
            Access::Runtime => 0,
            Access::Bindings => {
                // SAFETY: `id` is a method of `class`, static as said.
                let member = unsafe { self.jni.to_reflected_method(class, id, is_static) };
                let modifiers = self.member_modifiers(member)?;
                if modifiers & REACHABLE == 0 {
                    return Err(Error::Bindings(format!(
                        "{}.{name}{sig} is neither public nor protected: bindings call only what \
                         Java outside its package may",
                        dotted(class_name),
                    )));
                }
                modifiers
            }
        };
        let _ = cell.set(Id {
            id,
            class: class_name,
            is_static,
            sig,
            modifiers,
        });
        Ok(id)
    }

    /// The identity of the field `cell` in `class`, as `method_id`; its modifiers kept.
    fn field_id<T: Seal>(
        &mut self,
        cell: &'static Field,
        class_name: &'static str,
        class: jobject,
        is_static: bool,
    ) -> Result<&'static Id<crate::raw::jfieldID>, Error<'l>> {
        if let Some(id) = cell.id.get() {
            let mut sig = Sig::compare(&id.sig);
            T::sig(&mut sig);
            if id.class != class_name || id.is_static != is_static || !sig.same() {
                return Err(Error::Bindings(format!(
                    "the field cell of {}.{} is used for another type or class",
                    dotted(id.class),
                    cell.name
                )));
            }
            return Ok(id);
        }
        let mut sig = Sig::write();
        T::sig(&mut sig);
        let sig = sig.written();
        LOOKUPS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: as in `method_id`.
        let id = unsafe {
            self.jni
                .get_field_id(class, c(cell.name).as_ptr(), c(&sig).as_ptr(), is_static)
        };
        if id.0.is_null() {
            let _ = self.check();
            return Err(Error::Missing(format!(
                "{}field {}.{} of type {sig}",
                if is_static { "static " } else { "" },
                dotted(class_name),
                cell.name
            )));
        }
        // SAFETY: `id` is a field of `class`, static as said.
        let member = unsafe { self.jni.to_reflected_field(class, id, is_static) };
        let modifiers = self.member_modifiers(member)?;
        let _ = cell.id.set(Id {
            id,
            class: class_name,
            is_static,
            sig,
            modifiers,
        });
        cell.id
            .get()
            .ok_or(Error::Jni("a field was kept and then not"))
    }

    fn invoke<C: Class, A: Args, R: Ret<'l>>(
        &mut self,
        this: Option<&C>,
        m: &'static Method,
        how: How,
        args: A,
    ) -> Result<R, Error<'l>> {
        let class = self.class::<C>()?.class.0;
        let id =
            self.method_id::<A, R>(Member::Method(m), C::NAME, class, how, Access::Bindings)?;
        let values = args.values();
        let at = values.as_ptr();
        let obj = this.map_or(jobject::NULL, raw);
        // SAFETY: `obj` is a live `C` (or the call is static), `id` is `C`'s method with the
        // signature written from `A` and `R`, the values are `A`'s; no exception is pending.
        let r: R::Raw = unsafe {
            match how {
                How::Virtual => self.jni.call_virtual(obj, id, at),
                How::Nonvirtual => self.jni.call_nonvirtual(obj, class, id, at),
                How::Static => self.jni.call_static(class, id, at),
            }
        };
        returned::<R>(self, r)?
            .ok_or_else(|| Error::Null(format!("{}.{}", dotted(C::NAME), m.name)))
    }

    /// Calls the instance method `m` of `C` on `this`, virtually: an override runs, Rust's
    /// included. Its signature is written from `A` and `R`.
    pub fn call<C: Class, A: Args, R: Ret<'l>>(
        &mut self,
        this: &C,
        m: &'static Method,
        args: A,
    ) -> Result<R, Error<'l>> {
        self.invoke(Some(this), m, How::Virtual, args)
    }

    /// Calls `C`'s own implementation of `m` on `this`, whatever overrides it: Java's
    /// `super.m()` from a subclass of `C`.
    pub fn call_nonvirtual<C: Class, A: Args, R: Ret<'l>>(
        &mut self,
        this: &C,
        m: &'static Method,
        args: A,
    ) -> Result<R, Error<'l>> {
        self.invoke(Some(this), m, How::Nonvirtual, args)
    }

    /// Calls the static method `m` of `C`.
    pub fn call_static<C: Class, A: Args, R: Ret<'l>>(
        &mut self,
        m: &'static Method,
        args: A,
    ) -> Result<R, Error<'l>> {
        self.invoke::<C, A, R>(None, m, How::Static, args)
    }

    /// A new `C`, by its constructor `m` that takes `A`. An abstract class or an interface is
    /// refused in words.
    pub fn new_object<C: Class, A: Args>(
        &mut self,
        m: &'static Constructor,
        args: A,
    ) -> Result<Local<'l, C>, Error<'l>> {
        let loaded = self.class::<C>()?;
        if loaded.modifiers & NOT_INSTANTIABLE != 0 {
            return Err(Error::Abstract(dotted(C::NAME)));
        }
        let class = loaded.class.0;
        let id = self.method_id::<A, ()>(
            Member::Constructor(m),
            C::NAME,
            class,
            How::Virtual,
            Access::Bindings,
        )?;
        let values = args.values();
        // SAFETY: `class` is a class that has instances, `id` its constructor with the signature
        // of `A`; no exception is pending.
        let o = unsafe { self.jni.new_object(class, id, values.as_ptr()) };
        self.check()?;
        // SAFETY: a new local reference to a `C`, of this frame.
        unsafe { Local::from_raw(self.jni, o) }
            .ok_or_else(|| Error::Null(format!("new {}", dotted(C::NAME))))
    }

    /// The instance field `f` of `C`, of `this`.
    pub fn get_field<C: Class, T: FieldValue>(
        &mut self,
        this: &C,
        f: &'static Field,
    ) -> Result<T, Error<'l>> {
        let class = self.class::<C>()?.class.0;
        let id = self.field_id::<T>(f, C::NAME, class, false)?;
        let id = id.id;
        // SAFETY: `this` is a live `C`, `id` its field of `T`'s type.
        let v = unsafe {
            self.jni
                .get_field::<<T as sealed::Field>::Raw>(raw(this), id)
        };
        self.check()?;
        Ok(<T as sealed::Field>::from_raw(v))
    }

    /// Sets the instance field `f` of `C`, of `this`: only a field that is `public` or `protected`
    /// and not `final`, as Java outside its class's package may. Others are refused in words: a
    /// private or final field may hold what the runtime itself relies on (`String.count`).
    pub fn set_field<C: Class, T: FieldValue>(
        &mut self,
        this: &C,
        f: &'static Field,
        value: T,
    ) -> Result<(), Error<'l>> {
        let class = self.class::<C>()?.class.0;
        let id = self.field_id::<T>(f, C::NAME, class, false)?;
        if id.modifiers & REACHABLE == 0 || id.modifiers & FINAL != 0 {
            return Err(Error::Bindings(format!(
                "field {}.{} is {}: bindings write only a public or protected field that is not \
                 final",
                dotted(C::NAME),
                f.name,
                if id.modifiers & FINAL != 0 {
                    "final"
                } else {
                    "neither public nor protected"
                }
            )));
        }
        let id = id.id;
        // SAFETY: as in `get_field`.
        unsafe {
            self.jni.set_field::<<T as sealed::Field>::Raw>(
                raw(this),
                id,
                sealed::Field::into_raw(value),
            )
        };
        self.check()
    }

    /// The static field `f` of `C`.
    pub fn get_static_field<C: Class, T: FieldValue>(
        &mut self,
        f: &'static Field,
    ) -> Result<T, Error<'l>> {
        let class = self.class::<C>()?.class.0;
        let id = self.field_id::<T>(f, C::NAME, class, true)?;
        let id = id.id;
        // SAFETY: `class` is `C`, `id` its static field of `T`'s type.
        let v = unsafe {
            self.jni
                .get_static_field::<<T as sealed::Field>::Raw>(class, id)
        };
        self.check()?;
        Ok(<T as sealed::Field>::from_raw(v))
    }

    /// The instance field `f` of `C` that holds a reference, of `this`, as the `T` its declared type
    /// is (the lookup matches the type exactly); null is `None`. Read only: the bindings write no
    /// reference field yet.
    pub fn get_object_field<C: Class, T: Class>(
        &mut self,
        this: &C,
        f: &'static Field,
    ) -> Result<Option<Local<'l, T>>, Error<'l>> {
        let class = self.class::<C>()?.class.0;
        let id = self
            .field_id::<Option<Local<'l, T>>>(f, C::NAME, class, false)?
            .id;
        // SAFETY: `this` is a live `C`, `id` its field whose type is `T`'s class.
        let o = unsafe { self.jni.get_field::<jobject>(raw(this), id) };
        self.check()?;
        // SAFETY: a new local reference to a `T` or null, of this frame.
        Ok(unsafe { Local::from_raw(self.jni, o) })
    }

    /// The static field `f` of `C` that holds a reference, as [`Env::get_object_field`].
    pub fn get_static_object_field<C: Class, T: Class>(
        &mut self,
        f: &'static Field,
    ) -> Result<Option<Local<'l, T>>, Error<'l>> {
        let class = self.class::<C>()?.class.0;
        let id = self
            .field_id::<Option<Local<'l, T>>>(f, C::NAME, class, true)?
            .id;
        // SAFETY: `class` is `C`, `id` its static field whose type is `T`'s class.
        let o = unsafe { self.jni.get_static_field::<jobject>(class, id) };
        self.check()?;
        // SAFETY: a new local reference to a `T` or null, of this frame.
        Ok(unsafe { Local::from_raw(self.jni, o) })
    }

    /// Whether `a` and `b` are the same object (JNI's `IsSameObject`): two references, of any
    /// kind, to one object.
    pub fn same<A: Class, B: Class>(&mut self, a: &A, b: &B) -> bool {
        // SAFETY: two live references.
        unsafe { self.jni.is_same_object(raw(a), raw(b)) }
    }

    /// Whether `obj` is an instance of `T`: asks Java.
    pub fn is_instance<T: Class, S: Class>(&mut self, obj: &S) -> Result<bool, Error<'l>> {
        let class = self.class::<T>()?.class.0;
        // SAFETY: a live reference and a live class.
        Ok(unsafe { self.jni.is_instance_of(raw(obj), class) })
    }

    /// `obj` as a `T`, down the tree or across to an interface, if Java says it is one; the same
    /// reference, borrowed.
    pub fn cast<'a, T: Class, S: Class>(&mut self, obj: &'a S) -> Result<Option<&'a T>, Error<'l>> {
        if !self.is_instance::<T, S>(obj)? {
            return Ok(None);
        }
        let r = (obj as *const S).cast::<jobject>();
        // SAFETY: Java said `obj` is a `T`; `S` and `T` are both `#[repr(transparent)]` over a
        // `jobject`; the view lives as long as `obj`.
        Ok(Some(unsafe { view::<T>(&*r) }))
    }

    /// Runs `f` in a new local frame with room for `capacity` references: every local reference
    /// made in it is deleted when it ends. An exception it returns is kept for this frame. The
    /// frame ends also when `f` panics (a guard pops it), so a panic caught further out leaves the
    /// frames as they were.
    pub fn frame<R>(
        &mut self,
        capacity: u16,
        f: impl for<'i> FnOnce(&mut Env<'i>) -> Result<R, Error<'i>>,
    ) -> Result<R, Error<'l>> {
        /// Pops the frame unless disarmed: what ends it when `f` unwinds.
        struct Pop(Jni);
        impl Drop for Pop {
            fn drop(&mut self) {
                // SAFETY: the frame `frame` pushed, on this thread, which `f` left by unwinding;
                // its locals were dropped as it unwound. An exception may be pending: popping a
                // frame is allowed then.
                unsafe { self.0.pop_local_frame(jobject::NULL) };
            }
        }
        // SAFETY: no exception is pending.
        if unsafe { self.jni.push_local_frame(jint::from(capacity)) } != 0 {
            self.check()?;
            return Err(Error::Jni("PushLocalFrame failed"));
        }
        let pop = Pop(self.jni);
        // SAFETY: the inner frame is this thread's, and lasts until it is popped below; `self`
        // is borrowed meanwhile, so no reference of the outer frame is made in it.
        let mut inner = unsafe { Env::new(self.jni) };
        let r = f(&mut inner);
        core::mem::forget(pop);
        match r {
            Ok(v) => {
                // SAFETY: the frame pushed above; every local of it is gone (none can leave `f`).
                unsafe { self.jni.pop_local_frame(jobject::NULL) };
                Ok(v)
            }
            Err(Error::Thrown(t)) => {
                // The exception goes on to this frame: `PopLocalFrame` makes it a local here.
                let t = Local::into_raw(t);
                // SAFETY: the frame pushed above; `t` is a live local of it, given back.
                let kept = unsafe { self.jni.pop_local_frame(t) };
                // SAFETY: a new local reference to the same `Throwable`, in this frame.
                match unsafe { Local::<Throwable>::from_raw(self.jni, kept) } {
                    Some(t) => Err(Error::Thrown(t)),
                    None => Err(Error::Jni("PopLocalFrame lost an exception")),
                }
            }
            Err(other) => {
                // SAFETY: as in `Ok`.
                unsafe { self.jni.pop_local_frame(jobject::NULL) };
                Err(promote(other))
            }
        }
    }

    /// `value`, returned by a method whose Java type is a type variable (erased to `B`), as the
    /// `T` the bindings say it is: Java is asked, and an object that is no `T` (which erasure lets
    /// through) is refused in words naming `what` returned it. What a generic class's method
    /// returns goes through this before Rust sees it.
    pub fn checked<T: Class, B: Class>(
        &mut self,
        value: Option<Local<'l, B>>,
        what: &str,
    ) -> Result<Option<Local<'l, T>>, Error<'l>> {
        let Some(value) = value else { return Ok(None) };
        if !self.is_instance::<T, B>(&value)? {
            return Err(Error::WrongType(format!(
                "{what} returned an object that is not a {}",
                dotted(T::NAME)
            )));
        }
        let r = Local::into_raw(value);
        // SAFETY: Java said the object is a `T`; the reference moves from `value`, of this frame.
        Ok(unsafe { Local::from_raw(self.jni, r) })
    }

    /// The `java.lang.Class` of `T`, through the app's loader: what a generic method that takes
    /// `Class<T>` is given, so that `T` is said once, by Rust's type.
    pub fn class_object<T: Class>(&mut self) -> Result<Local<'l, JClass>, Error<'l>> {
        let class = self.class::<T>()?.class.0;
        // SAFETY: a live global reference to a class; a new local reference of this frame.
        let local = unsafe { self.jni.new_local_ref(class) };
        // SAFETY: a new local reference to a `Class`, or null.
        unsafe { Local::from_raw(self.jni, local) }
            .ok_or(Error::Jni("NewLocalRef returned null: out of memory"))
    }

    /// A Java string of `text`: [`JString::new`].
    pub fn string(&mut self, text: &str) -> Result<Local<'l, JString>, Error<'l>> {
        JString::new(self, text)
    }
}

/// An error of an inner frame that holds no reference, for an outer one.
fn promote<'o>(e: Error<'_>) -> Error<'o> {
    match e {
        Error::Thrown(_) => Error::Jni("an exception was lost between frames"),
        Error::Missing(s) => Error::Missing(s),
        Error::Newer(s) => Error::Newer(s),
        Error::Null(s) => Error::Null(s),
        Error::Closed(s) => Error::Closed(s),
        Error::NoFactory(s) => Error::NoFactory(s),
        Error::WrongType(s) => Error::WrongType(s),
        Error::Abstract(s) => Error::Abstract(s),
        Error::Bindings(s) => Error::Bindings(s),
        Error::NotLoaded => Error::NotLoaded,
        Error::Jni(s) => Error::Jni(s),
    }
}

/// A type a field may hold: `int`, `long`.
pub trait FieldValue: Seal + sealed::Field {}
impl FieldValue for i32 {}
impl FieldValue for i64 {}

mod sealed {
    pub trait Field {
        type Raw: crate::raw::Stored;
        fn from_raw(raw: Self::Raw) -> Self;
        fn into_raw(self) -> Self::Raw;
    }
    impl Field for i32 {
        type Raw = crate::raw::jint;
        fn from_raw(raw: i32) -> i32 {
            raw
        }
        fn into_raw(self) -> i32 {
            self
        }
    }
    impl Field for i64 {
        type Raw = crate::raw::jlong;
        fn from_raw(raw: i64) -> i64 {
            raw
        }
        fn into_raw(self) -> i64 {
            self
        }
    }
}
