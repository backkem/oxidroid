//! `android.window.OnBackInvokedDispatcher`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

use crate::android::window::OnBackInvokedCallback;

/// `public interface android.window.OnBackInvokedDispatcher`: who hears the system's way back in a
/// window: the one registered last. With none of the app's, Android itself takes the app away, and
/// shows that under the finger.
#[repr(transparent)]
pub struct OnBackInvokedDispatcher(Object);

// SAFETY: generated from `android/window/OnBackInvokedDispatcher.class`: `#[repr(transparent)]`
// over `Object`, its superclass; its own cell.
unsafe impl Class for OnBackInvokedDispatcher {
    const NAME: &'static str = "android/window/OnBackInvokedDispatcher";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(OnBackInvokedDispatcher::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<OnBackInvokedDispatcher> for OnBackInvokedDispatcher {}

impl Deref for OnBackInvokedDispatcher {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl OnBackInvokedDispatcher {
    /// `public static final int PRIORITY_DEFAULT = 0`.
    pub const PRIORITY_DEFAULT: i32 = 0;

    /// `void registerOnBackInvokedCallback(@IntRange(from=0) int priority, @NonNull
    /// android.window.OnBackInvokedCallback callback)`: again with the same callback, it is the
    /// last one.
    pub fn register_on_back_invoked_callback<'l>(
        &self,
        env: &mut Env<'l>,
        priority: i32,
        callback: &OnBackInvokedCallback,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("registerOnBackInvokedCallback");
        env.call::<OnBackInvokedDispatcher, _, _>(self, &M, (priority, callback))
    }

    /// `void unregisterOnBackInvokedCallback(@NonNull android.window.OnBackInvokedCallback
    /// callback)`.
    pub fn unregister_on_back_invoked_callback<'l>(
        &self,
        env: &mut Env<'l>,
        callback: &OnBackInvokedCallback,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("unregisterOnBackInvokedCallback");
        env.call::<OnBackInvokedDispatcher, _, _>(self, &M, (callback,))
    }
}
