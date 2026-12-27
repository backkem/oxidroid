//! `android.view.Surface`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, Local, Method, Object};

use crate::android::os::Parcelable;
use crate::android::view::SurfaceControl;

/// `public class android.view.Surface`: what is drawn into to be seen on a `SurfaceControl`.
#[repr(transparent)]
pub struct Surface(Object);

// SAFETY: generated from `android/view/Surface.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Surface {
    const NAME: &'static str = "android/view/Surface";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Surface::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable`.
unsafe impl Is<Surface> for Surface {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for Surface {}

impl Deref for Surface {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Surface {
    /// This `Surface` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public Surface(@NonNull android.view.SurfaceControl from)`.
    pub fn new<'l>(
        env: &mut Env<'l>,
        from: &SurfaceControl,
    ) -> Result<Local<'l, Surface>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<Surface, _>(&M, (from,))
    }

    /// `public void release()`.
    pub fn release<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("release");
        env.call::<Surface, _, _>(self, &M, ())
    }
}
