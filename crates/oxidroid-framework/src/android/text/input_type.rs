//! `android.text.InputType`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Is, Object};

/// `public interface android.text.InputType`: what is written in a field; constants only.
#[repr(transparent)]
pub struct InputType(Object);

// SAFETY: generated from `android/text/InputType.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for InputType {
    const NAME: &'static str = "android/text/InputType";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(InputType::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<InputType> for InputType {}

impl Deref for InputType {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl InputType {
    /// `public static final int TYPE_CLASS_TEXT = 1`.
    pub const TYPE_CLASS_TEXT: i32 = 1;
    /// `public static final int TYPE_CLASS_NUMBER = 2`.
    pub const TYPE_CLASS_NUMBER: i32 = 2;
    /// `public static final int TYPE_CLASS_PHONE = 3`.
    pub const TYPE_CLASS_PHONE: i32 = 3;
    /// `public static final int TYPE_NUMBER_FLAG_DECIMAL = 8192`.
    pub const TYPE_NUMBER_FLAG_DECIMAL: i32 = 8192;
    /// `public static final int TYPE_NUMBER_FLAG_SIGNED = 4096`.
    pub const TYPE_NUMBER_FLAG_SIGNED: i32 = 4096;
    /// `public static final int TYPE_NUMBER_VARIATION_PASSWORD = 16`.
    pub const TYPE_NUMBER_VARIATION_PASSWORD: i32 = 16;
    /// `public static final int TYPE_TEXT_FLAG_AUTO_CORRECT = 32768`.
    pub const TYPE_TEXT_FLAG_AUTO_CORRECT: i32 = 32768;
    /// `public static final int TYPE_TEXT_FLAG_CAP_SENTENCES = 16384`.
    pub const TYPE_TEXT_FLAG_CAP_SENTENCES: i32 = 16384;
    /// `public static final int TYPE_TEXT_FLAG_MULTI_LINE = 131072`.
    pub const TYPE_TEXT_FLAG_MULTI_LINE: i32 = 131072;
    /// `public static final int TYPE_TEXT_FLAG_NO_SUGGESTIONS = 524288`.
    pub const TYPE_TEXT_FLAG_NO_SUGGESTIONS: i32 = 524288;
    /// `public static final int TYPE_TEXT_VARIATION_EMAIL_ADDRESS = 32`.
    pub const TYPE_TEXT_VARIATION_EMAIL_ADDRESS: i32 = 32;
    /// `public static final int TYPE_TEXT_VARIATION_PASSWORD = 128`.
    pub const TYPE_TEXT_VARIATION_PASSWORD: i32 = 128;
    /// `public static final int TYPE_TEXT_VARIATION_URI = 16`.
    pub const TYPE_TEXT_VARIATION_URI: i32 = 16;
}
