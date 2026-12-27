//! `android.view.SurfaceControl`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

use crate::android::os::Parcelable;

/// `public final class android.view.SurfaceControl`: a surface of the app's in the tree of all that
/// Android shows.
#[repr(transparent)]
pub struct SurfaceControl(Object);

// SAFETY: generated from `android/view/SurfaceControl.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for SurfaceControl {
    const NAME: &'static str = "android/view/SurfaceControl";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(SurfaceControl::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<SurfaceControl> for SurfaceControl {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for SurfaceControl {}

impl Deref for SurfaceControl {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl SurfaceControl {
    /// This `SurfaceControl` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public void release()`.
    pub fn release<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("release");
        env.call::<SurfaceControl, _, _>(self, &M, ())
    }
}
