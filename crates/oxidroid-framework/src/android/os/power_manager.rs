//! `android.os.PowerManager`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Method, Object};

/// `public final class android.os.PowerManager`: the device's power state, as
/// `getSystemService(POWER_SERVICE)` gives it.
#[repr(transparent)]
pub struct PowerManager(Object);

// SAFETY: generated from `android/os/PowerManager.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for PowerManager {
    const NAME: &'static str = "android/os/PowerManager";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(PowerManager::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<PowerManager> for PowerManager {}

impl Deref for PowerManager {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl PowerManager {
    /// `public boolean isInteractive()`: whether the screen is on for the user.
    pub fn is_interactive<'l>(&self, env: &mut Env<'l>) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("isInteractive");
        env.call::<PowerManager, _, _>(self, &M, ())
    }

    /// `public boolean isDeviceIdleMode()`: whether the device is in Doze.
    pub fn is_device_idle_mode<'l>(&self, env: &mut Env<'l>) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("isDeviceIdleMode");
        env.call::<PowerManager, _, _>(self, &M, ())
    }

    /// `public boolean isIgnoringBatteryOptimizations(String packageName)`.
    pub fn is_ignoring_battery_optimizations<'l>(
        &self,
        env: &mut Env<'l>,
        package_name: Option<&JString>,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("isIgnoringBatteryOptimizations");
        env.call::<PowerManager, _, _>(self, &M, (package_name,))
    }
}
