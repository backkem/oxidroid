//! `android.net.ConnectivityManager`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::net::{Network, NetworkCapabilities};

/// `public class android.net.ConnectivityManager`: says which networks the phone has, and which it
/// uses.
#[repr(transparent)]
pub struct ConnectivityManager(Object);

// SAFETY: generated from `android/net/ConnectivityManager.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for ConnectivityManager {
    const NAME: &'static str = "android/net/ConnectivityManager";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ConnectivityManager::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ConnectivityManager> for ConnectivityManager {}

impl Deref for ConnectivityManager {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ConnectivityManager {
    /// `public @Nullable @RequiresPermission(android.Manifest.permission.ACCESS_NETWORK_STATE)
    /// android.net.Network getActiveNetwork()`.
    pub fn get_active_network<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, Network>>, Error<'l>> {
        static M: Method = Method::new("getActiveNetwork");
        env.call::<ConnectivityManager, _, _>(self, &M, ())
    }

    /// `public @Nullable @RequiresPermission(android.Manifest.permission.ACCESS_NETWORK_STATE)
    /// android.net.NetworkCapabilities getNetworkCapabilities(@Nullable android.net.Network
    /// network)`.
    pub fn get_network_capabilities<'l>(
        &self,
        env: &mut Env<'l>,
        network: Option<&Network>,
    ) -> Result<Option<Local<'l, NetworkCapabilities>>, Error<'l>> {
        static M: Method = Method::new("getNetworkCapabilities");
        env.call::<ConnectivityManager, _, _>(self, &M, (network,))
    }
}
