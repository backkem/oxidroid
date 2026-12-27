//! `android.app.NativeActivity`, and `rust.android.app.NativeActivity$Rust`, through which Rust
//! extends it: the class Android makes by name, from the manifest's `<activity android:name>`, for
//! an app that is to hear what only an activity's own class is told: `NativeActivity` itself passes
//! none of it on.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jint, jlong, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method};

use crate::android::app::Activity;
use crate::android::content::{Context, Intent};

/// `public class android.app.NativeActivity`: the activity class the apps name in their manifests:
/// what an intent that opens one names.
#[repr(transparent)]
pub struct NativeActivity(Activity);

// SAFETY: generated from `android/app/NativeActivity.class`: `#[repr(transparent)]` over
// `Activity`, its superclass; its own cell.
unsafe impl Class for NativeActivity {
    const NAME: &'static str = "android/app/NativeActivity";
    type Super = Activity;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(NativeActivity::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its bound ancestors `Activity` and `Context` (its
// interfaces have no bindings).
unsafe impl Is<NativeActivity> for NativeActivity {}
// SAFETY: as above.
unsafe impl Is<Activity> for NativeActivity {}
// SAFETY: as above.
unsafe impl Is<Context> for NativeActivity {}

impl Deref for NativeActivity {
    type Target = Activity;
    fn deref(&self) -> &Activity {
        &self.0
    }
}

/// `rust.android.app.NativeActivity$Rust`, which the generator writes: a `NativeActivity` whose
/// overridden methods forward to Rust ([`NativeActivityImpl`]). This view of it is the subclass's:
/// it has the protected members and the `super_` calls, which a `&NativeActivity` has not.
#[repr(transparent)]
pub struct NativeActivityRust(NativeActivity);

// SAFETY: generated: `#[repr(transparent)]` over `NativeActivity`, its superclass; its own cell.
unsafe impl Class for NativeActivityRust {
    const NAME: &'static str = "rust/android/app/NativeActivity$Rust";
    type Super = NativeActivity;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(NativeActivityRust::NAME);
        &CELL
    }
}

// SAFETY: from the class it extends: itself, `NativeActivity`, `Activity` and `Context`.
unsafe impl Is<NativeActivityRust> for NativeActivityRust {}
// SAFETY: as above.
unsafe impl Is<NativeActivity> for NativeActivityRust {}
// SAFETY: as above.
unsafe impl Is<Activity> for NativeActivityRust {}
// SAFETY: as above.
unsafe impl Is<Context> for NativeActivityRust {}

impl Deref for NativeActivityRust {
    type Target = NativeActivity;
    fn deref(&self) -> &NativeActivity {
        &self.0
    }
}

impl Forwarder for NativeActivityRust {
    type State = Arc<dyn NativeActivityImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn NativeActivityImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's subclass of `NativeActivity`: one method per method the forwarder overrides (the ones the
/// generator was told to). Each calls the one it replaces unless given.
pub trait NativeActivityImpl: Send + Sync + 'static {
    /// `protected void onNewIntent(android.content.Intent intent)` (of `Activity`), called by
    /// Android on the main thread when an activity that is there already (`launchMode`
    /// `singleTask`) is asked for by another intent; `getIntent` gives the first one still.
    fn on_new_intent<'l>(
        &self,
        env: &mut Env<'l>,
        this: &NativeActivityRust,
        intent: Option<&Intent>,
    ) -> Result<(), Error<'l>> {
        this.super_on_new_intent(env, intent)
    }

    /// `protected void onActivityResult(int requestCode, int resultCode, android.content.Intent
    /// data)` (of `Activity`), called by Android on the main thread with what came of a
    /// `startActivityForResult`, before the activity is in front again.
    fn on_activity_result<'l>(
        &self,
        env: &mut Env<'l>,
        this: &NativeActivityRust,
        request_code: i32,
        result_code: i32,
        data: Option<&Intent>,
    ) -> Result<(), Error<'l>> {
        this.super_on_activity_result(env, request_code, result_code, data)
    }
}

impl NativeActivityRust {
    /// A new `NativeActivity$Rust` whose overridden methods are `state`'s. Android makes the one an
    /// app runs as itself, by name: see [`NativeActivityRust::set_factory`].
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl NativeActivityImpl,
    ) -> Result<Local<'l, NativeActivityRust>, Error<'l>> {
        oxidroid_jni::handle::make::<NativeActivityRust>(env, Arc::new(state))
    }

    /// Sets what makes the state of the `NativeActivity$Rust` that Android makes by name. Set it in
    /// `JNI_OnLoad`, which runs first (the forwarder's static initializer loads the library).
    /// Only the first is kept: whether this was it.
    pub fn set_factory<S: NativeActivityImpl>(
        factory: impl Fn() -> S + Send + Sync + 'static,
    ) -> bool {
        oxidroid_jni::handle::set_factory::<NativeActivityRust>(move || {
            Arc::new(factory()) as Arc<dyn NativeActivityImpl>
        })
    }
    /// Sets what makes the state of `NativeActivity$Rust`'s subclass `name`, which Android makes by
    /// name too: a class of the app's DEX that extends `NativeActivity$Rust` with nothing but a
    /// constructor, so that one forwarder serves two components of a manifest, each with a state of
    /// its own (rule 35). Only the first for a name is kept: whether this was it.
    pub fn set_factory_as<S: NativeActivityImpl>(
        name: &'static str,
        factory: impl Fn() -> S + Send + Sync + 'static,
    ) -> bool {
        oxidroid_jni::handle::set_factory_as::<NativeActivityRust>(name, move || {
            Arc::new(factory()) as Arc<dyn NativeActivityImpl>
        })
    }

    /// `protected void onNewIntent(android.content.Intent intent)` (of `Activity`), called
    /// virtually.
    pub fn on_new_intent<'l>(
        &self,
        env: &mut Env<'l>,
        intent: Option<&Intent>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onNewIntent");
        env.call::<NativeActivity, _, _>(self, &M, (intent,))
    }

    /// `super.onNewIntent(intent)`: `Activity`'s own.
    pub fn super_on_new_intent<'l>(
        &self,
        env: &mut Env<'l>,
        intent: Option<&Intent>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onNewIntent");
        env.call_nonvirtual::<NativeActivity, _, _>(self, &M, (intent,))
    }

    /// `protected void onActivityResult(int requestCode, int resultCode, android.content.Intent
    /// data)` (of `Activity`), called virtually.
    pub fn on_activity_result<'l>(
        &self,
        env: &mut Env<'l>,
        request_code: i32,
        result_code: i32,
        data: Option<&Intent>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onActivityResult");
        env.call::<NativeActivity, _, _>(self, &M, (request_code, result_code, data))
    }

    /// `super.onActivityResult(requestCode, resultCode, data)`: `Activity`'s own.
    pub fn super_on_activity_result<'l>(
        &self,
        env: &mut Env<'l>,
        request_code: i32,
        result_code: i32,
        data: Option<&Intent>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onActivityResult");
        env.call_nonvirtual::<NativeActivity, _, _>(self, &M, (request_code, result_code, data))
    }
}

// The natives of `rust.android.app.NativeActivity$Rust`: each finds the state and calls it; once it
// is closed, every one runs the one it overrides (none is abstract).

/// `private static native long rust$made()`.
///
/// # Safety
/// Called by Java only, as that native method.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_NativeActivity_00024Rust_rust_00024made(
    env: *mut JNIEnv,
    _class: jobject,
) -> jlong {
    // SAFETY: Java calls this with its environment, on this thread.
    unsafe {
        oxidroid_jni::native::call(env, |_| oxidroid_jni::handle::made::<NativeActivityRust>())
    }
}
/// `private static native long rust$madeAs(String name)`: the state of the subclass `name` (rule
/// 35).
///
/// # Safety
/// Called by Java only, as that native method.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_NativeActivity_00024Rust_rust_00024madeAs(
    env: *mut JNIEnv,
    _class: jobject,
    name: jobject,
) -> jlong {
    // SAFETY: Java calls this with its environment, on this thread; `name` is a `String` or null.
    unsafe {
        let name = oxidroid_jni::native::arg::<JString>(&name);
        oxidroid_jni::native::call(env, |env| {
            let name = name
                .ok_or_else(|| Error::Null("rust$madeAs's name".into()))?
                .to_rust(env)?;
            oxidroid_jni::handle::made_as::<NativeActivityRust>(&name)
        })
    }
}

/// `protected native void onNewIntent(Intent)`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.android.app.NativeActivity$Rust`; `intent`
/// is an `Intent` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_NativeActivity_00024Rust_onNewIntent(
    env: *mut JNIEnv,
    this: jobject,
    intent: jobject,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.app.NativeActivity$Rust`; `intent` is an `Intent` or null.
    unsafe {
        let this = oxidroid_jni::native::this::<NativeActivityRust>(&this);
        let intent = oxidroid_jni::native::arg::<Intent>(&intent);
        oxidroid_jni::native::call(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_new_intent(env, this, intent),
            None => this.super_on_new_intent(env, intent),
        })
    }
}

/// `protected native void onActivityResult(int, int, Intent)`.
///
/// # Safety
/// As above; `data` is an `Intent` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_app_NativeActivity_00024Rust_onActivityResult(
    env: *mut JNIEnv,
    this: jobject,
    request_code: jint,
    result_code: jint,
    data: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<NativeActivityRust>(&this);
        let data = oxidroid_jni::native::arg::<Intent>(&data);
        oxidroid_jni::native::call(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_activity_result(env, this, request_code, result_code, data),
            None => this.super_on_activity_result(env, request_code, result_code, data),
        })
    }
}
