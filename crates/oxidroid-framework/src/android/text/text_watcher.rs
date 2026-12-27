//! `android.text.TextWatcher`: how a field says that its text is another, on the main thread, and
//! `rust.android.text.TextWatcher$Rust`, through which Rust implements it.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::text::Editable;
use crate::java::lang::CharSequence;

/// `public interface android.text.TextWatcher`.
#[repr(transparent)]
pub struct TextWatcher(Object);

// SAFETY: generated from `android/text/TextWatcher.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for TextWatcher {
    const NAME: &'static str = "android/text/TextWatcher";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(TextWatcher::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<TextWatcher> for TextWatcher {}

impl Deref for TextWatcher {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl TextWatcher {
    /// `void beforeTextChanged(CharSequence s, int start, int count, int after)`.
    pub fn before_text_changed<'l>(
        &self,
        env: &mut Env<'l>,
        s: Option<&CharSequence>,
        start: i32,
        count: i32,
        after: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("beforeTextChanged");
        env.call::<TextWatcher, _, _>(self, &M, (s, start, count, after))
    }

    /// `void onTextChanged(CharSequence s, int start, int before, int count)`.
    pub fn on_text_changed<'l>(
        &self,
        env: &mut Env<'l>,
        s: Option<&CharSequence>,
        start: i32,
        before: i32,
        count: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onTextChanged");
        env.call::<TextWatcher, _, _>(self, &M, (s, start, before, count))
    }

    /// `void afterTextChanged(android.text.Editable s)`.
    pub fn after_text_changed<'l>(
        &self,
        env: &mut Env<'l>,
        s: Option<&Editable>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("afterTextChanged");
        env.call::<TextWatcher, _, _>(self, &M, (s,))
    }
}

/// `rust.android.text.TextWatcher$Rust`, which the generator writes: a raw `TextWatcher` whose
/// methods forward to Rust ([`TextWatcherImpl`]).
#[repr(transparent)]
pub struct TextWatcherRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for TextWatcherRust {
    const NAME: &'static str = "rust/android/text/TextWatcher$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(TextWatcherRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<TextWatcherRust> for TextWatcherRust {}
// SAFETY: it implements `TextWatcher`.
unsafe impl Is<TextWatcher> for TextWatcherRust {}

impl Deref for TextWatcherRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Forwarder for TextWatcherRust {
    type State = Arc<dyn TextWatcherImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn TextWatcherImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `TextWatcher`.
pub trait TextWatcherImpl: Send + Sync + 'static {
    /// `void beforeTextChanged(CharSequence s, int start, int count, int after)`.
    fn before_text_changed<'l>(
        &self,
        env: &mut Env<'l>,
        this: &TextWatcherRust,
        s: Option<&CharSequence>,
        start: i32,
        count: i32,
        after: i32,
    ) -> Result<(), Error<'l>>;

    /// `void onTextChanged(CharSequence s, int start, int before, int count)`.
    fn on_text_changed<'l>(
        &self,
        env: &mut Env<'l>,
        this: &TextWatcherRust,
        s: Option<&CharSequence>,
        start: i32,
        before: i32,
        count: i32,
    ) -> Result<(), Error<'l>>;

    /// `void afterTextChanged(android.text.Editable s)`.
    fn after_text_changed<'l>(
        &self,
        env: &mut Env<'l>,
        this: &TextWatcherRust,
        s: Option<&Editable>,
    ) -> Result<(), Error<'l>>;
}

impl TextWatcherRust {
    /// A new `TextWatcher$Rust` whose methods are `state`'s, as a `TextWatcher`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl TextWatcherImpl,
    ) -> Result<Local<'l, TextWatcher>, Error<'l>> {
        let made = oxidroid_jni::handle::make::<TextWatcherRust>(env, Arc::new(state))?;
        Ok(Local::up(made))
    }
}

// The natives of `rust.android.text.TextWatcher$Rust`: each finds the state and calls it; once it
// is closed, each is refused in words.

/// `public native void beforeTextChanged(CharSequence, int, int, int)`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.android.text.TextWatcher$Rust`; `s` a
/// `CharSequence` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_text_TextWatcher_00024Rust_beforeTextChanged(
    env: *mut JNIEnv,
    this: jobject,
    s: jobject,
    start: i32,
    count: i32,
    after: i32,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.text.TextWatcher$Rust`; `s` a `CharSequence` or null.
    unsafe {
        let this = oxidroid_jni::native::this::<TextWatcherRust>(&this);
        let s = oxidroid_jni::native::arg::<CharSequence>(&s);
        oxidroid_jni::native::callback(env, "android.text.TextWatcher.beforeTextChanged", |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.before_text_changed(env, this, s, start, count, after),
                None => Err(Error::Closed(
                    "rust.android.text.TextWatcher$Rust.beforeTextChanged",
                )),
            }
        })
    }
}

/// `public native void onTextChanged(CharSequence, int, int, int)`.
///
/// # Safety
/// As above; `s` a `CharSequence` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_text_TextWatcher_00024Rust_onTextChanged(
    env: *mut JNIEnv,
    this: jobject,
    s: jobject,
    start: i32,
    before: i32,
    count: i32,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<TextWatcherRust>(&this);
        let s = oxidroid_jni::native::arg::<CharSequence>(&s);
        oxidroid_jni::native::callback(env, "android.text.TextWatcher.onTextChanged", |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_text_changed(env, this, s, start, before, count),
                None => Err(Error::Closed(
                    "rust.android.text.TextWatcher$Rust.onTextChanged",
                )),
            }
        })
    }
}

/// `public native void afterTextChanged(Editable)`.
///
/// # Safety
/// As above; `s` an `Editable` or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_text_TextWatcher_00024Rust_afterTextChanged(
    env: *mut JNIEnv,
    this: jobject,
    s: jobject,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<TextWatcherRust>(&this);
        let s = oxidroid_jni::native::arg::<Editable>(&s);
        oxidroid_jni::native::callback(env, "android.text.TextWatcher.afterTextChanged", |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.after_text_changed(env, this, s),
                None => Err(Error::Closed(
                    "rust.android.text.TextWatcher$Rust.afterTextChanged",
                )),
            }
        })
    }
}
