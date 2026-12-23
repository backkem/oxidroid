//! `android.telecom.TelecomManager`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

use crate::android::os::OutcomeReceiver;
use crate::android::telecom::{
    CallAttributes, CallControl, CallControlCallback, CallEventCallback, CallException,
    PhoneAccount,
};
use crate::java::util::Executor;

/// `public class android.telecom.TelecomManager`: the system's calls, as `getSystemService` gives
/// it: an app registers its phone account and adds its own calls, which Android then shows and
/// routes as calls.
#[repr(transparent)]
pub struct TelecomManager(Object);

// SAFETY: generated from `android/telecom/TelecomManager.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for TelecomManager {
    const NAME: &'static str = "android/telecom/TelecomManager";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(TelecomManager::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<TelecomManager> for TelecomManager {}

impl Deref for TelecomManager {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl TelecomManager {
    /// `public void registerPhoneAccount(android.telecom.PhoneAccount account)`.
    pub fn register_phone_account<'l>(
        &self,
        env: &mut Env<'l>,
        account: Option<&PhoneAccount>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("registerPhoneAccount");
        env.call::<TelecomManager, _, _>(self, &M, (account,))
    }

    /// `public @RequiresPermission(android.Manifest.permission.MANAGE_OWN_CALLS) void
    /// addCall(@NonNull android.telecom.CallAttributes callAttributes, @NonNull
    /// java.util.concurrent.Executor executor, @NonNull
    /// android.os.OutcomeReceiver<android.telecom.CallControl, android.telecom.CallException>
    /// pendingControl, @NonNull android.telecom.CallControlCallback handshakes, @NonNull
    /// android.telecom.CallEventCallback events)`: the call is Android's once the answer gives its
    /// `CallControl`; until then, nothing of it is shown.
    pub fn add_call<'l>(
        &self,
        env: &mut Env<'l>,
        call_attributes: &CallAttributes,
        executor: &Executor,
        pending_control: &OutcomeReceiver<CallControl, CallException>,
        handshakes: &CallControlCallback,
        events: &CallEventCallback,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("addCall");
        env.call::<TelecomManager, _, _>(
            self,
            &M,
            (
                call_attributes,
                executor,
                pending_control,
                handshakes,
                events,
            ),
        )
    }
}
