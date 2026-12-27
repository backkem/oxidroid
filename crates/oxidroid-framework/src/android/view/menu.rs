//! `android.view.Menu`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::view::MenuItem;

/// `public interface android.view.Menu`.
#[repr(transparent)]
pub struct Menu(Object);

// SAFETY: generated from `android/view/Menu.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Menu {
    const NAME: &'static str = "android/view/Menu";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Menu::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Menu> for Menu {}

impl Deref for Menu {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Menu {
    /// `void clear()`.
    pub fn clear<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("clear");
        env.call::<Menu, _, _>(self, &M, ())
    }

    /// `android.view.MenuItem add(int groupId, int itemId, int order, @StringRes int titleRes)`.
    pub fn add<'l>(
        &self,
        env: &mut Env<'l>,
        group_id: i32,
        item_id: i32,
        order: i32,
        title_res: i32,
    ) -> Result<Option<Local<'l, MenuItem>>, Error<'l>> {
        static M: Method = Method::new("add");
        env.call::<Menu, _, _>(self, &M, (group_id, item_id, order, title_res))
    }
}
