//! `android.content.Intent`.

use core::ops::Deref;

use oxidroid_jni::{
    ByteArray, Class, ClassCell, Constructor, Env, Error, Is, JClass, JString, Local, Method,
    Object,
};

use crate::android::content::{ComponentName, Context};
use crate::android::net::Uri;
use crate::android::os::Parcelable;
use crate::java::lang::CharSequence;

/// `public class android.content.Intent`: what is asked of another component (an activity, a
/// service): its class, or an action on a URI.
#[repr(transparent)]
pub struct Intent(Object);

// SAFETY: generated from `android/content/Intent.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Intent {
    const NAME: &'static str = "android/content/Intent";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Intent::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable` (`Cloneable` has no bindings).
unsafe impl Is<Intent> for Intent {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for Intent {}

impl Deref for Intent {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Intent {
    /// `public static final String ACTION_VIEW = "android.intent.action.VIEW"`.
    pub const ACTION_VIEW: &'static str = "android.intent.action.VIEW";
    /// `public static final int FLAG_ACTIVITY_NEW_TASK = 268435456`.
    pub const FLAG_ACTIVITY_NEW_TASK: i32 = 268435456;
    /// `public static final int FLAG_ACTIVITY_CLEAR_TASK = 32768`.
    pub const FLAG_ACTIVITY_CLEAR_TASK: i32 = 32768;
    /// `public static final int FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY = 1048576`.
    pub const FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY: i32 = 1048576;
    /// `public static final String ACTION_OPEN_DOCUMENT = "android.intent.action.OPEN_DOCUMENT"`.
    pub const ACTION_OPEN_DOCUMENT: &'static str = "android.intent.action.OPEN_DOCUMENT";
    /// `public static final String CATEGORY_OPENABLE = "android.intent.category.OPENABLE"`.
    pub const CATEGORY_OPENABLE: &'static str = "android.intent.category.OPENABLE";
    /// `public static final String EXTRA_STREAM = "android.intent.extra.STREAM"`.
    pub const EXTRA_STREAM: &'static str = "android.intent.extra.STREAM";
    /// `public static final String ACTION_SEND = "android.intent.action.SEND"`.
    pub const ACTION_SEND: &'static str = "android.intent.action.SEND";
    /// `public static final String EXTRA_TEXT = "android.intent.extra.TEXT"`.
    pub const EXTRA_TEXT: &'static str = "android.intent.extra.TEXT";

    /// This `Intent` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public Intent(android.content.Context packageContext, Class<?> cls)`.
    pub fn new_context_class<'l>(
        env: &mut Env<'l>,
        package_context: Option<&Context>,
        cls: Option<&JClass>,
    ) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<Intent, _>(&M, (package_context, cls))
    }

    /// `public Intent(String action, android.net.Uri uri)`.
    pub fn new_string_uri<'l>(
        env: &mut Env<'l>,
        action: Option<&JString>,
        uri: Option<&Uri>,
    ) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<Intent, _>(&M, (action, uri))
    }

    /// `public @NonNull android.content.Intent addFlags(int flags)`.
    pub fn add_flags<'l>(
        &self,
        env: &mut Env<'l>,
        flags: i32,
    ) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Method = Method::new("addFlags");
        env.call::<Intent, _, _>(self, &M, (flags,))
    }

    /// `public @NonNull android.content.Intent setAction(@Nullable String action)`.
    pub fn set_action<'l>(
        &self,
        env: &mut Env<'l>,
        action: Option<&JString>,
    ) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Method = Method::new("setAction");
        env.call::<Intent, _, _>(self, &M, (action,))
    }

    /// `public @Nullable String getAction()`: what was asked, or null.
    pub fn get_action<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getAction");
        env.call::<Intent, _, _>(self, &M, ())
    }

    /// `public @NonNull android.content.Intent setPackage(@Nullable String packageName)`: delivered
    /// to that package only: an explicit broadcast, which reaches a receiver declared in a
    /// manifest.
    pub fn set_package<'l>(
        &self,
        env: &mut Env<'l>,
        package_name: Option<&JString>,
    ) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Method = Method::new("setPackage");
        env.call::<Intent, _, _>(self, &M, (package_name,))
    }

    /// `public @NonNull android.content.Intent putExtra(String name, @Nullable String value)`.
    pub fn put_extra_string_string<'l>(
        &self,
        env: &mut Env<'l>,
        name: Option<&JString>,
        value: Option<&JString>,
    ) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Method = Method::new("putExtra");
        env.call::<Intent, _, _>(self, &M, (name, value))
    }

    /// `public @NonNull android.content.Intent putExtra(String name, @Nullable byte[] value)`.
    pub fn put_extra_string_bytes<'l>(
        &self,
        env: &mut Env<'l>,
        name: Option<&JString>,
        value: Option<&ByteArray>,
    ) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Method = Method::new("putExtra");
        env.call::<Intent, _, _>(self, &M, (name, value))
    }

    /// `public @Nullable String getStringExtra(String name)`.
    pub fn get_string_extra<'l>(
        &self,
        env: &mut Env<'l>,
        name: Option<&JString>,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getStringExtra");
        env.call::<Intent, _, _>(self, &M, (name,))
    }

    /// `public @Nullable byte[] getByteArrayExtra(String name)`.
    pub fn get_byte_array_extra<'l>(
        &self,
        env: &mut Env<'l>,
        name: Option<&JString>,
    ) -> Result<Option<Local<'l, ByteArray>>, Error<'l>> {
        static M: Method = Method::new("getByteArrayExtra");
        env.call::<Intent, _, _>(self, &M, (name,))
    }

    /// `public @NonNull android.content.Intent setClassName(@NonNull String packageName, @NonNull
    /// String className)`: names the component by its package and class: another app's, or an
    /// activity alias of this one's.
    pub fn set_class_name<'l>(
        &self,
        env: &mut Env<'l>,
        package_name: &JString,
        class_name: &JString,
    ) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Method = Method::new("setClassName");
        env.call::<Intent, _, _>(self, &M, (package_name, class_name))
    }

    /// `public @Nullable android.content.ComponentName getComponent()`.
    pub fn get_component<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, ComponentName>>, Error<'l>> {
        static M: Method = Method::new("getComponent");
        env.call::<Intent, _, _>(self, &M, ())
    }

    /// `public Intent()`: an intent of nothing: what a pending intent that only proves who made it
    /// holds.
    pub fn new<'l>(env: &mut Env<'l>) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<Intent, _>(&M, ())
    }

    /// `public int getFlags()`.
    pub fn get_flags<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getFlags");
        env.call::<Intent, _, _>(self, &M, ())
    }

    /// `public @Nullable android.net.Uri getData()`: what it is about, or null.
    pub fn get_data<'l>(&self, env: &mut Env<'l>) -> Result<Option<Local<'l, Uri>>, Error<'l>> {
        static M: Method = Method::new("getData");
        env.call::<Intent, _, _>(self, &M, ())
    }

    /// `public @NonNull android.content.Intent addCategory(String category)`.
    pub fn add_category<'l>(
        &self,
        env: &mut Env<'l>,
        category: Option<&JString>,
    ) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Method = Method::new("addCategory");
        env.call::<Intent, _, _>(self, &M, (category,))
    }

    /// `public @NonNull android.content.Intent setType(@Nullable String type)`.
    pub fn set_type<'l>(
        &self,
        env: &mut Env<'l>,
        type_: Option<&JString>,
    ) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Method = Method::new("setType");
        env.call::<Intent, _, _>(self, &M, (type_,))
    }

    /// `public @NonNull android.content.Intent putExtra(String name, @Nullable
    /// android.os.Parcelable value)`.
    pub fn put_extra<'l>(
        &self,
        env: &mut Env<'l>,
        name: Option<&JString>,
        value: Option<&Parcelable>,
    ) -> Result<Local<'l, Intent>, Error<'l>> {
        static M: Method = Method::new("putExtra");
        env.call::<Intent, _, _>(self, &M, (name, value))
    }

    /// `public @Nullable <T> T getParcelableExtra(@Nullable String name, @NonNull Class<T> clazz)`.
    /// `T`'s class is given by Rust's type; what Java returns is checked to be a `T`.
    pub fn get_parcelable_extra<'l, T: Class>(
        &self,
        env: &mut Env<'l>,
        name: Option<&JString>,
    ) -> Result<Option<Local<'l, T>>, Error<'l>> {
        static M: Method = Method::new("getParcelableExtra");
        let clazz = env.class_object::<T>()?;
        let clazz: Option<Local<'l, Object>> =
            env.call::<Intent, _, _>(self, &M, (name, &*clazz))?;
        env.checked::<T, Object>(clazz, "android.content.Intent.getParcelableExtra")
    }

    /// `public static android.content.Intent createChooser(android.content.Intent target,
    /// CharSequence title)`: the share sheet for `target`, an activity's intent of its own.
    pub fn create_chooser<'l>(
        env: &mut Env<'l>,
        target: Option<&Intent>,
        title: Option<&CharSequence>,
    ) -> Result<Option<Local<'l, Intent>>, Error<'l>> {
        static M: Method = Method::new("createChooser");
        env.call_static::<Intent, _, _>(&M, (target, title))
    }
}
