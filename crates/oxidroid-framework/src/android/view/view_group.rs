//! `android.view.ViewGroup`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Method};

use crate::android::view::{View, ViewParent};

/// `public abstract class android.view.ViewGroup`: a view with others in it.
#[repr(transparent)]
pub struct ViewGroup(View);

// SAFETY: generated from `android/view/ViewGroup.class`: `#[repr(transparent)]` over `View`, its
// superclass; its own cell.
unsafe impl Class for ViewGroup {
    const NAME: &'static str = "android/view/ViewGroup";
    type Super = View;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(ViewGroup::NAME);
        &CELL
    }
}

// SAFETY: from the class file: itself, its bound ancestor `View` and its interface `ViewParent`
// (`ViewManager` has no bindings).
unsafe impl Is<ViewGroup> for ViewGroup {}
// SAFETY: as above.
unsafe impl Is<View> for ViewGroup {}
// SAFETY: as above.
unsafe impl Is<ViewParent> for ViewGroup {}

impl Deref for ViewGroup {
    type Target = View;
    fn deref(&self) -> &View {
        &self.0
    }
}

impl ViewGroup {
    /// This `ViewGroup` as the interface `android.view.ViewParent` it implements.
    pub fn as_view_parent(&self) -> &ViewParent {
        oxidroid_jni::up(self)
    }

    /// `public void removeView(android.view.View view)`.
    pub fn remove_view<'l>(&self, env: &mut Env<'l>, view: Option<&View>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("removeView");
        env.call::<ViewGroup, _, _>(self, &M, (view,))
    }
}
