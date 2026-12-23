//! `android.app.NotificationChannel`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, JString, Local, Object};

use crate::android::os::Parcelable;
use crate::java::lang::CharSequence;

/// `public final class android.app.NotificationChannel`: a kind of notification the user can turn
/// off or quieten in Settings, by its id.
#[repr(transparent)]
pub struct NotificationChannel(Object);

// SAFETY: generated from `android/app/NotificationChannel.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for NotificationChannel {
    const NAME: &'static str = "android/app/NotificationChannel";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(NotificationChannel::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<NotificationChannel> for NotificationChannel {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for NotificationChannel {}

impl Deref for NotificationChannel {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl NotificationChannel {
    /// This `NotificationChannel` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public NotificationChannel(String id, CharSequence name, int importance)`.
    pub fn new<'l>(
        env: &mut Env<'l>,
        id: Option<&JString>,
        name: Option<&CharSequence>,
        importance: i32,
    ) -> Result<Local<'l, NotificationChannel>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<NotificationChannel, _>(&M, (id, name, importance))
    }
}
