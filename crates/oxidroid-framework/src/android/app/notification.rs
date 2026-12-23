//! `android.app.Notification`, and `android.app.Notification.Style` (a type identity only).

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is, Object};

use crate::android::os::Parcelable;

/// `public class android.app.Notification`: what the notification shade shows, made by a
/// `Notification.Builder`.
#[repr(transparent)]
pub struct Notification(Object);

// SAFETY: generated from `android/app/Notification.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for Notification {
    const NAME: &'static str = "android/app/Notification";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Notification::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<Notification> for Notification {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for Notification {}

impl Deref for Notification {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Notification {
    /// `public static final String CATEGORY_CALL = "call"`.
    pub const CATEGORY_CALL: &'static str = "call";

    /// This `Notification` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }
}

/// `public abstract static class android.app.Notification.Style`: how a notification is laid out
/// beyond its title and text; a `CallStyle` is one.
#[repr(transparent)]
pub struct NotificationStyle(Object);

// SAFETY: generated from `android/app/Notification$Style.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for NotificationStyle {
    const NAME: &'static str = "android/app/Notification$Style";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(NotificationStyle::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<NotificationStyle> for NotificationStyle {}

impl Deref for NotificationStyle {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}
