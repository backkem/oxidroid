//! `android.os.BatteryManager`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

/// `public class android.os.BatteryManager`: the battery, as `getSystemService(BATTERY_SERVICE)`
/// gives it.
#[repr(transparent)]
pub struct BatteryManager(Object);

// SAFETY: generated from `android/os/BatteryManager.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for BatteryManager {
    const NAME: &'static str = "android/os/BatteryManager";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(BatteryManager::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<BatteryManager> for BatteryManager {}

impl Deref for BatteryManager {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl BatteryManager {
    /// `public static final int BATTERY_PROPERTY_CHARGE_COUNTER = 1`.
    pub const BATTERY_PROPERTY_CHARGE_COUNTER: i32 = 1;
    /// `public static final int BATTERY_PROPERTY_CURRENT_NOW = 2`.
    pub const BATTERY_PROPERTY_CURRENT_NOW: i32 = 2;
    /// `public static final int BATTERY_PROPERTY_CAPACITY = 4`.
    pub const BATTERY_PROPERTY_CAPACITY: i32 = 4;

    /// `public int getIntProperty(int id)`: `Integer.MIN_VALUE` where the device does not know.
    pub fn get_int_property<'l>(&self, env: &mut Env<'l>, id: i32) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getIntProperty");
        env.call::<BatteryManager, _, _>(self, &M, (id,))
    }

    /// `public boolean isCharging()`.
    pub fn is_charging<'l>(&self, env: &mut Env<'l>) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("isCharging");
        env.call::<BatteryManager, _, _>(self, &M, ())
    }
}
