//! `android.content.ClipData.Item`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::java::lang::CharSequence;

/// `public static class android.content.ClipData.Item`: one item of a clip: text, an intent or a
/// URI.
#[repr(transparent)]
pub struct ClipDataItem(Object);

// SAFETY: generated from `android/content/ClipData$Item.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for ClipDataItem {
    const NAME: &'static str = "android/content/ClipData$Item";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ClipDataItem::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ClipDataItem> for ClipDataItem {}

impl Deref for ClipDataItem {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ClipDataItem {
    /// `public CharSequence getText()`.
    pub fn get_text<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, CharSequence>>, Error<'l>> {
        static M: Method = Method::new("getText");
        env.call::<ClipDataItem, _, _>(self, &M, ())
    }
}
