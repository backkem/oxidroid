//! `android.telecom.PhoneAccountHandle`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, JString, Local, Object};

use crate::android::content::ComponentName;
use crate::android::os::Parcelable;

/// `public final class android.telecom.PhoneAccountHandle`: the name of a phone account: the app's
/// component and an id of its choosing.
#[repr(transparent)]
pub struct PhoneAccountHandle(Object);

// SAFETY: generated from `android/telecom/PhoneAccountHandle.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for PhoneAccountHandle {
    const NAME: &'static str = "android/telecom/PhoneAccountHandle";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(PhoneAccountHandle::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<PhoneAccountHandle> for PhoneAccountHandle {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for PhoneAccountHandle {}

impl Deref for PhoneAccountHandle {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl PhoneAccountHandle {
    /// This `PhoneAccountHandle` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public PhoneAccountHandle(@NonNull android.content.ComponentName componentName, @NonNull
    /// String id)`.
    pub fn new<'l>(
        env: &mut Env<'l>,
        component_name: &ComponentName,
        id: &JString,
    ) -> Result<Local<'l, PhoneAccountHandle>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<PhoneAccountHandle, _>(&M, (component_name, id))
    }
}
