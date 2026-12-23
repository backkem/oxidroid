//! Java package `android.content.pm`.

mod package_item_info;
mod package_manager;
mod package_manager_resolve_info_flags;
mod resolve_info;
mod service_info;

pub use package_item_info::PackageItemInfo;
pub use package_manager::PackageManager;
pub use package_manager_resolve_info_flags::PackageManagerResolveInfoFlags;
pub use resolve_info::{ActivityInfo, ResolveInfo};
pub use service_info::ServiceInfo;
