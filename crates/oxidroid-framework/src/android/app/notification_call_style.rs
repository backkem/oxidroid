//! `android.app.Notification.CallStyle`, and `android.app.Person` (a type identity only).

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::app::{NotificationStyle, PendingIntent};
use crate::android::os::Parcelable;

/// `public static class android.app.Notification.CallStyle`: a call's notification: who, and the
/// buttons Android draws for it (answer and decline, or hang up), each sending its pending intent.
#[repr(transparent)]
pub struct NotificationCallStyle(NotificationStyle);

// SAFETY: generated from `android/app/Notification$CallStyle.class`: `#[repr(transparent)]` over
// `NotificationStyle`, its superclass; its own cell.
unsafe impl Class for NotificationCallStyle {
    const NAME: &'static str = "android/app/Notification$CallStyle";
    type Super = NotificationStyle;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(NotificationCallStyle::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its bound ancestor `NotificationStyle`.
unsafe impl Is<NotificationCallStyle> for NotificationCallStyle {}
// SAFETY: as above.
unsafe impl Is<NotificationStyle> for NotificationCallStyle {}

impl Deref for NotificationCallStyle {
    type Target = NotificationStyle;
    fn deref(&self) -> &NotificationStyle {
        &self.0
    }
}

impl NotificationCallStyle {
    /// `public static @NonNull android.app.Notification.CallStyle forIncomingCall(@NonNull
    /// android.app.Person person, @NonNull android.app.PendingIntent declineIntent, @NonNull
    /// android.app.PendingIntent answerIntent)`.
    pub fn for_incoming_call<'l>(
        env: &mut Env<'l>,
        person: &Person,
        decline_intent: &PendingIntent,
        answer_intent: &PendingIntent,
    ) -> Result<Local<'l, NotificationCallStyle>, Error<'l>> {
        static M: Method = Method::new("forIncomingCall");
        env.call_static::<NotificationCallStyle, _, _>(&M, (person, decline_intent, answer_intent))
    }

    /// `public static @NonNull android.app.Notification.CallStyle forOngoingCall(@NonNull
    /// android.app.Person person, @NonNull android.app.PendingIntent hangUpIntent)`.
    pub fn for_ongoing_call<'l>(
        env: &mut Env<'l>,
        person: &Person,
        hang_up_intent: &PendingIntent,
    ) -> Result<Local<'l, NotificationCallStyle>, Error<'l>> {
        static M: Method = Method::new("forOngoingCall");
        env.call_static::<NotificationCallStyle, _, _>(&M, (person, hang_up_intent))
    }
}

/// `public final class android.app.Person`: someone a notification is about: here the other end of
/// a call.
#[repr(transparent)]
pub struct Person(Object);

// SAFETY: generated from `android/app/Person.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Person {
    const NAME: &'static str = "android/app/Person";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Person::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<Person> for Person {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for Person {}

impl Deref for Person {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}
