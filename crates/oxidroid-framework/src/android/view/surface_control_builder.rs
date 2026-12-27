//! `android.view.SurfaceControl.Builder`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, JString, Local, Method, Object};

use crate::android::view::SurfaceControl;

/// `public static class android.view.SurfaceControl.Builder`.
#[repr(transparent)]
pub struct SurfaceControlBuilder(Object);

// SAFETY: generated from `android/view/SurfaceControl$Builder.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for SurfaceControlBuilder {
    const NAME: &'static str = "android/view/SurfaceControl$Builder";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(SurfaceControlBuilder::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<SurfaceControlBuilder> for SurfaceControlBuilder {}

impl Deref for SurfaceControlBuilder {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl SurfaceControlBuilder {
    /// `public SurfaceControl.Builder()`.
    pub fn new<'l>(env: &mut Env<'l>) -> Result<Local<'l, SurfaceControlBuilder>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<SurfaceControlBuilder, _>(&M, ())
    }

    /// `public @NonNull android.view.SurfaceControl.Builder setName(@NonNull String name)`.
    pub fn set_name<'l>(
        &self,
        env: &mut Env<'l>,
        name: &JString,
    ) -> Result<Local<'l, SurfaceControlBuilder>, Error<'l>> {
        static M: Method = Method::new("setName");
        env.call::<SurfaceControlBuilder, _, _>(self, &M, (name,))
    }

    /// `public @NonNull android.view.SurfaceControl.Builder setBufferSize(@IntRange(from=0) int
    /// width, @IntRange(from=0) int height)`.
    pub fn set_buffer_size<'l>(
        &self,
        env: &mut Env<'l>,
        width: i32,
        height: i32,
    ) -> Result<Local<'l, SurfaceControlBuilder>, Error<'l>> {
        static M: Method = Method::new("setBufferSize");
        env.call::<SurfaceControlBuilder, _, _>(self, &M, (width, height))
    }

    /// `public @NonNull android.view.SurfaceControl.Builder setOpaque(boolean opaque)`.
    pub fn set_opaque<'l>(
        &self,
        env: &mut Env<'l>,
        opaque: bool,
    ) -> Result<Local<'l, SurfaceControlBuilder>, Error<'l>> {
        static M: Method = Method::new("setOpaque");
        env.call::<SurfaceControlBuilder, _, _>(self, &M, (opaque,))
    }

    /// `public @NonNull android.view.SurfaceControl build()`.
    pub fn build<'l>(&self, env: &mut Env<'l>) -> Result<Local<'l, SurfaceControl>, Error<'l>> {
        static M: Method = Method::new("build");
        env.call::<SurfaceControlBuilder, _, _>(self, &M, ())
    }
}
