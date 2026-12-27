//! `android.widget.TextView.OnEditorActionListener`: how a field of one line says that Enter was
//! pressed, on the main thread, and `rust.android.widget.TextView$OnEditorActionListener$Rust`,
//! through which Rust implements it.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jboolean, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::view::KeyEvent;
use crate::android::widget::TextView;

/// `public static interface android.widget.TextView.OnEditorActionListener`.
#[repr(transparent)]
pub struct TextViewOnEditorActionListener(Object);

// SAFETY: generated from `android/widget/TextView$OnEditorActionListener.class`:
// `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for TextViewOnEditorActionListener {
    const NAME: &'static str = "android/widget/TextView$OnEditorActionListener";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(TextViewOnEditorActionListener::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<TextViewOnEditorActionListener> for TextViewOnEditorActionListener {}

impl Deref for TextViewOnEditorActionListener {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl TextViewOnEditorActionListener {
    /// `boolean onEditorAction(android.widget.TextView v, int actionId, android.view.KeyEvent
    /// event)`.
    pub fn on_editor_action<'l>(
        &self,
        env: &mut Env<'l>,
        v: Option<&TextView>,
        action_id: i32,
        event: Option<&KeyEvent>,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("onEditorAction");
        env.call::<TextViewOnEditorActionListener, _, _>(self, &M, (v, action_id, event))
    }
}

/// `rust.android.widget.TextView$OnEditorActionListener$Rust`, which the generator writes: a raw
/// `TextViewOnEditorActionListener` whose methods forward to Rust
/// ([`TextViewOnEditorActionListenerImpl`]).
#[repr(transparent)]
pub struct TextViewOnEditorActionListenerRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for TextViewOnEditorActionListenerRust {
    const NAME: &'static str = "rust/android/widget/TextView$OnEditorActionListener$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(TextViewOnEditorActionListenerRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<TextViewOnEditorActionListenerRust> for TextViewOnEditorActionListenerRust {}
// SAFETY: it implements `TextView.OnEditorActionListener`.
unsafe impl Is<TextViewOnEditorActionListener> for TextViewOnEditorActionListenerRust {}

impl Deref for TextViewOnEditorActionListenerRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Forwarder for TextViewOnEditorActionListenerRust {
    type State = Arc<dyn TextViewOnEditorActionListenerImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn TextViewOnEditorActionListenerImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `TextView.OnEditorActionListener`.
pub trait TextViewOnEditorActionListenerImpl: Send + Sync + 'static {
    /// `boolean onEditorAction(android.widget.TextView v, int actionId, android.view.KeyEvent
    /// event)`.
    fn on_editor_action<'l>(
        &self,
        env: &mut Env<'l>,
        this: &TextViewOnEditorActionListenerRust,
        v: Option<&TextView>,
        action_id: i32,
        event: Option<&KeyEvent>,
    ) -> Result<bool, Error<'l>>;
}

impl TextViewOnEditorActionListenerRust {
    /// A new `TextView$OnEditorActionListener$Rust` whose methods are `state`'s, as a
    /// `TextViewOnEditorActionListener`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl TextViewOnEditorActionListenerImpl,
    ) -> Result<Local<'l, TextViewOnEditorActionListener>, Error<'l>> {
        let made =
            oxidroid_jni::handle::make::<TextViewOnEditorActionListenerRust>(env, Arc::new(state))?;
        Ok(Local::up(made))
    }

    /// A new `TextView$OnEditorActionListener$Rust` whose one method, `onEditorAction`, is `f`.
    pub fn from_fn<'l, F>(
        env: &mut Env<'l>,
        f: F,
    ) -> Result<Local<'l, TextViewOnEditorActionListener>, Error<'l>>
    where
        F: for<'i> Fn(
                &mut Env<'i>,
                Option<&TextView>,
                i32,
                Option<&KeyEvent>,
            ) -> Result<bool, Error<'i>>
            + Send
            + Sync
            + 'static,
    {
        Self::new(env, OnEditorAction(f))
    }
}

// The natives of `rust.android.widget.TextView$OnEditorActionListener$Rust`: each finds the state
// and calls it; once it is closed, each is refused in words.

/// `public native boolean onEditorAction(TextView, int, KeyEvent)`.
///
/// # Safety
/// Called by Java only, as that native method of
/// `rust.android.widget.TextView$OnEditorActionListener$Rust`; `v` a `TextView` or null and `event`
/// a `KeyEvent` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_widget_TextView_00024OnEditorActionListener_00024Rust_onEditorAction(
    env: *mut JNIEnv,
    this: jobject,
    v: jobject,
    action_id: i32,
    event: jobject,
) -> jboolean {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.widget.TextView$OnEditorActionListener$Rust`; `v` a `TextView` or null and
    // `event` a `KeyEvent` or null.
    unsafe {
        let this = oxidroid_jni::native::this::<TextViewOnEditorActionListenerRust>(&this);
        let v = oxidroid_jni::native::arg::<TextView>(&v);
        let event = oxidroid_jni::native::arg::<KeyEvent>(&event);
        oxidroid_jni::native::call(env, |env| match oxidroid_jni::handle::state(env, this)? {
            Some(its) => its.on_editor_action(env, this, v, action_id, event),
            None => Err(Error::Closed(
                "rust.android.widget.TextView$OnEditorActionListener$Rust.onEditorAction",
            )),
        })
    }
}

/// A closure as the one method of `TextView.OnEditorActionListener`: what
/// [`TextViewOnEditorActionListenerRust::from_fn`] makes.
struct OnEditorAction<F>(F);

impl<F> TextViewOnEditorActionListenerImpl for OnEditorAction<F>
where
    F: for<'i> Fn(
            &mut Env<'i>,
            Option<&TextView>,
            i32,
            Option<&KeyEvent>,
        ) -> Result<bool, Error<'i>>
        + Send
        + Sync
        + 'static,
{
    fn on_editor_action<'l>(
        &self,
        env: &mut Env<'l>,
        _this: &TextViewOnEditorActionListenerRust,
        v: Option<&TextView>,
        action_id: i32,
        event: Option<&KeyEvent>,
    ) -> Result<bool, Error<'l>> {
        (self.0)(env, v, action_id, event)
    }
}
