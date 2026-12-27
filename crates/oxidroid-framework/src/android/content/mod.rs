//! Java package `android.content`.

pub mod pm;
pub mod res;

mod broadcast_receiver;
mod clip_data;
mod clip_data_item;
mod clipboard_manager;
mod component_name;
mod content_resolver;
mod context;
mod dialog_interface_on_click_listener;
mod intent;
mod service_connection;

pub use broadcast_receiver::{BroadcastReceiver, BroadcastReceiverImpl, BroadcastReceiverRust};
pub use clip_data::ClipData;
pub use clip_data_item::ClipDataItem;
pub use clipboard_manager::ClipboardManager;
pub use component_name::ComponentName;
pub use content_resolver::ContentResolver;
pub use context::Context;
pub use dialog_interface_on_click_listener::{
    DialogInterfaceOnClickListener, DialogInterfaceOnClickListenerImpl,
    DialogInterfaceOnClickListenerRust,
};
pub use intent::Intent;
pub use service_connection::{ServiceConnection, ServiceConnectionImpl, ServiceConnectionRust};
