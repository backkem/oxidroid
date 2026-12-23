//! `android.content.res.Configuration`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Field, Is, Object};

use crate::android::os::Parcelable;

/// `public final class android.content.res.Configuration`: what the device is set to: here whether
/// it is in its dark mode.
#[repr(transparent)]
pub struct Configuration(Object);

// SAFETY: generated from `android/content/res/Configuration.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for Configuration {
    const NAME: &'static str = "android/content/res/Configuration";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Configuration::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable` (`Comparable` has no
// bindings).
unsafe impl Is<Configuration> for Configuration {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for Configuration {}

impl Deref for Configuration {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Configuration {
    /// `public static final int UI_MODE_NIGHT_MASK = 48`.
    pub const UI_MODE_NIGHT_MASK: i32 = 48;
    /// `public static final int UI_MODE_NIGHT_YES = 32`.
    pub const UI_MODE_NIGHT_YES: i32 = 32;

    /// This `Configuration` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public int uiMode`.
    pub fn ui_mode_field<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static F: Field = Field::new("uiMode");
        env.get_field::<Configuration, _>(self, &F)
    }

    /// Sets `public int uiMode`.
    pub fn set_ui_mode_field<'l>(&self, env: &mut Env<'l>, value: i32) -> Result<(), Error<'l>> {
        static F: Field = Field::new("uiMode");
        env.set_field::<Configuration, _>(self, &F, value)
    }
}
