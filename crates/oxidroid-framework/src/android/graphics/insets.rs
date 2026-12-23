//! `android.graphics.Insets`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Field, Is, Object};

use crate::android::os::Parcelable;

/// `public final class android.graphics.Insets`: four distances in pixels, from the window's left,
/// top, right and bottom edges.
#[repr(transparent)]
pub struct Insets(Object);

// SAFETY: generated from `android/graphics/Insets.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Insets {
    const NAME: &'static str = "android/graphics/Insets";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Insets::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<Insets> for Insets {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for Insets {}

impl Deref for Insets {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Insets {
    /// This `Insets` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public final int left`.
    pub fn left_field<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static F: Field = Field::new("left");
        env.get_field::<Insets, _>(self, &F)
    }

    /// `public final int top`.
    pub fn top_field<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static F: Field = Field::new("top");
        env.get_field::<Insets, _>(self, &F)
    }

    /// `public final int right`.
    pub fn right_field<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static F: Field = Field::new("right");
        env.get_field::<Insets, _>(self, &F)
    }

    /// `public final int bottom`.
    pub fn bottom_field<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static F: Field = Field::new("bottom");
        env.get_field::<Insets, _>(self, &F)
    }
}
