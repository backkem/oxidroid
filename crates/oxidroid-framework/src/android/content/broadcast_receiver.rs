//! `android.content.BroadcastReceiver`, and `rust.android.content.BroadcastReceiver$Rust`, through
//! which Rust extends it: the class Android makes by name, from the manifest's
//! `<receiver android:name>`, for each broadcast it delivers.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jlong, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method, Object};

use crate::android::content::{Context, Intent};

/// `public abstract class android.content.BroadcastReceiver`.
#[repr(transparent)]
pub struct BroadcastReceiver(Object);

// SAFETY: generated from `android/content/BroadcastReceiver.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for BroadcastReceiver {
    const NAME: &'static str = "android/content/BroadcastReceiver";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(BroadcastReceiver::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<BroadcastReceiver> for BroadcastReceiver {}

impl Deref for BroadcastReceiver {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl BroadcastReceiver {
    /// `public @Nullable String getSentFromPackage()`: the sender's package when it shared its
    /// identity (`BroadcastOptions.setShareIdentityEnabled`), else null.
    pub fn get_sent_from_package<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getSentFromPackage");
        env.call::<BroadcastReceiver, _, _>(self, &M, ())
    }
}

/// `rust.android.content.BroadcastReceiver$Rust`, which the generator writes: a `BroadcastReceiver`
/// whose overridden methods forward to Rust ([`BroadcastReceiverImpl`]). This view of it is the
/// subclass's: it has the protected members and the `super_` calls, which a `&BroadcastReceiver`
/// has not.
#[repr(transparent)]
pub struct BroadcastReceiverRust(BroadcastReceiver);

// SAFETY: generated: `#[repr(transparent)]` over `BroadcastReceiver`, its superclass; its own cell.
unsafe impl Class for BroadcastReceiverRust {
    const NAME: &'static str = "rust/android/content/BroadcastReceiver$Rust";
    type Super = BroadcastReceiver;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(BroadcastReceiverRust::NAME);
        &CELL
    }
}

// SAFETY: from the class it extends: itself, `BroadcastReceiver`.
unsafe impl Is<BroadcastReceiverRust> for BroadcastReceiverRust {}
// SAFETY: as above.
unsafe impl Is<BroadcastReceiver> for BroadcastReceiverRust {}

impl Deref for BroadcastReceiverRust {
    type Target = BroadcastReceiver;
    fn deref(&self) -> &BroadcastReceiver {
        &self.0
    }
}

impl Forwarder for BroadcastReceiverRust {
    type State = Arc<dyn BroadcastReceiverImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn BroadcastReceiverImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's subclass of `BroadcastReceiver`: one method per method the forwarder overrides (the ones
/// the generator was told to). Each calls the one it replaces unless given; an abstract one
/// replaces none, so it is always given.
pub trait BroadcastReceiverImpl: Send + Sync + 'static {
    /// `public abstract void onReceive(android.content.Context context, android.content.Intent
    /// intent)`, called by Android on the main thread for each broadcast; abstract, so Rust gives
    /// it. A receiver that runs ten seconds is ended by Android.
    fn on_receive<'l>(
        &self,
        env: &mut Env<'l>,
        this: &BroadcastReceiverRust,
        context: Option<&Context>,
        intent: Option<&Intent>,
    ) -> Result<(), Error<'l>>;
}

impl BroadcastReceiverRust {
    /// A new `BroadcastReceiver$Rust` whose overridden methods are `state`'s. Android makes the one
    /// an app runs as itself, by name: see [`BroadcastReceiverRust::set_factory`].
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl BroadcastReceiverImpl,
    ) -> Result<Local<'l, BroadcastReceiverRust>, Error<'l>> {
        oxidroid_jni::handle::make::<BroadcastReceiverRust>(env, Arc::new(state))
    }

    /// Sets what makes the state of the `BroadcastReceiver$Rust` that Android makes by name. Set it
    /// in `JNI_OnLoad`, which runs first (the forwarder's static initializer loads the library).
    /// Only the first is kept: whether this was it.
    pub fn set_factory<S: BroadcastReceiverImpl>(
        factory: impl Fn() -> S + Send + Sync + 'static,
    ) -> bool {
        oxidroid_jni::handle::set_factory::<BroadcastReceiverRust>(move || {
            Arc::new(factory()) as Arc<dyn BroadcastReceiverImpl>
        })
    }
    /// Sets what makes the state of `BroadcastReceiver$Rust`'s subclass `name`, which Android makes
    /// by name too: a class of the app's DEX that extends `BroadcastReceiver$Rust` with nothing but
    /// a constructor, so that one forwarder serves two components of a manifest, each with a state
    /// of its own (rule 35). Only the first for a name is kept: whether this was it.
    pub fn set_factory_as<S: BroadcastReceiverImpl>(
        name: &'static str,
        factory: impl Fn() -> S + Send + Sync + 'static,
    ) -> bool {
        oxidroid_jni::handle::set_factory_as::<BroadcastReceiverRust>(name, move || {
            Arc::new(factory()) as Arc<dyn BroadcastReceiverImpl>
        })
    }
}

// The natives of `rust.android.content.BroadcastReceiver$Rust`: each finds the state and calls it;
// once it is closed, an abstract one is refused in words and every other runs the one it overrides.

/// `private static native long rust$made()`.
///
/// # Safety
/// Called by Java only, as that native method.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_content_BroadcastReceiver_00024Rust_rust_00024made(
    env: *mut JNIEnv,
    _class: jobject,
) -> jlong {
    // SAFETY: Java calls this with its environment, on this thread.
    unsafe {
        oxidroid_jni::native::call(env, |_| {
            oxidroid_jni::handle::made::<BroadcastReceiverRust>()
        })
    }
}
/// `private static native long rust$madeAs(String name)`: the state of the subclass `name` (rule
/// 35).
///
/// # Safety
/// Called by Java only, as that native method.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_content_BroadcastReceiver_00024Rust_rust_00024madeAs(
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
            oxidroid_jni::handle::made_as::<BroadcastReceiverRust>(&name)
        })
    }
}

/// `public native void onReceive(Context, Intent)`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.android.content.BroadcastReceiver$Rust`;
/// `context` is a `Context` or null; `intent` is an `Intent` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_content_BroadcastReceiver_00024Rust_onReceive(
    env: *mut JNIEnv,
    this: jobject,
    context: jobject,
    intent: jobject,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.content.BroadcastReceiver$Rust`; `context` is a `Context` or null; `intent` is
    // an `Intent` or null.
    unsafe {
        let this = oxidroid_jni::native::this::<BroadcastReceiverRust>(&this);
        let context = oxidroid_jni::native::arg::<Context>(&context);
        let intent = oxidroid_jni::native::arg::<Intent>(&intent);
        oxidroid_jni::native::call(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_receive(env, this, context, intent),
            None => Err(Error::Closed(
                "rust.android.content.BroadcastReceiver$Rust.onReceive",
            )),
        })
    }
}
