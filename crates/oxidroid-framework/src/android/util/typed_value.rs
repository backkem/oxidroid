//! `android.util.TypedValue`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

use crate::android::util::DisplayMetrics;

/// `public class android.util.TypedValue`: a size with its unit, turned into pixels.
#[repr(transparent)]
pub struct TypedValue(Object);

// SAFETY: generated from `android/util/TypedValue.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for TypedValue {
    const NAME: &'static str = "android/util/TypedValue";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(TypedValue::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<TypedValue> for TypedValue {}

impl Deref for TypedValue {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl TypedValue {
    /// `public static final int COMPLEX_UNIT_DIP = 1`.
    pub const COMPLEX_UNIT_DIP: i32 = 1;
    /// `public static final int COMPLEX_UNIT_SP = 2`.
    pub const COMPLEX_UNIT_SP: i32 = 2;

    /// `public static float applyDimension(int unit, float value, android.util.DisplayMetrics
    /// metrics)`: letters in `COMPLEX_UNIT_SP` grow with the user's setting, large ones by less
    /// than small ones since Android 14.
    pub fn apply_dimension<'l>(
        env: &mut Env<'l>,
        unit: i32,
        value: f32,
        metrics: Option<&DisplayMetrics>,
    ) -> Result<f32, Error<'l>> {
        static M: Method = Method::new("applyDimension");
        env.call_static::<TypedValue, _, _>(&M, (unit, value, metrics))
    }
}
