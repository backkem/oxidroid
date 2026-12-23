//! `android.os.Looper`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

/// `public final class android.os.Looper`: a thread's loop of messages; the main thread's runs
/// Android's callbacks. Final: Rust cannot extend it.
#[repr(transparent)]
pub struct Looper(Object);

// SAFETY: generated from `android/os/Looper.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Looper {
    const NAME: &'static str = "android/os/Looper";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Looper::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Looper> for Looper {}

impl Deref for Looper {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Looper {
    /// `public static android.os.Looper getMainLooper()`.
    pub fn get_main_looper<'l>(env: &mut Env<'l>) -> Result<Option<Local<'l, Looper>>, Error<'l>> {
        static M: Method = Method::new("getMainLooper");
        env.call_static::<Looper, _, _>(&M, ())
    }

    /// `public static @Nullable android.os.Looper myLooper()`: this thread's, or null.
    pub fn my_looper<'l>(env: &mut Env<'l>) -> Result<Option<Local<'l, Looper>>, Error<'l>> {
        static M: Method = Method::new("myLooper");
        env.call_static::<Looper, _, _>(&M, ())
    }

    /// `public static void prepare()`: a looper for this thread. A second on one thread throws.
    pub fn prepare<'l>(env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("prepare");
        env.call_static::<Looper, _, _>(&M, ())
    }

    /// `public boolean isCurrentThread()`.
    pub fn is_current_thread<'l>(&self, env: &mut Env<'l>) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("isCurrentThread");
        env.call::<Looper, _, _>(self, &M, ())
    }

    /// `public void quitSafely()`.
    pub fn quit_safely<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("quitSafely");
        env.call::<Looper, _, _>(self, &M, ())
    }
}
