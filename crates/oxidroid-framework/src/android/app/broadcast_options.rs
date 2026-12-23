//! `android.app.BroadcastOptions`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::os::Bundle;

/// `public class android.app.BroadcastOptions`: how a broadcast is sent, as a bundle for
/// `Context.sendBroadcast`.
#[repr(transparent)]
pub struct BroadcastOptions(Object);

// SAFETY: generated from `android/app/BroadcastOptions.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for BroadcastOptions {
    const NAME: &'static str = "android/app/BroadcastOptions";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(BroadcastOptions::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<BroadcastOptions> for BroadcastOptions {}

impl Deref for BroadcastOptions {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl BroadcastOptions {
    /// `public static @NonNull android.app.BroadcastOptions makeBasic()`.
    pub fn make_basic<'l>(env: &mut Env<'l>) -> Result<Local<'l, BroadcastOptions>, Error<'l>> {
        static M: Method = Method::new("makeBasic");
        env.call_static::<BroadcastOptions, _, _>(&M, ())
    }

    /// `public @NonNull android.app.BroadcastOptions setShareIdentityEnabled(boolean
    /// shareIdentityEnabled)`: lets the receiver read the sender's package
    /// (`BroadcastReceiver.getSentFromPackage`).
    pub fn set_share_identity_enabled<'l>(
        &self,
        env: &mut Env<'l>,
        share_identity_enabled: bool,
    ) -> Result<Local<'l, BroadcastOptions>, Error<'l>> {
        static M: Method = Method::new("setShareIdentityEnabled");
        env.call::<BroadcastOptions, _, _>(self, &M, (share_identity_enabled,))
    }

    /// `public @NonNull android.os.Bundle toBundle()`.
    pub fn to_bundle<'l>(&self, env: &mut Env<'l>) -> Result<Local<'l, Bundle>, Error<'l>> {
        static M: Method = Method::new("toBundle");
        env.call::<BroadcastOptions, _, _>(self, &M, ())
    }
}
