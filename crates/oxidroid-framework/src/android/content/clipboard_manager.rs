//! `android.content.ClipboardManager`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::content::ClipData;

/// `public class android.content.ClipboardManager`: what
/// `Context.getSystemService(CLIPBOARD_SERVICE)` gives. Android gives an app the clipboard only
/// while it is in front.
#[repr(transparent)]
pub struct ClipboardManager(Object);

// SAFETY: generated from `android/content/ClipboardManager.class`: `#[repr(transparent)]` over
// `Object`, its nearest bound superclass; its own cell.
unsafe impl Class for ClipboardManager {
    const NAME: &'static str = "android/content/ClipboardManager";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ClipboardManager::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ClipboardManager> for ClipboardManager {}

impl Deref for ClipboardManager {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ClipboardManager {
    /// `public boolean hasPrimaryClip()`.
    pub fn has_primary_clip<'l>(&self, env: &mut Env<'l>) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("hasPrimaryClip");
        env.call::<ClipboardManager, _, _>(self, &M, ())
    }

    /// `public @Nullable android.content.ClipData getPrimaryClip()`.
    pub fn get_primary_clip<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, ClipData>>, Error<'l>> {
        static M: Method = Method::new("getPrimaryClip");
        env.call::<ClipboardManager, _, _>(self, &M, ())
    }

    /// `public void setPrimaryClip(@NonNull android.content.ClipData clip)`.
    pub fn set_primary_clip<'l>(
        &self,
        env: &mut Env<'l>,
        clip: &ClipData,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setPrimaryClip");
        env.call::<ClipboardManager, _, _>(self, &M, (clip,))
    }

    /// `public void clearPrimaryClip()`.
    pub fn clear_primary_clip<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("clearPrimaryClip");
        env.call::<ClipboardManager, _, _>(self, &M, ())
    }
}
