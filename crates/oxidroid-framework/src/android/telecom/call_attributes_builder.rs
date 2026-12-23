//! `android.telecom.CallAttributes.Builder`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, Local, Method, Object};

use crate::android::net::Uri;
use crate::android::telecom::{CallAttributes, PhoneAccountHandle};
use crate::java::lang::CharSequence;

/// `public static final class android.telecom.CallAttributes.Builder`: makes `CallAttributes`.
#[repr(transparent)]
pub struct CallAttributesBuilder(Object);

// SAFETY: generated from `android/telecom/CallAttributes$Builder.class`: `#[repr(transparent)]`
// over `Object`, its superclass; its own cell.
unsafe impl Class for CallAttributesBuilder {
    const NAME: &'static str = "android/telecom/CallAttributes$Builder";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(CallAttributesBuilder::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<CallAttributesBuilder> for CallAttributesBuilder {}

impl Deref for CallAttributesBuilder {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl CallAttributesBuilder {
    /// `public CallAttributes.Builder(@NonNull android.telecom.PhoneAccountHandle
    /// phoneAccountHandle, int callDirection, @NonNull CharSequence displayName, @NonNull
    /// android.net.Uri address)`.
    pub fn new<'l>(
        env: &mut Env<'l>,
        phone_account_handle: &PhoneAccountHandle,
        call_direction: i32,
        display_name: &CharSequence,
        address: &Uri,
    ) -> Result<Local<'l, CallAttributesBuilder>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<CallAttributesBuilder, _>(
            &M,
            (phone_account_handle, call_direction, display_name, address),
        )
    }

    /// `public @NonNull android.telecom.CallAttributes.Builder setCallType(int callType)`.
    pub fn set_call_type<'l>(
        &self,
        env: &mut Env<'l>,
        call_type: i32,
    ) -> Result<Local<'l, CallAttributesBuilder>, Error<'l>> {
        static M: Method = Method::new("setCallType");
        env.call::<CallAttributesBuilder, _, _>(self, &M, (call_type,))
    }

    /// `public @NonNull android.telecom.CallAttributes.Builder setCallCapabilities(int
    /// callCapabilities)`.
    pub fn set_call_capabilities<'l>(
        &self,
        env: &mut Env<'l>,
        call_capabilities: i32,
    ) -> Result<Local<'l, CallAttributesBuilder>, Error<'l>> {
        static M: Method = Method::new("setCallCapabilities");
        env.call::<CallAttributesBuilder, _, _>(self, &M, (call_capabilities,))
    }

    /// `public @NonNull android.telecom.CallAttributes build()`.
    pub fn build<'l>(&self, env: &mut Env<'l>) -> Result<Local<'l, CallAttributes>, Error<'l>> {
        static M: Method = Method::new("build");
        env.call::<CallAttributesBuilder, _, _>(self, &M, ())
    }
}
