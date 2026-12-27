//! `android.view.View.OnApplyWindowInsetsListener`: how a view hands its window insets to Rust:
//! Android calls it on the main thread, before the view lays out, each time the insets change, and
//! `rust.android.view.View$OnApplyWindowInsetsListener$Rust`, through which Rust implements it.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::view::{View, WindowInsets};

/// `public static interface android.view.View.OnApplyWindowInsetsListener`.
#[repr(transparent)]
pub struct ViewOnApplyWindowInsetsListener(Object);

// SAFETY: generated from `android/view/View$OnApplyWindowInsetsListener.class`:
// `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for ViewOnApplyWindowInsetsListener {
    const NAME: &'static str = "android/view/View$OnApplyWindowInsetsListener";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ViewOnApplyWindowInsetsListener::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ViewOnApplyWindowInsetsListener> for ViewOnApplyWindowInsetsListener {}

impl Deref for ViewOnApplyWindowInsetsListener {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ViewOnApplyWindowInsetsListener {
    /// `@NonNull android.view.WindowInsets onApplyWindowInsets(@NonNull android.view.View v,
    /// @NonNull android.view.WindowInsets insets)`.
    pub fn on_apply_window_insets<'l>(
        &self,
        env: &mut Env<'l>,
        v: &View,
        insets: &WindowInsets,
    ) -> Result<Local<'l, WindowInsets>, Error<'l>> {
        static M: Method = Method::new("onApplyWindowInsets");
        env.call::<ViewOnApplyWindowInsetsListener, _, _>(self, &M, (v, insets))
    }
}

/// `rust.android.view.View$OnApplyWindowInsetsListener$Rust`, which the generator writes: a raw
/// `ViewOnApplyWindowInsetsListener` whose methods forward to Rust
/// ([`ViewOnApplyWindowInsetsListenerImpl`]).
#[repr(transparent)]
pub struct ViewOnApplyWindowInsetsListenerRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for ViewOnApplyWindowInsetsListenerRust {
    const NAME: &'static str = "rust/android/view/View$OnApplyWindowInsetsListener$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ViewOnApplyWindowInsetsListenerRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ViewOnApplyWindowInsetsListenerRust> for ViewOnApplyWindowInsetsListenerRust {}
// SAFETY: it implements `View.OnApplyWindowInsetsListener`.
unsafe impl Is<ViewOnApplyWindowInsetsListener> for ViewOnApplyWindowInsetsListenerRust {}

impl Deref for ViewOnApplyWindowInsetsListenerRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Forwarder for ViewOnApplyWindowInsetsListenerRust {
    type State = Arc<dyn ViewOnApplyWindowInsetsListenerImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn ViewOnApplyWindowInsetsListenerImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `View.OnApplyWindowInsetsListener`.
pub trait ViewOnApplyWindowInsetsListenerImpl: Send + Sync + 'static {
    /// `@NonNull android.view.WindowInsets onApplyWindowInsets(@NonNull android.view.View v,
    /// @NonNull android.view.WindowInsets insets)`.
    fn on_apply_window_insets<'l>(
        &self,
        env: &mut Env<'l>,
        this: &ViewOnApplyWindowInsetsListenerRust,
        v: Option<&View>,
        insets: Option<&WindowInsets>,
    ) -> Result<Local<'l, WindowInsets>, Error<'l>>;
}

impl ViewOnApplyWindowInsetsListenerRust {
    /// A new `View$OnApplyWindowInsetsListener$Rust` whose methods are `state`'s, as a
    /// `ViewOnApplyWindowInsetsListener`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl ViewOnApplyWindowInsetsListenerImpl,
    ) -> Result<Local<'l, ViewOnApplyWindowInsetsListener>, Error<'l>> {
        let made = oxidroid_jni::handle::make::<ViewOnApplyWindowInsetsListenerRust>(
            env,
            Arc::new(state),
        )?;
        Ok(Local::up(made))
    }

    /// A new `View$OnApplyWindowInsetsListener$Rust` whose one method, `onApplyWindowInsets`, is
    /// `f`.
    pub fn from_fn<'l, F>(
        env: &mut Env<'l>,
        f: F,
    ) -> Result<Local<'l, ViewOnApplyWindowInsetsListener>, Error<'l>>
    where
        F: for<'i> Fn(
                &mut Env<'i>,
                Option<&View>,
                Option<&WindowInsets>,
            ) -> Result<Local<'i, WindowInsets>, Error<'i>>
            + Send
            + Sync
            + 'static,
    {
        Self::new(env, OnApplyWindowInsets(f))
    }
}

// The natives of `rust.android.view.View$OnApplyWindowInsetsListener$Rust`: each finds the state
// and calls it; once it is closed, each is refused in words.

/// `public native WindowInsets onApplyWindowInsets(View, WindowInsets)`.
///
/// # Safety
/// Called by Java only, as that native method of
/// `rust.android.view.View$OnApplyWindowInsetsListener$Rust`; `v` a `View` or null and `insets` a
/// `WindowInsets` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_view_View_00024OnApplyWindowInsetsListener_00024Rust_onApplyWindowInsets(
    env: *mut JNIEnv,
    this: jobject,
    v: jobject,
    insets: jobject,
) -> jobject {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.view.View$OnApplyWindowInsetsListener$Rust`; `v` a `View` or null and `insets`
    // a `WindowInsets` or null.
    unsafe {
        let this = oxidroid_jni::native::this::<ViewOnApplyWindowInsetsListenerRust>(&this);
        let v = oxidroid_jni::native::arg::<View>(&v);
        let insets = oxidroid_jni::native::arg::<WindowInsets>(&insets);
        oxidroid_jni::native::object(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_apply_window_insets(env, this, v, insets).map(Some),
            None => Err(Error::Closed(
                "rust.android.view.View$OnApplyWindowInsetsListener$Rust.onApplyWindowInsets",
            )),
        })
    }
}

/// A closure as the one method of `View.OnApplyWindowInsetsListener`: what
/// [`ViewOnApplyWindowInsetsListenerRust::from_fn`] makes.
struct OnApplyWindowInsets<F>(F);

impl<F> ViewOnApplyWindowInsetsListenerImpl for OnApplyWindowInsets<F>
where
    F: for<'i> Fn(
            &mut Env<'i>,
            Option<&View>,
            Option<&WindowInsets>,
        ) -> Result<Local<'i, WindowInsets>, Error<'i>>
        + Send
        + Sync
        + 'static,
{
    fn on_apply_window_insets<'l>(
        &self,
        env: &mut Env<'l>,
        _this: &ViewOnApplyWindowInsetsListenerRust,
        v: Option<&View>,
        insets: Option<&WindowInsets>,
    ) -> Result<Local<'l, WindowInsets>, Error<'l>> {
        (self.0)(env, v, insets)
    }
}
