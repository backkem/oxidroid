//! `android.app.NotificationManager`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

use crate::android::app::{Notification, NotificationChannel};

/// `public class android.app.NotificationManager`: the system's notifications, as
/// `getSystemService` gives them.
#[repr(transparent)]
pub struct NotificationManager(Object);

// SAFETY: generated from `android/app/NotificationManager.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for NotificationManager {
    const NAME: &'static str = "android/app/NotificationManager";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(NotificationManager::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<NotificationManager> for NotificationManager {}

impl Deref for NotificationManager {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl NotificationManager {
    /// `public static final int IMPORTANCE_LOW = 2`.
    pub const IMPORTANCE_LOW: i32 = 2;
    /// `public static final int IMPORTANCE_HIGH = 4`.
    pub const IMPORTANCE_HIGH: i32 = 4;

    /// `public void createNotificationChannel(@NonNull android.app.NotificationChannel channel)`.
    pub fn create_notification_channel<'l>(
        &self,
        env: &mut Env<'l>,
        channel: &NotificationChannel,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("createNotificationChannel");
        env.call::<NotificationManager, _, _>(self, &M, (channel,))
    }

    /// `public boolean areNotificationsEnabled()`.
    pub fn are_notifications_enabled<'l>(&self, env: &mut Env<'l>) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("areNotificationsEnabled");
        env.call::<NotificationManager, _, _>(self, &M, ())
    }

    /// `public void notify(int id, android.app.Notification notification)`.
    pub fn notify<'l>(
        &self,
        env: &mut Env<'l>,
        id: i32,
        notification: Option<&Notification>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("notify");
        env.call::<NotificationManager, _, _>(self, &M, (id, notification))
    }

    /// `public void cancel(int id)`.
    pub fn cancel<'l>(&self, env: &mut Env<'l>, id: i32) -> Result<(), Error<'l>> {
        static M: Method = Method::new("cancel");
        env.call::<NotificationManager, _, _>(self, &M, (id,))
    }

    /// `public boolean canUseFullScreenIntent()`.
    pub fn can_use_full_screen_intent<'l>(&self, env: &mut Env<'l>) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("canUseFullScreenIntent");
        env.call::<NotificationManager, _, _>(self, &M, ())
    }
}
