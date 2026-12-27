//! `android.view.ActionMode.Callback`: what a bubble offers and what comes of it, on the main
//! thread, and `rust.android.view.ActionMode$Callback$Rust`, through which Rust implements it.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jboolean, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::view::{ActionMode, Menu, MenuItem};

/// `public static interface android.view.ActionMode.Callback`.
#[repr(transparent)]
pub struct ActionModeCallback(Object);

// SAFETY: generated from `android/view/ActionMode$Callback.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for ActionModeCallback {
    const NAME: &'static str = "android/view/ActionMode$Callback";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ActionModeCallback::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ActionModeCallback> for ActionModeCallback {}

impl Deref for ActionModeCallback {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ActionModeCallback {
    /// `boolean onCreateActionMode(android.view.ActionMode mode, android.view.Menu menu)`.
    pub fn on_create_action_mode<'l>(
        &self,
        env: &mut Env<'l>,
        mode: Option<&ActionMode>,
        menu: Option<&Menu>,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("onCreateActionMode");
        env.call::<ActionModeCallback, _, _>(self, &M, (mode, menu))
    }

    /// `boolean onPrepareActionMode(android.view.ActionMode mode, android.view.Menu menu)`.
    pub fn on_prepare_action_mode<'l>(
        &self,
        env: &mut Env<'l>,
        mode: Option<&ActionMode>,
        menu: Option<&Menu>,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("onPrepareActionMode");
        env.call::<ActionModeCallback, _, _>(self, &M, (mode, menu))
    }

    /// `boolean onActionItemClicked(android.view.ActionMode mode, android.view.MenuItem item)`.
    pub fn on_action_item_clicked<'l>(
        &self,
        env: &mut Env<'l>,
        mode: Option<&ActionMode>,
        item: Option<&MenuItem>,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("onActionItemClicked");
        env.call::<ActionModeCallback, _, _>(self, &M, (mode, item))
    }

    /// `void onDestroyActionMode(android.view.ActionMode mode)`.
    pub fn on_destroy_action_mode<'l>(
        &self,
        env: &mut Env<'l>,
        mode: Option<&ActionMode>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onDestroyActionMode");
        env.call::<ActionModeCallback, _, _>(self, &M, (mode,))
    }
}

/// `rust.android.view.ActionMode$Callback$Rust`, which the generator writes: a raw
/// `ActionModeCallback` whose methods forward to Rust ([`ActionModeCallbackImpl`]).
#[repr(transparent)]
pub struct ActionModeCallbackRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for ActionModeCallbackRust {
    const NAME: &'static str = "rust/android/view/ActionMode$Callback$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ActionModeCallbackRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ActionModeCallbackRust> for ActionModeCallbackRust {}
// SAFETY: it implements `ActionMode.Callback`.
unsafe impl Is<ActionModeCallback> for ActionModeCallbackRust {}

impl Deref for ActionModeCallbackRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Forwarder for ActionModeCallbackRust {
    type State = Arc<dyn ActionModeCallbackImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn ActionModeCallbackImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `ActionMode.Callback`.
pub trait ActionModeCallbackImpl: Send + Sync + 'static {
    /// `boolean onCreateActionMode(android.view.ActionMode mode, android.view.Menu menu)`.
    fn on_create_action_mode<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ActionModeCallbackRust,
        mode: Option<&ActionMode>,
        menu: Option<&Menu>,
    ) -> Result<bool, Error<'l>>;

    /// `boolean onPrepareActionMode(android.view.ActionMode mode, android.view.Menu menu)`.
    fn on_prepare_action_mode<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ActionModeCallbackRust,
        mode: Option<&ActionMode>,
        menu: Option<&Menu>,
    ) -> Result<bool, Error<'l>>;

    /// `boolean onActionItemClicked(android.view.ActionMode mode, android.view.MenuItem item)`.
    fn on_action_item_clicked<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ActionModeCallbackRust,
        mode: Option<&ActionMode>,
        item: Option<&MenuItem>,
    ) -> Result<bool, Error<'l>>;

    /// `void onDestroyActionMode(android.view.ActionMode mode)`.
    fn on_destroy_action_mode<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ActionModeCallbackRust,
        mode: Option<&ActionMode>,
    ) -> Result<(), Error<'l>>;
}

impl ActionModeCallbackRust {
    /// A new `ActionMode$Callback$Rust` whose methods are `state`'s, as a `ActionModeCallback`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl ActionModeCallbackImpl,
    ) -> Result<Local<'l, ActionModeCallback>, Error<'l>> {
        let made = oxidroid_jni::handle::make::<ActionModeCallbackRust>(env, Arc::new(state))?;
        Ok(Local::up(made))
    }
}

// The natives of `rust.android.view.ActionMode$Callback$Rust`: each finds the state and calls it;
// once it is closed, each is refused in words.

/// `public native boolean onCreateActionMode(ActionMode, Menu)`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.android.view.ActionMode$Callback$Rust`;
/// `mode` an `ActionMode` or null and `menu` a `Menu` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_view_ActionMode_00024Callback_00024Rust_onCreateActionMode(
    env: *mut JNIEnv,
    this: jobject,
    mode: jobject,
    menu: jobject,
) -> jboolean {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.view.ActionMode$Callback$Rust`; `mode` an `ActionMode` or null and `menu` a
    // `Menu` or null.
    unsafe {
        let this = oxidroid_jni::native::this::<ActionModeCallbackRust>(&this);
        let mode = oxidroid_jni::native::arg::<ActionMode>(&mode);
        let menu = oxidroid_jni::native::arg::<Menu>(&menu);
        oxidroid_jni::native::call(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_create_action_mode(env, this, mode, menu),
            None => Err(Error::Closed(
                "rust.android.view.ActionMode$Callback$Rust.onCreateActionMode",
            )),
        })
    }
}

/// `public native boolean onPrepareActionMode(ActionMode, Menu)`.
///
/// # Safety
/// As above; `mode` an `ActionMode` or null and `menu` a `Menu` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_view_ActionMode_00024Callback_00024Rust_onPrepareActionMode(
    env: *mut JNIEnv,
    this: jobject,
    mode: jobject,
    menu: jobject,
) -> jboolean {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<ActionModeCallbackRust>(&this);
        let mode = oxidroid_jni::native::arg::<ActionMode>(&mode);
        let menu = oxidroid_jni::native::arg::<Menu>(&menu);
        oxidroid_jni::native::call(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_prepare_action_mode(env, this, mode, menu),
            None => Err(Error::Closed(
                "rust.android.view.ActionMode$Callback$Rust.onPrepareActionMode",
            )),
        })
    }
}

/// `public native boolean onActionItemClicked(ActionMode, MenuItem)`.
///
/// # Safety
/// As above; `mode` an `ActionMode` or null and `item` a `MenuItem` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_view_ActionMode_00024Callback_00024Rust_onActionItemClicked(
    env: *mut JNIEnv,
    this: jobject,
    mode: jobject,
    item: jobject,
) -> jboolean {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<ActionModeCallbackRust>(&this);
        let mode = oxidroid_jni::native::arg::<ActionMode>(&mode);
        let item = oxidroid_jni::native::arg::<MenuItem>(&item);
        oxidroid_jni::native::call(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_action_item_clicked(env, this, mode, item),
            None => Err(Error::Closed(
                "rust.android.view.ActionMode$Callback$Rust.onActionItemClicked",
            )),
        })
    }
}

/// `public native void onDestroyActionMode(ActionMode)`.
///
/// # Safety
/// As above; `mode` an `ActionMode` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_view_ActionMode_00024Callback_00024Rust_onDestroyActionMode(
    env: *mut JNIEnv,
    this: jobject,
    mode: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<ActionModeCallbackRust>(&this);
        let mode = oxidroid_jni::native::arg::<ActionMode>(&mode);
        oxidroid_jni::native::callback(
            env,
            "android.view.ActionMode.Callback.onDestroyActionMode",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_destroy_action_mode(env, this, mode),
                None => Err(Error::Closed(
                    "rust.android.view.ActionMode$Callback$Rust.onDestroyActionMode",
                )),
            },
        )
    }
}
