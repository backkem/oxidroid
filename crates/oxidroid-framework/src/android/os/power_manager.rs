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
    /// `public static final int THERMAL_STATUS_NONE = 0`.
    pub const THERMAL_STATUS_NONE: i32 = 0;
    /// `public static final int THERMAL_STATUS_SHUTDOWN = 6`.
    pub const THERMAL_STATUS_SHUTDOWN: i32 = 6;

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

    /// `public boolean isPowerSaveMode()`: whether the battery is being saved.
    pub fn is_power_save_mode<'l>(&self, env: &mut Env<'l>) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("isPowerSaveMode");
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

    /// `public int getCurrentThermalStatus()`: how far the device slows down for its heat, from
    /// none to its shutting down.
    pub fn get_current_thermal_status<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getCurrentThermalStatus");
        env.call::<PowerManager, _, _>(self, &M, ())
    }
}
