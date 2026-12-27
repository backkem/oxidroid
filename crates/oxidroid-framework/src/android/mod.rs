//! Android's own packages, and the classes of Java package `android`.

pub mod app;
pub mod content;
pub mod database;
pub mod graphics;
pub mod net;
pub mod os;
pub mod telecom;
pub mod text;
pub mod util;
pub mod view;
pub mod widget;
pub mod window;

mod manifest_permission;
mod r_drawable;

pub use manifest_permission::ManifestPermission;
pub use r_drawable::RDrawable;
