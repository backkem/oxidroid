//! `android.view.SurfaceControl.Transaction`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, Local, Method, Object};

use crate::android::os::Parcelable;
use crate::android::view::SurfaceControl;

/// `public static class android.view.SurfaceControl.Transaction`: changes to surfaces, made on the
/// screen together by `apply`.
#[repr(transparent)]
pub struct SurfaceControlTransaction(Object);

// SAFETY: generated from `android/view/SurfaceControl$Transaction.class`: `#[repr(transparent)]`
// over `Object`, its superclass; its own cell.
unsafe impl Class for SurfaceControlTransaction {
    const NAME: &'static str = "android/view/SurfaceControl$Transaction";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(SurfaceControlTransaction::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `Parcelable` (`Closeable` has no bindings).
unsafe impl Is<SurfaceControlTransaction> for SurfaceControlTransaction {}
// SAFETY: as above.
unsafe impl Is<Parcelable> for SurfaceControlTransaction {}

impl Deref for SurfaceControlTransaction {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl SurfaceControlTransaction {
    /// This `SurfaceControlTransaction` as the interface `android.os.Parcelable` it implements.
    pub fn as_parcelable(&self) -> &Parcelable {
        oxidroid_jni::up(self)
    }

    /// `public SurfaceControl.Transaction()`.
    pub fn new<'l>(env: &mut Env<'l>) -> Result<Local<'l, SurfaceControlTransaction>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<SurfaceControlTransaction, _>(&M, ())
    }

    /// `public @NonNull android.view.SurfaceControl.Transaction setBufferSize(@NonNull
    /// android.view.SurfaceControl sc, @IntRange(from=0) int w, @IntRange(from=0) int h)`.
    pub fn set_buffer_size<'l>(
        &self,
        env: &mut Env<'l>,
        sc: &SurfaceControl,
        w: i32,
        h: i32,
    ) -> Result<Local<'l, SurfaceControlTransaction>, Error<'l>> {
        static M: Method = Method::new("setBufferSize");
        env.call::<SurfaceControlTransaction, _, _>(self, &M, (sc, w, h))
    }

    /// `public @NonNull android.view.SurfaceControl.Transaction setPosition(@NonNull
    /// android.view.SurfaceControl sc, float x, float y)`.
    pub fn set_position<'l>(
        &self,
        env: &mut Env<'l>,
        sc: &SurfaceControl,
        x: f32,
        y: f32,
    ) -> Result<Local<'l, SurfaceControlTransaction>, Error<'l>> {
        static M: Method = Method::new("setPosition");
        env.call::<SurfaceControlTransaction, _, _>(self, &M, (sc, x, y))
    }

    /// `public @NonNull android.view.SurfaceControl.Transaction setLayer(@NonNull
    /// android.view.SurfaceControl sc, @IntRange(from=java.lang.Integer.MIN_VALUE,
    /// to=java.lang.Integer.MAX_VALUE) int z)`.
    pub fn set_layer<'l>(
        &self,
        env: &mut Env<'l>,
        sc: &SurfaceControl,
        z: i32,
    ) -> Result<Local<'l, SurfaceControlTransaction>, Error<'l>> {
        static M: Method = Method::new("setLayer");
        env.call::<SurfaceControlTransaction, _, _>(self, &M, (sc, z))
    }

    /// `public @NonNull android.view.SurfaceControl.Transaction setVisibility(@NonNull
    /// android.view.SurfaceControl sc, boolean visible)`.
    pub fn set_visibility<'l>(
        &self,
        env: &mut Env<'l>,
        sc: &SurfaceControl,
        visible: bool,
    ) -> Result<Local<'l, SurfaceControlTransaction>, Error<'l>> {
        static M: Method = Method::new("setVisibility");
        env.call::<SurfaceControlTransaction, _, _>(self, &M, (sc, visible))
    }

    /// `public @NonNull android.view.SurfaceControl.Transaction reparent(@NonNull
    /// android.view.SurfaceControl sc, @Nullable android.view.SurfaceControl newParent)`.
    pub fn reparent<'l>(
        &self,
        env: &mut Env<'l>,
        sc: &SurfaceControl,
        new_parent: Option<&SurfaceControl>,
    ) -> Result<Local<'l, SurfaceControlTransaction>, Error<'l>> {
        static M: Method = Method::new("reparent");
        env.call::<SurfaceControlTransaction, _, _>(self, &M, (sc, new_parent))
    }

    /// `public void apply()`.
    pub fn apply<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("apply");
        env.call::<SurfaceControlTransaction, _, _>(self, &M, ())
    }
}
