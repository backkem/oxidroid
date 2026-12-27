//! `android.view.ViewConfiguration`, and `android.view.ViewParent` (a type identity only).

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

/// `public class android.view.ViewConfiguration`: what Android takes a touch for.
#[repr(transparent)]
pub struct ViewConfiguration(Object);

// SAFETY: generated from `android/view/ViewConfiguration.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for ViewConfiguration {
    const NAME: &'static str = "android/view/ViewConfiguration";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ViewConfiguration::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ViewConfiguration> for ViewConfiguration {}

impl Deref for ViewConfiguration {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl ViewConfiguration {
    /// `public static int getLongPressTimeout()`: in ms, as the user has it set.
    pub fn get_long_press_timeout<'l>(env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getLongPressTimeout");
        env.call_static::<ViewConfiguration, _, _>(&M, ())
    }
}

/// `public interface android.view.ViewParent`: what a view lies in: a `ViewGroup`, or the window's
/// own root.
#[repr(transparent)]
pub struct ViewParent(Object);

// SAFETY: generated from `android/view/ViewParent.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for ViewParent {
    const NAME: &'static str = "android/view/ViewParent";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ViewParent::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<ViewParent> for ViewParent {}

impl Deref for ViewParent {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}
