//! `android.app.ActivityManager`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method, Object};

use crate::android::app::ApplicationExitInfo;
use crate::java::util::List;

/// `public class android.app.ActivityManager`: what `Context.getSystemService(ACTIVITY_SERVICE)`
/// gives; here for how the app's processes ended.
#[repr(transparent)]
pub struct ActivityManager(Object);

// SAFETY: generated from `android/app/ActivityManager.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for ActivityManager {
    const NAME: &'static str = "android/app/ActivityManager";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ActivityManager::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ActivityManager> for ActivityManager {}

impl Deref for ActivityManager {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ActivityManager {
    /// `public @NonNull java.util.List<android.app.ApplicationExitInfo>
    /// getHistoricalProcessExitReasons(@Nullable String packageName, @IntRange(from=0) int pid,
    /// @IntRange(from=0) int maxNum)`: the latest first; `null` is the app's own package, 0 any
    /// process.
    pub fn get_historical_process_exit_reasons<'l>(
        &self,
        env: &mut Env<'l>,
        package_name: Option<&JString>,
        pid: i32,
        max_num: i32,
    ) -> Result<Local<'l, List<ApplicationExitInfo>>, Error<'l>> {
        static M: Method = Method::new("getHistoricalProcessExitReasons");
        env.call::<ActivityManager, _, _>(self, &M, (package_name, pid, max_num))
    }
}
