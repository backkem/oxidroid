//! `android.app.ApplicationExitInfo`, and `android.app.NativeActivity` (a type identity only).

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method, Object};

use crate::android::app::Activity;
use crate::android::content::Context;
use crate::android::os::Parcelable;
use crate::java::io::InputStream;

/// `public final class android.app.ApplicationExitInfo`: how a process of the app ended, as Android
/// keeps it.
#[repr(transparent)]
pub struct ApplicationExitInfo(Object);

// SAFETY: generated from `android/app/ApplicationExitInfo.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for ApplicationExitInfo {
    const NAME: &'static str = "android/app/ApplicationExitInfo";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ApplicationExitInfo::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<ApplicationExitInfo> for ApplicationExitInfo {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for ApplicationExitInfo {}

impl Deref for ApplicationExitInfo {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ApplicationExitInfo {
    /// `public static final int REASON_EXIT_SELF = 1`.
    pub const REASON_EXIT_SELF: i32 = 1;
    /// `public static final int REASON_SIGNALED = 2`.
    pub const REASON_SIGNALED: i32 = 2;
    /// `public static final int REASON_LOW_MEMORY = 3`.
    pub const REASON_LOW_MEMORY: i32 = 3;
    /// `public static final int REASON_CRASH = 4`.
    pub const REASON_CRASH: i32 = 4;
    /// `public static final int REASON_CRASH_NATIVE = 5`.
    pub const REASON_CRASH_NATIVE: i32 = 5;
    /// `public static final int REASON_ANR = 6`.
    pub const REASON_ANR: i32 = 6;
    /// `public static final int REASON_INITIALIZATION_FAILURE = 7`.
    pub const REASON_INITIALIZATION_FAILURE: i32 = 7;
    /// `public static final int REASON_EXCESSIVE_RESOURCE_USAGE = 9`.
    pub const REASON_EXCESSIVE_RESOURCE_USAGE: i32 = 9;
    /// `public static final int REASON_MEMORY_LIMITER = 17`.
    pub const REASON_MEMORY_LIMITER: i32 = 17;

    /// This `ApplicationExitInfo` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public int getReason()`.
    pub fn get_reason<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getReason");
        env.call::<ApplicationExitInfo, _, _>(self, &M, ())
    }

    /// `public int getStatus()`: what it exited with, or the signal it was ended by; which of them,
    /// the reason says.
    pub fn get_status<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getStatus");
        env.call::<ApplicationExitInfo, _, _>(self, &M, ())
    }

    /// `public int getImportance()`: how much Android thought of the process then: 100 is in front
    /// of the user.
    pub fn get_importance<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getImportance");
        env.call::<ApplicationExitInfo, _, _>(self, &M, ())
    }

    /// `public long getTimestamp()`: in ms since 1970.
    pub fn get_timestamp<'l>(&self, env: &mut Env<'l>) -> Result<i64, Error<'l>> {
        static M: Method = Method::new("getTimestamp");
        env.call::<ApplicationExitInfo, _, _>(self, &M, ())
    }

    /// `public int getPid()`.
    pub fn get_pid<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getPid");
        env.call::<ApplicationExitInfo, _, _>(self, &M, ())
    }

    /// `public @Nullable String getDescription()`.
    pub fn get_description<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getDescription");
        env.call::<ApplicationExitInfo, _, _>(self, &M, ())
    }

    /// `public @Nullable java.io.InputStream getTraceInputStream() throws java.io.IOException`: the
    /// stacks as text after an ANR; after a native crash, the tombstone as a protobuf. Null when
    /// Android kept none.
    pub fn get_trace_input_stream<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, InputStream>>, Error<'l>> {
        static M: Method = Method::new("getTraceInputStream");
        env.call::<ApplicationExitInfo, _, _>(self, &M, ())
    }
}

/// `public class android.app.NativeActivity`: a type identity only, the activity class the apps
/// name in their manifests: what an intent that opens one names.
#[repr(transparent)]
pub struct NativeActivity(Activity);

// SAFETY: generated from `android/app/NativeActivity.class`: `#[repr(transparent)]` over
// `Activity`, its superclass; its own cell.
unsafe impl Class for NativeActivity {
    const NAME: &'static str = "android/app/NativeActivity";
    type Super = Activity;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(NativeActivity::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its bound ancestors `Activity` and `Context` (its
// interfaces have no bindings).
unsafe impl Is<NativeActivity> for NativeActivity {}
// SAFETY: as above.
unsafe impl Is<Activity> for NativeActivity {}
// SAFETY: as above.
unsafe impl Is<Context> for NativeActivity {}

impl Deref for NativeActivity {
    type Target = Activity;
    fn deref(&self) -> &Activity {
        &self.0
    }
}
