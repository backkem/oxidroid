//! Java package `android.net`.

mod connectivity_manager;
mod network;
mod network_capabilities;
mod uri;

pub use connectivity_manager::ConnectivityManager;
pub use network::Network;
pub use network_capabilities::NetworkCapabilities;
pub use uri::Uri;
