//! `android.view.AttachedSurfaceControl`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::view::{SurfaceControl, SurfaceControlTransaction};

/// `public interface android.view.AttachedSurfaceControl`.
#[repr(transparent)]
pub struct AttachedSurfaceControl(Object);

// SAFETY: generated from `android/view/AttachedSurfaceControl.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for AttachedSurfaceControl {
    const NAME: &'static str = "android/view/AttachedSurfaceControl";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(AttachedSurfaceControl::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<AttachedSurfaceControl> for AttachedSurfaceControl {}

impl Deref for AttachedSurfaceControl {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl AttachedSurfaceControl {
    /// `@Nullable android.view.SurfaceControl.Transaction buildReparentTransaction(@NonNull
    /// android.view.SurfaceControl child)`: a change that hangs `child` under the window, to be
    /// added to and applied; none while the window has no surface.
    pub fn build_reparent_transaction<'l>(
        &self,
        env: &mut Env<'l>,
        child: &SurfaceControl,
    ) -> Result<Option<Local<'l, SurfaceControlTransaction>>, Error<'l>> {
        static M: Method = Method::new("buildReparentTransaction");
        env.call::<AttachedSurfaceControl, _, _>(self, &M, (child,))
    }
}
