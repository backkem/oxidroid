//! `android.view.ViewGroup.LayoutParams`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Field, Is, Local, Object};

/// `public static class android.view.ViewGroup.LayoutParams`: how large a view is to be in the one
/// it lies in, in pixels.
#[repr(transparent)]
pub struct ViewGroupLayoutParams(Object);

// SAFETY: generated from `android/view/ViewGroup$LayoutParams.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for ViewGroupLayoutParams {
    const NAME: &'static str = "android/view/ViewGroup$LayoutParams";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ViewGroupLayoutParams::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ViewGroupLayoutParams> for ViewGroupLayoutParams {}

impl Deref for ViewGroupLayoutParams {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ViewGroupLayoutParams {
    /// `public static final int MATCH_PARENT = -1`.
    pub const MATCH_PARENT: i32 = -1;

    /// `public ViewGroup.LayoutParams(int width, int height)`.
    pub fn new<'l>(
        env: &mut Env<'l>,
        width: i32,
        height: i32,
    ) -> Result<Local<'l, ViewGroupLayoutParams>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<ViewGroupLayoutParams, _>(&M, (width, height))
    }

    /// `public int width`.
    pub fn width_field<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static F: Field = Field::new("width");
        env.get_field::<ViewGroupLayoutParams, _>(self, &F)
    }

    /// Sets `public int width`.
    pub fn set_width_field<'l>(&self, env: &mut Env<'l>, value: i32) -> Result<(), Error<'l>> {
        static F: Field = Field::new("width");
        env.set_field::<ViewGroupLayoutParams, _>(self, &F, value)
    }

    /// `public int height`.
    pub fn height_field<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static F: Field = Field::new("height");
        env.get_field::<ViewGroupLayoutParams, _>(self, &F)
    }

    /// Sets `public int height`.
    pub fn set_height_field<'l>(&self, env: &mut Env<'l>, value: i32) -> Result<(), Error<'l>> {
        static F: Field = Field::new("height");
        env.set_field::<ViewGroupLayoutParams, _>(self, &F, value)
    }
}
