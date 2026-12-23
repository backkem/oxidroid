//! `android.window.OnBackInvokedCallback`: how a window hears the system's way back, made by a
//! gesture or a button, on the main thread.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

/// `public interface android.window.OnBackInvokedCallback`.
#[repr(transparent)]
pub struct OnBackInvokedCallback(Object);

// SAFETY: generated from `android/window/OnBackInvokedCallback.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for OnBackInvokedCallback {
    const NAME: &'static str = "android/window/OnBackInvokedCallback";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(OnBackInvokedCallback::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<OnBackInvokedCallback> for OnBackInvokedCallback {}

impl Deref for OnBackInvokedCallback {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl OnBackInvokedCallback {
    /// `void onBackInvoked()`.
    pub fn on_back_invoked<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("onBackInvoked");
        env.call::<OnBackInvokedCallback, _, _>(self, &M, ())
    }
}
