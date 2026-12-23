//! The Java Native Interface as the runtime calls it: its types, and the functions of its two
//! tables by slot, declared by hand from the specification (`jni.h`, version 1.6). Only the
//! types are public, for the signatures of native methods that bindings export; every call is
//! the runtime's.
//!
//! A `JNIEnv*` points at a pointer to the environment's function table, a `JavaVM*` at a pointer
//! to the invocation table; every function takes the environment (or the VM) first. An
//! environment belongs to one thread.

#![allow(non_camel_case_types)]

use core::ffi::{c_char, c_void};

/// `jint`.
pub type jint = i32;
/// `jlong`.
pub type jlong = i64;
/// `jfloat`.
pub type jfloat = f32;
/// `jboolean`: 0 or 1.
pub type jboolean = u8;

/// What a `JNIEnv*` points at. Opaque: only its address is used.
#[repr(C)]
pub struct JNIEnv {
    _opaque: [u8; 0],
}

/// What a `JavaVM*` points at. Opaque.
#[repr(C)]
pub struct JavaVM {
    _opaque: [u8; 0],
}

/// A reference to a Java object, of any kind (local, global or weak), or null. Neither `Send`
/// nor `Sync`: the runtime's types say which kind it is and where it may go.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct jobject(*mut c_void);

impl jobject {
    /// A reference that came by another way than a call of this crate's: what uses it says that it is good.
    pub const fn new(reference: *mut c_void) -> Self {
        Self(reference)
    }

    pub(crate) const NULL: Self = Self(core::ptr::null_mut());

    pub(crate) fn is_null(self) -> bool {
        self.0.is_null()
    }
}

/// An opaque method identity, valid while its class is loaded.
#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct jmethodID(pub(crate) *mut c_void);

/// An opaque field identity, valid while its class is loaded.
#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct jfieldID(pub(crate) *mut c_void);

/// One argument of a `Call*MethodA`: eight bytes, of which the parameter's type reads its own.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) union jvalue {
    pub(crate) z: jboolean,
    pub(crate) i: jint,
    pub(crate) j: jlong,
    pub(crate) f: jfloat,
    pub(crate) l: jobject,
}

pub(crate) const JNI_OK: jint = 0;
pub(crate) const JNI_EDETACHED: jint = -2;
pub(crate) const JNI_VERSION_1_6: jint = 0x0001_0006;

/// The environment's function table, by slot (`jni.h`'s order; four reserved slots first).
pub(crate) mod slot {
    pub const FIND_CLASS: usize = 6;
    pub const TO_REFLECTED_METHOD: usize = 9;
    pub const IS_ASSIGNABLE_FROM: usize = 11;
    pub const TO_REFLECTED_FIELD: usize = 12;
    pub const THROW: usize = 13;
    pub const THROW_NEW: usize = 14;
    pub const EXCEPTION_OCCURRED: usize = 15;
    pub const EXCEPTION_DESCRIBE: usize = 16;
    pub const EXCEPTION_CLEAR: usize = 17;
    pub const PUSH_LOCAL_FRAME: usize = 19;
    pub const POP_LOCAL_FRAME: usize = 20;
    pub const NEW_GLOBAL_REF: usize = 21;
    pub const DELETE_GLOBAL_REF: usize = 22;
    pub const DELETE_LOCAL_REF: usize = 23;
    pub const IS_SAME_OBJECT: usize = 24;
    pub const NEW_LOCAL_REF: usize = 25;
    pub const NEW_OBJECT_A: usize = 30;
    pub const IS_INSTANCE_OF: usize = 32;
    pub const GET_METHOD_ID: usize = 33;
    pub const CALL_OBJECT_METHOD_A: usize = 36;
    pub const CALL_BOOLEAN_METHOD_A: usize = 39;
    pub const CALL_INT_METHOD_A: usize = 51;
    pub const CALL_LONG_METHOD_A: usize = 54;
    pub const CALL_FLOAT_METHOD_A: usize = 57;
    pub const CALL_VOID_METHOD_A: usize = 63;
    pub const CALL_NONVIRTUAL_OBJECT_METHOD_A: usize = 66;
    pub const CALL_NONVIRTUAL_BOOLEAN_METHOD_A: usize = 69;
    pub const CALL_NONVIRTUAL_INT_METHOD_A: usize = 81;
    pub const CALL_NONVIRTUAL_LONG_METHOD_A: usize = 84;
    pub const CALL_NONVIRTUAL_FLOAT_METHOD_A: usize = 87;
    pub const CALL_NONVIRTUAL_VOID_METHOD_A: usize = 93;
    pub const GET_FIELD_ID: usize = 94;
    pub const GET_OBJECT_FIELD: usize = 95;
    pub const GET_INT_FIELD: usize = 100;
    pub const GET_LONG_FIELD: usize = 101;
    pub const SET_OBJECT_FIELD: usize = 104;
    pub const SET_INT_FIELD: usize = 109;
    pub const SET_LONG_FIELD: usize = 110;
    pub const GET_STATIC_METHOD_ID: usize = 113;
    pub const CALL_STATIC_OBJECT_METHOD_A: usize = 116;
    pub const CALL_STATIC_BOOLEAN_METHOD_A: usize = 119;
    pub const CALL_STATIC_INT_METHOD_A: usize = 131;
    pub const CALL_STATIC_LONG_METHOD_A: usize = 134;
    pub const CALL_STATIC_FLOAT_METHOD_A: usize = 137;
    pub const CALL_STATIC_VOID_METHOD_A: usize = 143;
    pub const GET_STATIC_FIELD_ID: usize = 144;
    pub const GET_STATIC_OBJECT_FIELD: usize = 145;
    pub const GET_STATIC_INT_FIELD: usize = 150;
    pub const GET_STATIC_LONG_FIELD: usize = 151;
    pub const NEW_STRING: usize = 163;
    pub const GET_STRING_LENGTH: usize = 164;
    pub const NEW_OBJECT_ARRAY: usize = 172;
    pub const SET_OBJECT_ARRAY_ELEMENT: usize = 174;
    pub const GET_ARRAY_LENGTH: usize = 171;
    pub const NEW_BYTE_ARRAY: usize = 176;
    pub const GET_BYTE_ARRAY_REGION: usize = 200;
    pub const SET_BYTE_ARRAY_REGION: usize = 208;
    pub const GET_STRING_REGION: usize = 220;
    pub const EXCEPTION_CHECK: usize = 228;
}

/// The invocation table, by slot (three reserved first).
mod vm_slot {
    pub const ATTACH_CURRENT_THREAD: usize = 4;
    pub const DETACH_CURRENT_THREAD: usize = 5;
    pub const GET_ENV: usize = 6;
    pub const ATTACH_CURRENT_THREAD_AS_DAEMON: usize = 7;
}

/// `JavaVMAttachArgs`.
#[repr(C)]
struct AttachArgs {
    version: jint,
    name: *const c_char,
    group: jobject,
}

/// The function in the table `*base`'s slot `i`, as the type `F` its prototype gives.
///
/// # Safety
/// `base` points at a pointer to a JNI function table (an environment or a VM), and `F` is the
/// prototype of its slot `i`, a function pointer.
unsafe fn function<F: Copy>(base: *mut c_void, i: usize) -> F {
    const { assert!(size_of::<F>() == size_of::<*const c_void>()) };
    // SAFETY: `base` points at the table's address (the caller's guarantee); the table has the
    // slot; its entry is a function pointer of the same size as `F`.
    unsafe {
        let table = *base.cast::<*const *const c_void>();
        core::mem::transmute_copy::<*const c_void, F>(&*table.add(i))
    }
}

/// A `JNIEnv*`. Every method is `unsafe`: the caller guarantees what JNI asks of the call (this
/// thread's environment, live references of the right classes, no exception pending but for the
/// calls that deal with one). The runtime's safe types are how those guarantees are kept.
#[derive(Clone, Copy)]
pub(crate) struct Jni(pub(crate) *mut JNIEnv);

macro_rules! call {
    ($jni:expr, $slot:expr, fn($($t:ty),*) -> $r:ty, $($a:expr),*) => {{
        let env = $jni.0;
        // SAFETY: `env` is this thread's live `JNIEnv*` (the caller's guarantee); the slot's
        // prototype is the one written here, from `jni.h`.
        unsafe {
            let f: unsafe extern "C" fn(*mut JNIEnv, $($t),*) -> $r = function(env.cast(), $slot);
            f(env, $($a),*)
        }
    }};
}

/// What a `Call<Type>MethodA` returns, by its type: the slots of the three families.
pub(crate) trait Returned: Copy {
    const VIRTUAL: usize;
    const NONVIRTUAL: usize;
    const STATIC: usize;
}

macro_rules! returned {
    ($t:ty, $v:ident, $n:ident, $s:ident) => {
        impl Returned for $t {
            const VIRTUAL: usize = slot::$v;
            const NONVIRTUAL: usize = slot::$n;
            const STATIC: usize = slot::$s;
        }
    };
}
returned!(
    (),
    CALL_VOID_METHOD_A,
    CALL_NONVIRTUAL_VOID_METHOD_A,
    CALL_STATIC_VOID_METHOD_A
);
returned!(
    jboolean,
    CALL_BOOLEAN_METHOD_A,
    CALL_NONVIRTUAL_BOOLEAN_METHOD_A,
    CALL_STATIC_BOOLEAN_METHOD_A
);
returned!(
    jint,
    CALL_INT_METHOD_A,
    CALL_NONVIRTUAL_INT_METHOD_A,
    CALL_STATIC_INT_METHOD_A
);
returned!(
    jlong,
    CALL_LONG_METHOD_A,
    CALL_NONVIRTUAL_LONG_METHOD_A,
    CALL_STATIC_LONG_METHOD_A
);
returned!(
    jfloat,
    CALL_FLOAT_METHOD_A,
    CALL_NONVIRTUAL_FLOAT_METHOD_A,
    CALL_STATIC_FLOAT_METHOD_A
);
returned!(
    jobject,
    CALL_OBJECT_METHOD_A,
    CALL_NONVIRTUAL_OBJECT_METHOD_A,
    CALL_STATIC_OBJECT_METHOD_A
);

/// What a field holds, by its type: the slots that read and write it.
pub(crate) trait Stored: Copy {
    const GET: usize;
    const SET: usize;
    const GET_STATIC: usize;
}

impl Stored for jint {
    const GET: usize = slot::GET_INT_FIELD;
    const SET: usize = slot::SET_INT_FIELD;
    const GET_STATIC: usize = slot::GET_STATIC_INT_FIELD;
}

impl Stored for jlong {
    const GET: usize = slot::GET_LONG_FIELD;
    const SET: usize = slot::SET_LONG_FIELD;
    const GET_STATIC: usize = slot::GET_STATIC_LONG_FIELD;
}

impl Stored for jobject {
    const GET: usize = slot::GET_OBJECT_FIELD;
    const SET: usize = slot::SET_OBJECT_FIELD;
    const GET_STATIC: usize = slot::GET_STATIC_OBJECT_FIELD;
}

#[allow(clippy::missing_safety_doc)]
impl Jni {
    pub unsafe fn find_class(self, name: *const c_char) -> jobject {
        call!(self, slot::FIND_CLASS, fn(*const c_char) -> jobject, name)
    }

    pub unsafe fn to_reflected_method(
        self,
        class: jobject,
        m: jmethodID,
        is_static: bool,
    ) -> jobject {
        call!(
            self,
            slot::TO_REFLECTED_METHOD,
            fn(jobject, jmethodID, jboolean) -> jobject,
            class,
            m,
            jboolean::from(is_static)
        )
    }

    pub unsafe fn to_reflected_field(
        self,
        class: jobject,
        f: jfieldID,
        is_static: bool,
    ) -> jobject {
        call!(
            self,
            slot::TO_REFLECTED_FIELD,
            fn(jobject, jfieldID, jboolean) -> jobject,
            class,
            f,
            jboolean::from(is_static)
        )
    }

    pub unsafe fn is_assignable_from(self, sub: jobject, sup: jobject) -> bool {
        call!(
            self,
            slot::IS_ASSIGNABLE_FROM,
            fn(jobject, jobject) -> jboolean,
            sub,
            sup
        ) != 0
    }

    pub unsafe fn throw(self, t: jobject) -> jint {
        call!(self, slot::THROW, fn(jobject) -> jint, t)
    }

    pub unsafe fn throw_new(self, class: jobject, message: *const c_char) -> jint {
        call!(
            self,
            slot::THROW_NEW,
            fn(jobject, *const c_char) -> jint,
            class,
            message
        )
    }

    pub unsafe fn exception_occurred(self) -> jobject {
        call!(self, slot::EXCEPTION_OCCURRED, fn() -> jobject,)
    }

    pub unsafe fn exception_describe(self) {
        call!(self, slot::EXCEPTION_DESCRIBE, fn() -> (),)
    }

    pub unsafe fn exception_clear(self) {
        call!(self, slot::EXCEPTION_CLEAR, fn() -> (),)
    }

    pub unsafe fn exception_check(self) -> bool {
        call!(self, slot::EXCEPTION_CHECK, fn() -> jboolean,) != 0
    }

    pub unsafe fn push_local_frame(self, capacity: jint) -> jint {
        call!(self, slot::PUSH_LOCAL_FRAME, fn(jint) -> jint, capacity)
    }

    pub unsafe fn pop_local_frame(self, result: jobject) -> jobject {
        call!(self, slot::POP_LOCAL_FRAME, fn(jobject) -> jobject, result)
    }

    pub unsafe fn new_global_ref(self, o: jobject) -> jobject {
        call!(self, slot::NEW_GLOBAL_REF, fn(jobject) -> jobject, o)
    }

    pub unsafe fn delete_global_ref(self, o: jobject) {
        call!(self, slot::DELETE_GLOBAL_REF, fn(jobject) -> (), o)
    }

    pub unsafe fn delete_local_ref(self, o: jobject) {
        call!(self, slot::DELETE_LOCAL_REF, fn(jobject) -> (), o)
    }

    pub unsafe fn new_local_ref(self, o: jobject) -> jobject {
        call!(self, slot::NEW_LOCAL_REF, fn(jobject) -> jobject, o)
    }

    pub unsafe fn new_object(self, class: jobject, m: jmethodID, args: *const jvalue) -> jobject {
        call!(
            self,
            slot::NEW_OBJECT_A,
            fn(jobject, jmethodID, *const jvalue) -> jobject,
            class,
            m,
            args
        )
    }

    pub unsafe fn is_same_object(self, a: jobject, b: jobject) -> bool {
        call!(
            self,
            slot::IS_SAME_OBJECT,
            fn(jobject, jobject) -> jboolean,
            a,
            b
        ) != 0
    }

    pub unsafe fn is_instance_of(self, o: jobject, class: jobject) -> bool {
        call!(
            self,
            slot::IS_INSTANCE_OF,
            fn(jobject, jobject) -> jboolean,
            o,
            class
        ) != 0
    }

    pub unsafe fn get_method_id(
        self,
        class: jobject,
        name: *const c_char,
        sig: *const c_char,
        is_static: bool,
    ) -> jmethodID {
        let s = if is_static {
            slot::GET_STATIC_METHOD_ID
        } else {
            slot::GET_METHOD_ID
        };
        call!(
            self,
            s,
            fn(jobject, *const c_char, *const c_char) -> jmethodID,
            class,
            name,
            sig
        )
    }

    pub unsafe fn get_field_id(
        self,
        class: jobject,
        name: *const c_char,
        sig: *const c_char,
        is_static: bool,
    ) -> jfieldID {
        let s = if is_static {
            slot::GET_STATIC_FIELD_ID
        } else {
            slot::GET_FIELD_ID
        };
        call!(
            self,
            s,
            fn(jobject, *const c_char, *const c_char) -> jfieldID,
            class,
            name,
            sig
        )
    }

    pub unsafe fn call_virtual<R: Returned>(self, o: jobject, m: jmethodID, a: *const jvalue) -> R {
        call!(
            self,
            R::VIRTUAL,
            fn(jobject, jmethodID, *const jvalue) -> R,
            o,
            m,
            a
        )
    }

    pub unsafe fn call_nonvirtual<R: Returned>(
        self,
        o: jobject,
        class: jobject,
        m: jmethodID,
        a: *const jvalue,
    ) -> R {
        call!(
            self,
            R::NONVIRTUAL,
            fn(jobject, jobject, jmethodID, *const jvalue) -> R,
            o,
            class,
            m,
            a
        )
    }

    pub unsafe fn call_static<R: Returned>(
        self,
        class: jobject,
        m: jmethodID,
        a: *const jvalue,
    ) -> R {
        call!(
            self,
            R::STATIC,
            fn(jobject, jmethodID, *const jvalue) -> R,
            class,
            m,
            a
        )
    }

    pub unsafe fn get_field<T: Stored>(self, o: jobject, f: jfieldID) -> T {
        call!(self, T::GET, fn(jobject, jfieldID) -> T, o, f)
    }

    pub unsafe fn set_field<T: Stored>(self, o: jobject, f: jfieldID, v: T) {
        call!(self, T::SET, fn(jobject, jfieldID, T) -> (), o, f, v)
    }

    pub unsafe fn get_static_field<T: Stored>(self, class: jobject, f: jfieldID) -> T {
        call!(self, T::GET_STATIC, fn(jobject, jfieldID) -> T, class, f)
    }

    pub unsafe fn new_string(self, units: *const u16, len: jint) -> jobject {
        call!(
            self,
            slot::NEW_STRING,
            fn(*const u16, jint) -> jobject,
            units,
            len
        )
    }

    pub unsafe fn get_array_length(self, array: jobject) -> jint {
        call!(self, slot::GET_ARRAY_LENGTH, fn(jobject) -> jint, array)
    }

    pub unsafe fn new_byte_array(self, len: jint) -> jobject {
        call!(self, slot::NEW_BYTE_ARRAY, fn(jint) -> jobject, len)
    }

    pub unsafe fn get_byte_array_region(self, a: jobject, start: jint, len: jint, out: *mut i8) {
        call!(
            self,
            slot::GET_BYTE_ARRAY_REGION,
            fn(jobject, jint, jint, *mut i8) -> (),
            a,
            start,
            len,
            out
        )
    }

    pub unsafe fn set_byte_array_region(self, a: jobject, start: jint, len: jint, from: *const i8) {
        call!(
            self,
            slot::SET_BYTE_ARRAY_REGION,
            fn(jobject, jint, jint, *const i8) -> (),
            a,
            start,
            len,
            from
        )
    }

    pub unsafe fn new_object_array(self, len: jint, class: jobject, init: jobject) -> jobject {
        call!(
            self,
            slot::NEW_OBJECT_ARRAY,
            fn(jint, jobject, jobject) -> jobject,
            len,
            class,
            init
        )
    }

    pub unsafe fn set_object_array_element(self, array: jobject, index: jint, value: jobject) {
        call!(
            self,
            slot::SET_OBJECT_ARRAY_ELEMENT,
            fn(jobject, jint, jobject) -> (),
            array,
            index,
            value
        )
    }

    pub unsafe fn get_string_length(self, s: jobject) -> jint {
        call!(self, slot::GET_STRING_LENGTH, fn(jobject) -> jint, s)
    }

    pub unsafe fn get_string_region(self, s: jobject, start: jint, len: jint, out: *mut u16) {
        call!(
            self,
            slot::GET_STRING_REGION,
            fn(jobject, jint, jint, *mut u16) -> (),
            s,
            start,
            len,
            out
        )
    }
}

/// A `JavaVM*`: valid for the life of the process, on any thread.
#[derive(Clone, Copy)]
pub(crate) struct Vm(pub(crate) *mut JavaVM);

// SAFETY: a `JavaVM*` may be used from any thread (JNI, "Invocation API").
unsafe impl Send for Vm {}
// SAFETY: as above.
unsafe impl Sync for Vm {}

/// What `GetEnv` found for the calling thread.
pub(crate) enum Attached {
    Yes(Jni),
    No,
    Failed,
}

#[allow(clippy::missing_safety_doc)]
impl Vm {
    pub unsafe fn get_env(self) -> Attached {
        let mut env: *mut c_void = core::ptr::null_mut();
        // SAFETY: the VM is live (the caller's guarantee); the slot's prototype is `jni.h`'s.
        let r = unsafe {
            let f: unsafe extern "C" fn(*mut JavaVM, *mut *mut c_void, jint) -> jint =
                function(self.0.cast(), vm_slot::GET_ENV);
            f(self.0, &mut env, JNI_VERSION_1_6)
        };
        match r {
            JNI_OK if !env.is_null() => Attached::Yes(Jni(env.cast())),
            JNI_EDETACHED => Attached::No,
            _ => Attached::Failed,
        }
    }

    pub unsafe fn attach(self, name: *const c_char, daemon: bool) -> Option<Jni> {
        let mut env: *mut c_void = core::ptr::null_mut();
        let args = AttachArgs {
            version: JNI_VERSION_1_6,
            name,
            group: jobject::NULL,
        };
        let s = if daemon {
            vm_slot::ATTACH_CURRENT_THREAD_AS_DAEMON
        } else {
            vm_slot::ATTACH_CURRENT_THREAD
        };
        // SAFETY: the VM is live; the slot's prototype is `jni.h`'s.
        let r = unsafe {
            let f: unsafe extern "C" fn(*mut JavaVM, *mut *mut c_void, *const AttachArgs) -> jint =
                function(self.0.cast(), s);
            f(self.0, &mut env, &args)
        };
        (r == JNI_OK && !env.is_null()).then(|| Jni(env.cast()))
    }

    pub unsafe fn detach(self) -> jint {
        // SAFETY: the VM is live; the slot's prototype is `jni.h`'s.
        unsafe {
            let f: unsafe extern "C" fn(*mut JavaVM) -> jint =
                function(self.0.cast(), vm_slot::DETACH_CURRENT_THREAD);
            f(self.0)
        }
    }
}
