//! Java package `android.app`.

mod activity;
mod activity_manager;
mod alert_dialog;
mod alert_dialog_builder;
mod application;
mod application_exit_info;
mod broadcast_options;
mod native_activity;
mod notification;
mod notification_builder;
mod notification_call_style;
mod notification_channel;
mod notification_manager;
mod pending_intent;
mod person_builder;
mod service;

pub use activity::Activity;
pub use activity_manager::ActivityManager;
pub use alert_dialog::AlertDialog;
pub use alert_dialog_builder::{AlertDialogBuilder, DialogInterface};
pub use application::{
    Application, ApplicationImpl, ApplicationRust, OnCreateCalled, OnTrimMemoryCalled,
};
pub use application_exit_info::ApplicationExitInfo;
pub use broadcast_options::BroadcastOptions;
pub use native_activity::{NativeActivity, NativeActivityImpl, NativeActivityRust};
pub use notification::{Notification, NotificationStyle};
pub use notification_builder::NotificationBuilder;
pub use notification_call_style::{NotificationCallStyle, Person};
pub use notification_channel::NotificationChannel;
pub use notification_manager::NotificationManager;
pub use pending_intent::PendingIntent;
pub use person_builder::PersonBuilder;
pub use service::{Service, ServiceImpl, ServiceRust};
