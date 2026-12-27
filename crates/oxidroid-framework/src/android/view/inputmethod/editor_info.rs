//! `android.view.inputmethod.EditorInfo`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is, Object};

use crate::android::os::Parcelable;
use crate::android::text::InputType;

/// `public class android.view.inputmethod.EditorInfo`: what a field tells a keyboard of itself;
/// constants only.
#[repr(transparent)]
pub struct EditorInfo(Object);

// SAFETY: generated from `android/view/inputmethod/EditorInfo.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for EditorInfo {
    const NAME: &'static str = "android/view/inputmethod/EditorInfo";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(EditorInfo::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interfaces `Parcelable` and `InputType`.
unsafe impl Is<EditorInfo> for EditorInfo {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for EditorInfo {}
// SAFETY: as above.
unsafe impl Is<InputType> for EditorInfo {}

impl Deref for EditorInfo {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl EditorInfo {
    /// `public static final int IME_ACTION_DONE = 6`.
    pub const IME_ACTION_DONE: i32 = 6;
    /// `public static final int IME_ACTION_GO = 2`.
    pub const IME_ACTION_GO: i32 = 2;
    /// `public static final int IME_ACTION_NEXT = 5`.
    pub const IME_ACTION_NEXT: i32 = 5;
    /// `public static final int IME_ACTION_NONE = 1`.
    pub const IME_ACTION_NONE: i32 = 1;
    /// `public static final int IME_ACTION_PREVIOUS = 7`.
    pub const IME_ACTION_PREVIOUS: i32 = 7;
    /// `public static final int IME_ACTION_SEARCH = 3`.
    pub const IME_ACTION_SEARCH: i32 = 3;
    /// `public static final int IME_ACTION_SEND = 4`.
    pub const IME_ACTION_SEND: i32 = 4;
    /// `public static final int IME_FLAG_NO_EXTRACT_UI = 268435456`.
    pub const IME_FLAG_NO_EXTRACT_UI: i32 = 268435456;
    /// `public static final int IME_FLAG_NO_FULLSCREEN = 33554432`.
    pub const IME_FLAG_NO_FULLSCREEN: i32 = 33554432;
    /// `public static final int IME_FLAG_NO_PERSONALIZED_LEARNING = 16777216`.
    pub const IME_FLAG_NO_PERSONALIZED_LEARNING: i32 = 16777216;

    /// This `EditorInfo` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// This `EditorInfo` as the interface `android.text.InputType` it implements.
    pub fn as_input_type(&self) -> &InputType {
        oxidroid_jni::up(self)
    }
}
