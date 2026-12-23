//! `android.telecom.PhoneAccount.Builder`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, Local, Method, Object};

use crate::android::telecom::{PhoneAccount, PhoneAccountHandle};
use crate::java::lang::CharSequence;

/// `public static class android.telecom.PhoneAccount.Builder`: makes a `PhoneAccount`.
#[repr(transparent)]
pub struct PhoneAccountBuilder(Object);

// SAFETY: generated from `android/telecom/PhoneAccount$Builder.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for PhoneAccountBuilder {
    const NAME: &'static str = "android/telecom/PhoneAccount$Builder";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(PhoneAccountBuilder::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<PhoneAccountBuilder> for PhoneAccountBuilder {}

impl Deref for PhoneAccountBuilder {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl PhoneAccountBuilder {
    /// `public PhoneAccount.Builder(android.telecom.PhoneAccountHandle accountHandle, CharSequence
    /// label)`.
    pub fn new<'l>(
        env: &mut Env<'l>,
        account_handle: Option<&PhoneAccountHandle>,
        label: Option<&CharSequence>,
    ) -> Result<Local<'l, PhoneAccountBuilder>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<PhoneAccountBuilder, _>(&M, (account_handle, label))
    }

    /// `public android.telecom.PhoneAccount.Builder setCapabilities(int capabilities)`.
    pub fn set_capabilities<'l>(
        &self,
        env: &mut Env<'l>,
        capabilities: i32,
    ) -> Result<Option<Local<'l, PhoneAccountBuilder>>, Error<'l>> {
        static M: Method = Method::new("setCapabilities");
        env.call::<PhoneAccountBuilder, _, _>(self, &M, (capabilities,))
    }

    /// `public android.telecom.PhoneAccount build()`.
    pub fn build<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, PhoneAccount>>, Error<'l>> {
        static M: Method = Method::new("build");
        env.call::<PhoneAccountBuilder, _, _>(self, &M, ())
    }
}
