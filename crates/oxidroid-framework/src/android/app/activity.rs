//! `android.app.Activity`.

use core::ops::Deref;

use oxidroid_jni::{
    Answer, Class, ClassCell, Env, Error, Is, JString, Local, Method, ObjectArray, Throwable,
};

use crate::android::app::Application;
use crate::android::content::{Context, Intent};
use crate::android::os::{Once, Outcome, OutcomeReceiver, OutcomeReceiverRust};
use crate::android::view::{View, ViewGroupLayoutParams, Window};
use crate::android::window::OnBackInvokedDispatcher;
use crate::java::lang::{Runnable, Void};

/// `public class android.app.Activity`, a `Context` across two ancestors with no bindings
/// (`ContextThemeWrapper`, `ContextWrapper`).
#[repr(transparent)]
pub struct Activity(Context);

// SAFETY: generated from `android/app/Activity.class`: `#[repr(transparent)]` over `Context`, its
// nearest bound superclass; its own cell.
unsafe impl Class for Activity {
    const NAME: &'static str = "android/app/Activity";
    type Super = Context;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Activity::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its bound ancestor `Context` (its interfaces have no
// bindings).
unsafe impl Is<Activity> for Activity {}
// SAFETY: as above.
unsafe impl Is<Context> for Activity {}

impl Deref for Activity {
    type Target = Context;
    fn deref(&self) -> &Context {
        &self.0
    }
}

impl Activity {
    /// `public static final int FULLSCREEN_MODE_REQUEST_ENTER = 1`.
    pub const FULLSCREEN_MODE_REQUEST_ENTER: i32 = 1;
    /// `public static final int FULLSCREEN_MODE_REQUEST_EXIT = 0`.
    pub const FULLSCREEN_MODE_REQUEST_EXIT: i32 = 0;
    /// `public static final int RESULT_OK = -1`.
    pub const RESULT_OK: i32 = -1;

    /// `public android.content.Intent getIntent()`: the intent that started this activity (a call's
    /// answer, when the notification opened it).
    pub fn get_intent<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, Intent>>, Error<'l>> {
        static M: Method = Method::new("getIntent");
        env.call::<Activity, _, _>(self, &M, ())
    }

    /// `public void startActivityForResult(@RequiresPermission android.content.Intent intent, int
    /// requestCode)`: its answer goes to the activity's `onActivityResult`, which `NativeActivity`
    /// leaves as it is: `NativeActivity$Rust` hears it.
    pub fn start_activity_for_result<'l>(
        &self,
        env: &mut Env<'l>,
        intent: Option<&Intent>,
        request_code: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("startActivityForResult");
        env.call::<Activity, _, _>(self, &M, (intent, request_code))
    }

    /// `public void finish()`: closes the activity.
    pub fn finish<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("finish");
        env.call::<Activity, _, _>(self, &M, ())
    }

    /// `public boolean moveTaskToBack(boolean nonRoot)`: what the way back does at the end: the app
    /// is out of sight and lives on. `nonRoot`: from any of its activities.
    pub fn move_task_to_back<'l>(
        &self,
        env: &mut Env<'l>,
        non_root: bool,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("moveTaskToBack");
        env.call::<Activity, _, _>(self, &M, (non_root,))
    }

    /// `public final void runOnUiThread(Runnable action)`.
    pub fn run_on_ui_thread<'l>(
        &self,
        env: &mut Env<'l>,
        action: Option<&Runnable>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("runOnUiThread");
        env.call::<Activity, _, _>(self, &M, (action,))
    }

    /// `public void addContentView(android.view.View view, android.view.ViewGroup.LayoutParams
    /// params)`: one more beside what the activity shows.
    pub fn add_content_view<'l>(
        &self,
        env: &mut Env<'l>,
        view: Option<&View>,
        params: Option<&ViewGroupLayoutParams>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("addContentView");
        env.call::<Activity, _, _>(self, &M, (view, params))
    }

    /// `public @NonNull android.window.OnBackInvokedDispatcher getOnBackInvokedDispatcher()`.
    pub fn get_on_back_invoked_dispatcher<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Local<'l, OnBackInvokedDispatcher>, Error<'l>> {
        static M: Method = Method::new("getOnBackInvokedDispatcher");
        env.call::<Activity, _, _>(self, &M, ())
    }

    /// `public final android.app.Application getApplication()`.
    pub fn get_application<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, Application>>, Error<'l>> {
        static M: Method = Method::new("getApplication");
        env.call::<Activity, _, _>(self, &M, ())
    }

    /// `public android.view.Window getWindow()`.
    pub fn get_window<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, Window>>, Error<'l>> {
        static M: Method = Method::new("getWindow");
        env.call::<Activity, _, _>(self, &M, ())
    }

    /// `public void requestFullscreenMode(int request, @Nullable
    /// android.os.OutcomeReceiver<Void, Throwable> approvalCallback)`.
    pub fn request_fullscreen_mode<'l>(
        &self,
        env: &mut Env<'l>,
        request: i32,
        approval_callback: Option<&OutcomeReceiver<Void, Throwable>>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("requestFullscreenMode");
        env.call::<Activity, _, _>(self, &M, (request, approval_callback))
    }

    /// `public final void requestPermissions(@NonNull String[] permissions, int requestCode)`:
    /// Android asks the user in a dialog of its own; its answer goes to the activity's
    /// `onRequestPermissionsResult`, which `NativeActivity` leaves as it is: read
    /// `checkSelfPermission` after.
    pub fn request_permissions<'l>(
        &self,
        env: &mut Env<'l>,
        permissions: &[&JString],
        request_code: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("requestPermissions");
        let permissions = ObjectArray::<JString>::of(env, permissions)?;
        env.call::<Activity, _, _>(self, &M, (&permissions, request_code))
    }

    /// `public boolean shouldShowRequestPermissionRationale(@NonNull String permission)`:
    /// `Activity`'s own, beside `Context`'s of 37, behind a flag there (an override below the level
    /// of the method it overrides is emitted on its class, with its own level).
    pub fn should_show_request_permission_rationale<'l>(
        &self,
        env: &mut Env<'l>,
        permission: &JString,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("shouldShowRequestPermissionRationale");
        env.call::<Activity, _, _>(self, &M, (permission,))
    }

    /// [`Activity::request_fullscreen_mode`] with its answer as a future: the first answer its
    /// callback is given, which then closes itself.
    pub fn request_fullscreen_mode_async<'l>(
        &self,
        env: &mut Env<'l>,
        request: i32,
    ) -> Result<Answer<Outcome<Void, Throwable>>, Error<'l>> {
        let (answerer, answer) = oxidroid_jni::answer();
        let callback = OutcomeReceiverRust::new(env, Once::new(answerer))?;
        self.request_fullscreen_mode(env, request, Some(&callback))?;
        Ok(answer)
    }
}
