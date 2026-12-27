//! `android.content.DialogInterface.OnClickListener`: how a dialog says which of its buttons was
//! pressed, on the main thread; it closes by itself, and
//! `rust.android.content.DialogInterface$OnClickListener$Rust`, through which Rust implements it.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::app::DialogInterface;

/// `public static interface android.content.DialogInterface.OnClickListener`.
#[repr(transparent)]
pub struct DialogInterfaceOnClickListener(Object);

// SAFETY: generated from `android/content/DialogInterface$OnClickListener.class`:
// `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for DialogInterfaceOnClickListener {
    const NAME: &'static str = "android/content/DialogInterface$OnClickListener";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(DialogInterfaceOnClickListener::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<DialogInterfaceOnClickListener> for DialogInterfaceOnClickListener {}

impl Deref for DialogInterfaceOnClickListener {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl DialogInterfaceOnClickListener {
    /// `void onClick(android.content.DialogInterface dialog, int which)`.
    pub fn on_click<'l>(
        &self,
        env: &mut Env<'l>,
        dialog: Option<&DialogInterface>,
        which: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onClick");
        env.call::<DialogInterfaceOnClickListener, _, _>(self, &M, (dialog, which))
    }
}

/// `rust.android.content.DialogInterface$OnClickListener$Rust`, which the generator writes: a raw
/// `DialogInterfaceOnClickListener` whose methods forward to Rust
/// ([`DialogInterfaceOnClickListenerImpl`]).
#[repr(transparent)]
pub struct DialogInterfaceOnClickListenerRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for DialogInterfaceOnClickListenerRust {
    const NAME: &'static str = "rust/android/content/DialogInterface$OnClickListener$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(DialogInterfaceOnClickListenerRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<DialogInterfaceOnClickListenerRust> for DialogInterfaceOnClickListenerRust {}
// SAFETY: it implements `DialogInterface.OnClickListener`.
unsafe impl Is<DialogInterfaceOnClickListener> for DialogInterfaceOnClickListenerRust {}

impl Deref for DialogInterfaceOnClickListenerRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Forwarder for DialogInterfaceOnClickListenerRust {
    type State = Arc<dyn DialogInterfaceOnClickListenerImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn DialogInterfaceOnClickListenerImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `DialogInterface.OnClickListener`.
pub trait DialogInterfaceOnClickListenerImpl: Send + Sync + 'static {
    /// `void onClick(android.content.DialogInterface dialog, int which)`.
    fn on_click<'l>(
        &self,
        env: &mut Env<'l>,
        this: &DialogInterfaceOnClickListenerRust,
        dialog: Option<&DialogInterface>,
        which: i32,
    ) -> Result<(), Error<'l>>;
}

impl DialogInterfaceOnClickListenerRust {
    /// A new `DialogInterface$OnClickListener$Rust` whose methods are `state`'s, as a
    /// `DialogInterfaceOnClickListener`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl DialogInterfaceOnClickListenerImpl,
    ) -> Result<Local<'l, DialogInterfaceOnClickListener>, Error<'l>> {
        let made =
            oxidroid_jni::handle::make::<DialogInterfaceOnClickListenerRust>(env, Arc::new(state))?;
        Ok(Local::up(made))
    }

    /// A new `DialogInterface$OnClickListener$Rust` whose one method, `onClick`, is `f`.
    pub fn from_fn<'l, F>(
        env: &mut Env<'l>,
        f: F,
    ) -> Result<Local<'l, DialogInterfaceOnClickListener>, Error<'l>>
    where
        F: for<'i> Fn(&mut Env<'i>, Option<&DialogInterface>, i32) -> Result<(), Error<'i>>
            + Send
            + Sync
            + 'static,
    {
        Self::new(env, OnClick(f))
    }
}

// The natives of `rust.android.content.DialogInterface$OnClickListener$Rust`: each finds the state
// and calls it; once it is closed, each is refused in words.

/// `public native void onClick(DialogInterface, int)`.
///
/// # Safety
/// Called by Java only, as that native method of
/// `rust.android.content.DialogInterface$OnClickListener$Rust`; `dialog` a `DialogInterface` or
/// null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_content_DialogInterface_00024OnClickListener_00024Rust_onClick(
    env: *mut JNIEnv,
    this: jobject,
    dialog: jobject,
    which: i32,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.content.DialogInterface$OnClickListener$Rust`; `dialog` a `DialogInterface` or
    // null.
    unsafe {
        let this = oxidroid_jni::native::this::<DialogInterfaceOnClickListenerRust>(&this);
        let dialog = oxidroid_jni::native::arg::<DialogInterface>(&dialog);
        oxidroid_jni::native::callback(
            env,
            "android.content.DialogInterface.OnClickListener.onClick",
            |env| match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_click(env, this, dialog, which),
                None => Err(Error::Closed(
                    "rust.android.content.DialogInterface$OnClickListener$Rust.onClick",
                )),
            },
        )
    }
}

/// A closure as the one method of `DialogInterface.OnClickListener`: what
/// [`DialogInterfaceOnClickListenerRust::from_fn`] makes.
struct OnClick<F>(F);

impl<F> DialogInterfaceOnClickListenerImpl for OnClick<F>
where
    F: for<'i> Fn(&mut Env<'i>, Option<&DialogInterface>, i32) -> Result<(), Error<'i>>
        + Send
        + Sync
        + 'static,
{
    fn on_click<'l>(
        &self,
        env: &mut Env<'l>,
        _this: &DialogInterfaceOnClickListenerRust,
        dialog: Option<&DialogInterface>,
        which: i32,
    ) -> Result<(), Error<'l>> {
        (self.0)(env, dialog, which)
    }
}
