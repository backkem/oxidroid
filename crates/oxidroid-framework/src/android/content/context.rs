//! `android.content.Context`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Level, Local, Method, Object};

use crate::android::content::pm::PackageManager;
use crate::android::content::res::Resources;
use crate::android::content::{ComponentName, ContentResolver, Intent, ServiceConnection};
use crate::android::os::{Bundle, Looper};
use crate::android::view::Display;
use crate::java::io::File;
use crate::java::util::Executor;

/// `public abstract class android.content.Context`: what an `Application` and an `Activity` are
/// (each across ancestors that have no bindings: `ContextWrapper`, `ContextThemeWrapper`).
#[repr(transparent)]
pub struct Context(Object);

// SAFETY: generated from `android/content/Context.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Context {
    const NAME: &'static str = "android/content/Context";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Context::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Context> for Context {}

impl Deref for Context {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Context {
    /// `public static final String ACTIVITY_SERVICE = "activity"`.
    pub const ACTIVITY_SERVICE: &'static str = "activity";
    /// `public static final String CLIPBOARD_SERVICE = "clipboard"`.
    pub const CLIPBOARD_SERVICE: &'static str = "clipboard";
    /// `public static final int BIND_AUTO_CREATE = 1`.
    pub const BIND_AUTO_CREATE: i32 = 1;
    /// `public static final String POWER_SERVICE = "power"`.
    pub const POWER_SERVICE: &'static str = "power";

    /// `public abstract String getPackageName()`.
    pub fn get_package_name<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getPackageName");
        env.call::<Context, _, _>(self, &M, ())
    }

    /// `public abstract android.content.ContentResolver getContentResolver()`.
    pub fn get_content_resolver<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, ContentResolver>>, Error<'l>> {
        static M: Method = Method::new("getContentResolver");
        env.call::<Context, _, _>(self, &M, ())
    }

    /// `public abstract android.os.Looper getMainLooper()`.
    pub fn get_main_looper<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, Looper>>, Error<'l>> {
        static M: Method = Method::new("getMainLooper");
        env.call::<Context, _, _>(self, &M, ())
    }

    /// `public abstract Object getSystemService(@NonNull String name)`.
    pub fn get_system_service<'l>(
        &self,
        env: &mut Env<'l>,
        name: &JString,
    ) -> Result<Option<Local<'l, Object>>, Error<'l>> {
        static M: Method = Method::new("getSystemService");
        env.call::<Context, _, _>(self, &M, (name,))
    }

    /// `public final <T> T getSystemService(@NonNull Class<T> serviceClass)`. `T`'s class is given
    /// by Rust's type; what Java returns is checked to be a `T`.
    pub fn get_system_service_class<'l, T: Class>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, T>>, Error<'l>> {
        static M: Method = Method::new("getSystemService");
        let service_class = env.class_object::<T>()?;
        let service: Option<Local<'l, Object>> =
            env.call::<Context, _, _>(self, &M, (&*service_class,))?;
        env.checked::<T, Object>(service, "android.content.Context.getSystemService")
    }

    /// `public boolean shouldShowRequestPermissionRationale(@NonNull String permission)`, added in
    /// API level 37, behind a flag there: on a device below it, [`Error::Newer`], and on one whose
    /// flag is off, [`Error::Missing`].
    pub fn should_show_request_permission_rationale<'l>(
        &self,
        env: &mut Env<'l>,
        permission: &JString,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::since("shouldShowRequestPermissionRationale", Level::new(37, 0));
        env.call::<Context, _, _>(self, &M, (permission,))
    }

    /// `public abstract int checkSelfPermission(@NonNull String permission)`.
    pub fn check_self_permission<'l>(
        &self,
        env: &mut Env<'l>,
        permission: &JString,
    ) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("checkSelfPermission");
        env.call::<Context, _, _>(self, &M, (permission,))
    }

    /// `public abstract @Nullable android.content.ComponentName
    /// startForegroundService(android.content.Intent service)`: from an activity Android has in
    /// front (a start from the background is refused); the service must call `startForeground` soon
    /// after.
    pub fn start_foreground_service<'l>(
        &self,
        env: &mut Env<'l>,
        service: Option<&Intent>,
    ) -> Result<Option<Local<'l, ComponentName>>, Error<'l>> {
        static M: Method = Method::new("startForegroundService");
        env.call::<Context, _, _>(self, &M, (service,))
    }

    /// `public abstract @Nullable android.content.ComponentName startService(android.content.Intent
    /// service)`: another app's service started by name, which Android refuses when it is not
    /// exported.
    pub fn start_service<'l>(
        &self,
        env: &mut Env<'l>,
        service: Option<&Intent>,
    ) -> Result<Option<Local<'l, ComponentName>>, Error<'l>> {
        static M: Method = Method::new("startService");
        env.call::<Context, _, _>(self, &M, (service,))
    }

    /// `public abstract boolean stopService(android.content.Intent service)`: an app stops its own
    /// service so; the service hears `onDestroy`.
    pub fn stop_service<'l>(
        &self,
        env: &mut Env<'l>,
        service: Option<&Intent>,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("stopService");
        env.call::<Context, _, _>(self, &M, (service,))
    }

    /// `public @NonNull android.view.Display getDisplay()`: the display that an activity is on; a
    /// context that is on none throws.
    pub fn get_display<'l>(&self, env: &mut Env<'l>) -> Result<Local<'l, Display>, Error<'l>> {
        static M: Method = Method::new("getDisplay");
        env.call::<Context, _, _>(self, &M, ())
    }

    /// `public java.util.concurrent.Executor getMainExecutor()`: runs what it is given on the main
    /// thread: what Telecom's answers and callbacks are handed to here.
    pub fn get_main_executor<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, Executor>>, Error<'l>> {
        static M: Method = Method::new("getMainExecutor");
        env.call::<Context, _, _>(self, &M, ())
    }

    /// `public void sendBroadcast(@NonNull android.content.Intent intent, @Nullable String
    /// receiverPermission, @Nullable android.os.Bundle options)`: to the receivers the intent
    /// names; `options` from `BroadcastOptions`, null for none.
    pub fn send_broadcast<'l>(
        &self,
        env: &mut Env<'l>,
        intent: &Intent,
        receiver_permission: Option<&JString>,
        options: Option<&Bundle>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("sendBroadcast");
        env.call::<Context, _, _>(self, &M, (intent, receiver_permission, options))
    }

    /// `public abstract boolean bindService(@NonNull @RequiresPermission android.content.Intent
    /// service, @NonNull android.content.ServiceConnection conn, int flags)`: binds the service the
    /// intent names, telling `conn`; while bound, its process is kept at the binder's importance.
    pub fn bind_service<'l>(
        &self,
        env: &mut Env<'l>,
        service: &Intent,
        conn: &ServiceConnection,
        flags: i32,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("bindService");
        env.call::<Context, _, _>(self, &M, (service, conn, flags))
    }

    /// `public abstract void unbindService(@NonNull android.content.ServiceConnection conn)`.
    pub fn unbind_service<'l>(
        &self,
        env: &mut Env<'l>,
        conn: &ServiceConnection,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("unbindService");
        env.call::<Context, _, _>(self, &M, (conn,))
    }

    /// `public abstract java.io.File getFilesDir()`: the app's own private files.
    pub fn get_files_dir<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, File>>, Error<'l>> {
        static M: Method = Method::new("getFilesDir");
        env.call::<Context, _, _>(self, &M, ())
    }

    /// `public abstract android.content.Context getApplicationContext()`: the process's one
    /// context, which outlives the one a receiver is handed.
    pub fn get_application_context<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, Context>>, Error<'l>> {
        static M: Method = Method::new("getApplicationContext");
        env.call::<Context, _, _>(self, &M, ())
    }

    /// `public abstract void startActivity(@RequiresPermission android.content.Intent intent)`:
    /// opens another activity, another app's too: the share sheet.
    pub fn start_activity<'l>(
        &self,
        env: &mut Env<'l>,
        intent: Option<&Intent>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("startActivity");
        env.call::<Context, _, _>(self, &M, (intent,))
    }

    /// `public abstract android.content.pm.PackageManager getPackageManager()`.
    pub fn get_package_manager<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, PackageManager>>, Error<'l>> {
        static M: Method = Method::new("getPackageManager");
        env.call::<Context, _, _>(self, &M, ())
    }

    /// `public abstract android.content.res.Resources getResources()`.
    pub fn get_resources<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, Resources>>, Error<'l>> {
        static M: Method = Method::new("getResources");
        env.call::<Context, _, _>(self, &M, ())
    }
}
