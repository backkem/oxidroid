//! `android.os.Binder`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, Local, Object};

use crate::android::os::IBinder;

/// `public class android.os.Binder`: the simplest `IBinder`: what a service gives a client that
/// needs nothing of it but the binding.
#[repr(transparent)]
pub struct Binder(Object);

// SAFETY: generated from `android/os/Binder.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Binder {
    const NAME: &'static str = "android/os/Binder";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Binder::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself and its interface `IBinder`.
unsafe impl Is<Binder> for Binder {}
// SAFETY: as above.
unsafe impl Is<IBinder> for Binder {}

impl Deref for Binder {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Binder {
    /// This `Binder` as the interface `android.os.IBinder` it implements.
    pub fn as_i_binder(&self) -> &IBinder {
        oxidroid_jni::up(self)
    }

    /// `public Binder()`.
    pub fn new<'l>(env: &mut Env<'l>) -> Result<Local<'l, Binder>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<Binder, _>(&M, ())
    }
}
