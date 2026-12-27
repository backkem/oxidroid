//! `android.text.SpanWatcher`: how a text says that a mark on it is another, on the main thread, to
//! one that is such a mark itself, and `rust.android.text.SpanWatcher$Rust`, through which Rust
//! implements it.

use core::ops::Deref;
use std::sync::Arc;

use oxidroid_jni::handle::{Forwarder, Forwarding};
use oxidroid_jni::raw::{JNIEnv, jobject};
use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::text::Spannable;

/// `public interface android.text.SpanWatcher`.
#[repr(transparent)]
pub struct SpanWatcher(Object);

// SAFETY: generated from `android/text/SpanWatcher.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for SpanWatcher {
    const NAME: &'static str = "android/text/SpanWatcher";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(SpanWatcher::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<SpanWatcher> for SpanWatcher {}

impl Deref for SpanWatcher {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl SpanWatcher {
    /// `void onSpanAdded(android.text.Spannable text, Object what, int start, int end)`.
    pub fn on_span_added<'l>(
        &self,
        env: &mut Env<'l>,
        text: Option<&Spannable>,
        what: Option<&Object>,
        start: i32,
        end: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onSpanAdded");
        env.call::<SpanWatcher, _, _>(self, &M, (text, what, start, end))
    }

    /// `void onSpanRemoved(android.text.Spannable text, Object what, int start, int end)`.
    pub fn on_span_removed<'l>(
        &self,
        env: &mut Env<'l>,
        text: Option<&Spannable>,
        what: Option<&Object>,
        start: i32,
        end: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onSpanRemoved");
        env.call::<SpanWatcher, _, _>(self, &M, (text, what, start, end))
    }

    /// `void onSpanChanged(android.text.Spannable text, Object what, int ostart, int oend, int
    /// nstart, int nend)`.
    pub fn on_span_changed<'l>(
        &self,
        env: &mut Env<'l>,
        text: Option<&Spannable>,
        what: Option<&Object>,
        ostart: i32,
        oend: i32,
        nstart: i32,
        nend: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onSpanChanged");
        env.call::<SpanWatcher, _, _>(self, &M, (text, what, ostart, oend, nstart, nend))
    }
}

/// `rust.android.text.SpanWatcher$Rust`, which the generator writes: a raw `SpanWatcher` whose
/// methods forward to Rust ([`SpanWatcherImpl`]).
#[repr(transparent)]
pub struct SpanWatcherRust(Object);

// SAFETY: generated: `#[repr(transparent)]` over `Object`, its superclass; its own cell.
unsafe impl Class for SpanWatcherRust {
    const NAME: &'static str = "rust/android/text/SpanWatcher$Rust";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(SpanWatcherRust::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<SpanWatcherRust> for SpanWatcherRust {}
// SAFETY: it implements `SpanWatcher`.
unsafe impl Is<SpanWatcher> for SpanWatcherRust {}

impl Deref for SpanWatcherRust {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Forwarder for SpanWatcherRust {
    type State = Arc<dyn SpanWatcherImpl>;
    fn forwarding() -> &'static Forwarding<Self::State> {
        static F: Forwarding<Arc<dyn SpanWatcherImpl>> = Forwarding::new();
        &F
    }
}

/// Rust's implementation of `SpanWatcher`.
pub trait SpanWatcherImpl: Send + Sync + 'static {
    /// `void onSpanAdded(android.text.Spannable text, Object what, int start, int end)`.
    fn on_span_added<'l>(
        &self,
        env: &mut Env<'l>,
        this: &SpanWatcherRust,
        text: Option<&Spannable>,
        what: Option<&Object>,
        start: i32,
        end: i32,
    ) -> Result<(), Error<'l>>;

    /// `void onSpanRemoved(android.text.Spannable text, Object what, int start, int end)`.
    fn on_span_removed<'l>(
        &self,
        env: &mut Env<'l>,
        this: &SpanWatcherRust,
        text: Option<&Spannable>,
        what: Option<&Object>,
        start: i32,
        end: i32,
    ) -> Result<(), Error<'l>>;

    /// `void onSpanChanged(android.text.Spannable text, Object what, int ostart, int oend, int
    /// nstart, int nend)`.
    fn on_span_changed<'l>(
        &self,
        env: &mut Env<'l>,
        this: &SpanWatcherRust,
        text: Option<&Spannable>,
        what: Option<&Object>,
        ostart: i32,
        oend: i32,
        nstart: i32,
        nend: i32,
    ) -> Result<(), Error<'l>>;
}

impl SpanWatcherRust {
    /// A new `SpanWatcher$Rust` whose methods are `state`'s, as a `SpanWatcher`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'l>(
        env: &mut Env<'l>,
        state: impl SpanWatcherImpl,
    ) -> Result<Local<'l, SpanWatcher>, Error<'l>> {
        let made = oxidroid_jni::handle::make::<SpanWatcherRust>(env, Arc::new(state))?;
        Ok(Local::up(made))
    }
}

// The natives of `rust.android.text.SpanWatcher$Rust`: each finds the state and calls it; once it
// is closed, each is refused in words.

/// `public native void onSpanAdded(Spannable, Object, int, int)`.
///
/// # Safety
/// Called by Java only, as that native method of `rust.android.text.SpanWatcher$Rust`; `text` a
/// `Spannable` or null and `what` an object or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_text_SpanWatcher_00024Rust_onSpanAdded(
    env: *mut JNIEnv,
    this: jobject,
    text: jobject,
    what: jobject,
    start: i32,
    end: i32,
) {
    // SAFETY: Java calls this with its environment, on an instance of
    // `rust.android.text.SpanWatcher$Rust`; `text` a `Spannable` or null and `what` an object or
    // null.
    unsafe {
        let this = oxidroid_jni::native::this::<SpanWatcherRust>(&this);
        let text = oxidroid_jni::native::arg::<Spannable>(&text);
        let what = oxidroid_jni::native::arg::<Object>(&what);
        oxidroid_jni::native::callback(env, "android.text.SpanWatcher.onSpanAdded", |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_span_added(env, this, text, what, start, end),
                None => Err(Error::Closed(
                    "rust.android.text.SpanWatcher$Rust.onSpanAdded",
                )),
            }
        })
    }
}

/// `public native void onSpanRemoved(Spannable, Object, int, int)`.
///
/// # Safety
/// As above; `text` a `Spannable` or null and `what` an object or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_text_SpanWatcher_00024Rust_onSpanRemoved(
    env: *mut JNIEnv,
    this: jobject,
    text: jobject,
    what: jobject,
    start: i32,
    end: i32,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<SpanWatcherRust>(&this);
        let text = oxidroid_jni::native::arg::<Spannable>(&text);
        let what = oxidroid_jni::native::arg::<Object>(&what);
        oxidroid_jni::native::callback(env, "android.text.SpanWatcher.onSpanRemoved", |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_span_removed(env, this, text, what, start, end),
                None => Err(Error::Closed(
                    "rust.android.text.SpanWatcher$Rust.onSpanRemoved",
                )),
            }
        })
    }
}

/// `public native void onSpanChanged(Spannable, Object, int, int, int, int)`.
///
/// # Safety
/// As above; `text` a `Spannable` or null and `what` an object or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_rust_android_text_SpanWatcher_00024Rust_onSpanChanged(
    env: *mut JNIEnv,
    this: jobject,
    text: jobject,
    what: jobject,
    ostart: i32,
    oend: i32,
    nstart: i32,
    nend: i32,
) {
    // SAFETY: as above.
    unsafe {
        let this = oxidroid_jni::native::this::<SpanWatcherRust>(&this);
        let text = oxidroid_jni::native::arg::<Spannable>(&text);
        let what = oxidroid_jni::native::arg::<Object>(&what);
        oxidroid_jni::native::callback(env, "android.text.SpanWatcher.onSpanChanged", |env| {
            match oxidroid_jni::handle::state(env, this)? {
                Some(its) => its.on_span_changed(env, this, text, what, ostart, oend, nstart, nend),
                None => Err(Error::Closed(
                    "rust.android.text.SpanWatcher$Rust.onSpanChanged",
                )),
            }
        })
    }
}
