//! `android.view.View`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, Local, Method, Object};

use crate::android::content::Context;
use crate::android::view::{
    ActionMode, ActionModeCallback, ViewGroupLayoutParams, ViewOnApplyWindowInsetsListener,
    ViewParent, WindowInsets,
};
use crate::java::lang::{CharSequence, Runnable};

/// `public class android.view.View`: a rectangle of the window that draws and is told of input;
/// here only for what is asked of the decor view.
#[repr(transparent)]
pub struct View(Object);

// SAFETY: generated from `android/view/View.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for View {
    const NAME: &'static str = "android/view/View";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(View::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<View> for View {}

impl Deref for View {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl View {
    /// `public static final int IMPORTANT_FOR_AUTOFILL_NO = 2`.
    pub const IMPORTANT_FOR_AUTOFILL_NO: i32 = 2;

    /// `public android.view.WindowInsets getRootWindowInsets()`.
    pub fn get_root_window_insets<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, WindowInsets>>, Error<'l>> {
        static M: Method = Method::new("getRootWindowInsets");
        env.call::<View, _, _>(self, &M, ())
    }

    /// `public void setOnApplyWindowInsetsListener(android.view.View.OnApplyWindowInsetsListener
    /// listener)`.
    pub fn set_on_apply_window_insets_listener<'l>(
        &self,
        env: &mut Env<'l>,
        listener: Option<&ViewOnApplyWindowInsetsListener>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setOnApplyWindowInsetsListener");
        env.call::<View, _, _>(self, &M, (listener,))
    }

    /// `public android.view.WindowInsets onApplyWindowInsets(android.view.WindowInsets insets)`.
    pub fn on_apply_window_insets<'l>(
        &self,
        env: &mut Env<'l>,
        insets: Option<&WindowInsets>,
    ) -> Result<Option<Local<'l, WindowInsets>>, Error<'l>> {
        static M: Method = Method::new("onApplyWindowInsets");
        env.call::<View, _, _>(self, &M, (insets,))
    }

    /// `public void requestApplyInsets()`.
    pub fn request_apply_insets<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("requestApplyInsets");
        env.call::<View, _, _>(self, &M, ())
    }

    /// `public boolean performHapticFeedback(int feedbackConstant)`: a tick under the finger, when
    /// the system's setting is on; needs no permission.
    pub fn perform_haptic_feedback<'l>(
        &self,
        env: &mut Env<'l>,
        feedback_constant: i32,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("performHapticFeedback");
        env.call::<View, _, _>(self, &M, (feedback_constant,))
    }

    /// `public final void requestUnbufferedDispatch(int source)`: asked of the decor view with a
    /// class of `InputDevice`: events of it come as they are made, not gathered for the next frame.
    pub fn request_unbuffered_dispatch<'l>(
        &self,
        env: &mut Env<'l>,
        source: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("requestUnbufferedDispatch");
        env.call::<View, _, _>(self, &M, (source,))
    }

    /// `public void setKeepScreenOn(boolean keepScreenOn)`: while the view is in sight, the screen
    /// does not go dark by itself.
    pub fn set_keep_screen_on<'l>(
        &self,
        env: &mut Env<'l>,
        keep_screen_on: bool,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setKeepScreenOn");
        env.call::<View, _, _>(self, &M, (keep_screen_on,))
    }

    /// `public final boolean requestFocus()`.
    pub fn request_focus<'l>(&self, env: &mut Env<'l>) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("requestFocus");
        env.call::<View, _, _>(self, &M, ())
    }

    /// `public final android.view.ViewParent getParent()`.
    pub fn get_parent<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, ViewParent>>, Error<'l>> {
        static M: Method = Method::new("getParent");
        env.call::<View, _, _>(self, &M, ())
    }

    /// `public void setX(float x)`.
    pub fn set_x<'l>(&self, env: &mut Env<'l>, x: f32) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setX");
        env.call::<View, _, _>(self, &M, (x,))
    }

    /// `public void setY(float y)`.
    pub fn set_y<'l>(&self, env: &mut Env<'l>, y: f32) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setY");
        env.call::<View, _, _>(self, &M, (y,))
    }

    /// `public void setContentDescription(CharSequence contentDescription)`: what a reader for
    /// those who cannot see says of it.
    pub fn set_content_description<'l>(
        &self,
        env: &mut Env<'l>,
        content_description: Option<&CharSequence>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setContentDescription");
        env.call::<View, _, _>(self, &M, (content_description,))
    }

    /// `public void setSaveEnabled(boolean enabled)`: whether what stands in it is kept with the
    /// activity's state.
    pub fn set_save_enabled<'l>(&self, env: &mut Env<'l>, enabled: bool) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setSaveEnabled");
        env.call::<View, _, _>(self, &M, (enabled,))
    }

    /// `public void setImportantForAutofill(int mode)`.
    pub fn set_important_for_autofill<'l>(
        &self,
        env: &mut Env<'l>,
        mode: i32,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setImportantForAutofill");
        env.call::<View, _, _>(self, &M, (mode,))
    }

    /// `public boolean post(Runnable action)`: has it run on the main thread, after what is being
    /// done there.
    pub fn post<'l>(
        &self,
        env: &mut Env<'l>,
        action: Option<&Runnable>,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("post");
        env.call::<View, _, _>(self, &M, (action,))
    }

    /// `public boolean postDelayed(Runnable action, long delayMillis)`.
    pub fn post_delayed<'l>(
        &self,
        env: &mut Env<'l>,
        action: Option<&Runnable>,
        delay_millis: i64,
    ) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("postDelayed");
        env.call::<View, _, _>(self, &M, (action, delay_millis))
    }

    /// `public View(android.content.Context context)`: one that draws nothing: a place in the
    /// window for what is put beside it.
    pub fn new<'l>(
        env: &mut Env<'l>,
        context: Option<&Context>,
    ) -> Result<Local<'l, View>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<View, _>(&M, (context,))
    }

    /// `public android.view.ViewGroup.LayoutParams getLayoutParams()`: of the kind that what it
    /// lies in has, which looks for no other: to be changed, and set again.
    pub fn get_layout_params<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, ViewGroupLayoutParams>>, Error<'l>> {
        static M: Method = Method::new("getLayoutParams");
        env.call::<View, _, _>(self, &M, ())
    }

    /// `public void setLayoutParams(android.view.ViewGroup.LayoutParams params)`.
    pub fn set_layout_params<'l>(
        &self,
        env: &mut Env<'l>,
        params: Option<&ViewGroupLayoutParams>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setLayoutParams");
        env.call::<View, _, _>(self, &M, (params,))
    }

    /// `public android.view.ActionMode startActionMode(android.view.ActionMode.Callback callback,
    /// int type)`: with `ActionMode.TYPE_FLOATING`, the bubble of Android's own beside this view,
    /// which it follows. None if the callback wants none.
    pub fn start_action_mode<'l>(
        &self,
        env: &mut Env<'l>,
        callback: Option<&ActionModeCallback>,
        type_: i32,
    ) -> Result<Option<Local<'l, ActionMode>>, Error<'l>> {
        static M: Method = Method::new("startActionMode");
        env.call::<View, _, _>(self, &M, (callback, type_))
    }
}
