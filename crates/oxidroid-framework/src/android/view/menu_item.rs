//! `android.view.MenuItem`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method, Object};

/// `public interface android.view.MenuItem`.
#[repr(transparent)]
pub struct MenuItem(Object);

// SAFETY: generated from `android/view/MenuItem.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for MenuItem {
    const NAME: &'static str = "android/view/MenuItem";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(MenuItem::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<MenuItem> for MenuItem {}

impl Deref for MenuItem {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl MenuItem {
    /// `int getItemId()`.
    pub fn get_item_id<'l>(&self, env: &mut Env<'l>) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getItemId");
        env.call::<MenuItem, _, _>(self, &M, ())
    }
}
