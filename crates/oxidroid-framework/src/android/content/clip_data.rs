//! `android.content.ClipData`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::content::ClipDataItem;
use crate::android::os::Parcelable;
use crate::java::lang::CharSequence;

/// `public class android.content.ClipData`: what the clipboard holds: a label and items.
#[repr(transparent)]
pub struct ClipData(Object);

// SAFETY: generated from `android/content/ClipData.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for ClipData {
    const NAME: &'static str = "android/content/ClipData";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ClipData::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<ClipData> for ClipData {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for ClipData {}

impl Deref for ClipData {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ClipData {
    /// This `ClipData` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public static android.content.ClipData newPlainText(CharSequence label, CharSequence
    /// text)`.
    pub fn new_plain_text<'l>(
        env: &mut Env<'l>,
        label: Option<&CharSequence>,
        text: Option<&CharSequence>,
    ) -> Result<Option<Local<'l, ClipData>>, Error<'l>> {
        static M: Method = Method::new("newPlainText");
        env.call_static::<ClipData, _, _>(&M, (label, text))
    }

    /// `public int getItemCount()`.
    pub fn get_item_count<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getItemCount");
        env.call::<ClipData, _, _>(self, &M, ())
    }

    /// `public android.content.ClipData.Item getItemAt(int index)`.
    pub fn get_item_at<'l>(
        &self,
        env: &mut Env<'l>,
        index: i32,
    ) -> Result<Option<Local<'l, ClipDataItem>>, Error<'l>> {
        static M: Method = Method::new("getItemAt");
        env.call::<ClipData, _, _>(self, &M, (index,))
    }
}
