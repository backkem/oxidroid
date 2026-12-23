//! `android.app.Notification.Builder`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, JString, Local, Method, Object};

use crate::android::app::{Notification, NotificationStyle, PendingIntent};
use crate::android::content::Context;
use crate::java::lang::CharSequence;

/// `public static class android.app.Notification.Builder`: makes a `Notification` from its parts.
#[repr(transparent)]
pub struct NotificationBuilder(Object);

// SAFETY: generated from `android/app/Notification$Builder.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for NotificationBuilder {
    const NAME: &'static str = "android/app/Notification$Builder";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(NotificationBuilder::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<NotificationBuilder> for NotificationBuilder {}

impl Deref for NotificationBuilder {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl NotificationBuilder {
    /// `public Notification.Builder(android.content.Context context, String channelId)`.
    pub fn new<'l>(
        env: &mut Env<'l>,
        context: Option<&Context>,
        channel_id: Option<&JString>,
    ) -> Result<Local<'l, NotificationBuilder>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<NotificationBuilder, _>(&M, (context, channel_id))
    }

    /// `public @NonNull android.app.Notification.Builder setContentTitle(CharSequence title)`.
    pub fn set_content_title<'l>(
        &self,
        env: &mut Env<'l>,
        title: Option<&CharSequence>,
    ) -> Result<Local<'l, NotificationBuilder>, Error<'l>> {
        static M: Method = Method::new("setContentTitle");
        env.call::<NotificationBuilder, _, _>(self, &M, (title,))
    }

    /// `public @NonNull android.app.Notification.Builder setContentText(CharSequence text)`.
    pub fn set_content_text<'l>(
        &self,
        env: &mut Env<'l>,
        text: Option<&CharSequence>,
    ) -> Result<Local<'l, NotificationBuilder>, Error<'l>> {
        static M: Method = Method::new("setContentText");
        env.call::<NotificationBuilder, _, _>(self, &M, (text,))
    }

    /// `public @NonNull android.app.Notification.Builder setSmallIcon(@DrawableRes int icon)`.
    pub fn set_small_icon<'l>(
        &self,
        env: &mut Env<'l>,
        icon: i32,
    ) -> Result<Local<'l, NotificationBuilder>, Error<'l>> {
        static M: Method = Method::new("setSmallIcon");
        env.call::<NotificationBuilder, _, _>(self, &M, (icon,))
    }

    /// `public @NonNull android.app.Notification.Builder setOngoing(boolean ongoing)`.
    pub fn set_ongoing<'l>(
        &self,
        env: &mut Env<'l>,
        ongoing: bool,
    ) -> Result<Local<'l, NotificationBuilder>, Error<'l>> {
        static M: Method = Method::new("setOngoing");
        env.call::<NotificationBuilder, _, _>(self, &M, (ongoing,))
    }

    /// `public @NonNull android.app.Notification.Builder setContentIntent(android.app.PendingIntent
    /// intent)`.
    pub fn set_content_intent<'l>(
        &self,
        env: &mut Env<'l>,
        intent: Option<&PendingIntent>,
    ) -> Result<Local<'l, NotificationBuilder>, Error<'l>> {
        static M: Method = Method::new("setContentIntent");
        env.call::<NotificationBuilder, _, _>(self, &M, (intent,))
    }

    /// `public @NonNull android.app.Notification.Builder setStyle(android.app.Notification.Style
    /// style)`.
    pub fn set_style<'l>(
        &self,
        env: &mut Env<'l>,
        style: Option<&NotificationStyle>,
    ) -> Result<Local<'l, NotificationBuilder>, Error<'l>> {
        static M: Method = Method::new("setStyle");
        env.call::<NotificationBuilder, _, _>(self, &M, (style,))
    }

    /// `public @NonNull android.app.Notification.Builder setCategory(String category)`.
    pub fn set_category<'l>(
        &self,
        env: &mut Env<'l>,
        category: Option<&JString>,
    ) -> Result<Local<'l, NotificationBuilder>, Error<'l>> {
        static M: Method = Method::new("setCategory");
        env.call::<NotificationBuilder, _, _>(self, &M, (category,))
    }

    /// `public @NonNull @RequiresPermission(android.Manifest.permission.USE_FULL_SCREEN_INTENT)
    /// android.app.Notification.Builder setFullScreenIntent(android.app.PendingIntent intent,
    /// boolean highPriority)`.
    pub fn set_full_screen_intent<'l>(
        &self,
        env: &mut Env<'l>,
        intent: Option<&PendingIntent>,
        high_priority: bool,
    ) -> Result<Local<'l, NotificationBuilder>, Error<'l>> {
        static M: Method = Method::new("setFullScreenIntent");
        env.call::<NotificationBuilder, _, _>(self, &M, (intent, high_priority))
    }

    /// `public @Deprecated android.app.Notification.Builder addAction(int icon, CharSequence title,
    /// android.app.PendingIntent intent)`.
    pub fn add_action<'l>(
        &self,
        env: &mut Env<'l>,
        icon: i32,
        title: Option<&CharSequence>,
        intent: Option<&PendingIntent>,
    ) -> Result<Option<Local<'l, NotificationBuilder>>, Error<'l>> {
        static M: Method = Method::new("addAction");
        env.call::<NotificationBuilder, _, _>(self, &M, (icon, title, intent))
    }

    /// `public @NonNull android.app.Notification build()`.
    pub fn build<'l>(&self, env: &mut Env<'l>) -> Result<Local<'l, Notification>, Error<'l>> {
        static M: Method = Method::new("build");
        env.call::<NotificationBuilder, _, _>(self, &M, ())
    }
}
