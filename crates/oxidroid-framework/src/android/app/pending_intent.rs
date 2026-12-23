//! `android.app.PendingIntent`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method, Object};

use crate::android::content::{Context, Intent};
use crate::android::os::Parcelable;

/// `public final class android.app.PendingIntent`: an intent another process (the notification
/// shade) may start as this app.
#[repr(transparent)]
pub struct PendingIntent(Object);

// SAFETY: generated from `android/app/PendingIntent.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for PendingIntent {
    const NAME: &'static str = "android/app/PendingIntent";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(PendingIntent::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<PendingIntent> for PendingIntent {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for PendingIntent {}

impl Deref for PendingIntent {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl PendingIntent {
    /// `public static final int FLAG_IMMUTABLE = 67108864`.
    pub const FLAG_IMMUTABLE: i32 = 67108864;
    /// `public static final int FLAG_UPDATE_CURRENT = 134217728`.
    pub const FLAG_UPDATE_CURRENT: i32 = 134217728;

    /// This `PendingIntent` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public static android.app.PendingIntent getActivity(android.content.Context context, int
    /// requestCode, android.content.Intent intent, int flags)`.
    pub fn get_activity<'l>(
        env: &mut Env<'l>,
        context: Option<&Context>,
        request_code: i32,
        intent: Option<&Intent>,
        flags: i32,
    ) -> Result<Option<Local<'l, PendingIntent>>, Error<'l>> {
        static M: Method = Method::new("getActivity");
        env.call_static::<PendingIntent, _, _>(&M, (context, request_code, intent, flags))
    }

    /// `public static android.app.PendingIntent getService(android.content.Context context, int
    /// requestCode, @NonNull android.content.Intent intent, int flags)`.
    pub fn get_service<'l>(
        env: &mut Env<'l>,
        context: Option<&Context>,
        request_code: i32,
        intent: &Intent,
        flags: i32,
    ) -> Result<Option<Local<'l, PendingIntent>>, Error<'l>> {
        static M: Method = Method::new("getService");
        env.call_static::<PendingIntent, _, _>(&M, (context, request_code, intent, flags))
    }

    /// `public static android.app.PendingIntent getBroadcast(android.content.Context context, int
    /// requestCode, @NonNull android.content.Intent intent, int flags)`.
    pub fn get_broadcast<'l>(
        env: &mut Env<'l>,
        context: Option<&Context>,
        request_code: i32,
        intent: &Intent,
        flags: i32,
    ) -> Result<Option<Local<'l, PendingIntent>>, Error<'l>> {
        static M: Method = Method::new("getBroadcast");
        env.call_static::<PendingIntent, _, _>(&M, (context, request_code, intent, flags))
    }

    /// `public @Nullable String getCreatorPackage()`: the package that made it, as Android says:
    /// how one who is sent it knows who asks.
    pub fn get_creator_package<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getCreatorPackage");
        env.call::<PendingIntent, _, _>(self, &M, ())
    }
}
