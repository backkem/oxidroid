//! `android.content.res.Resources`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, Local, Method, Object};

use crate::android::content::res::Configuration;
use crate::android::util::DisplayMetrics;

/// `public class android.content.res.Resources`: what the app looks by: the device's configuration,
/// and how large its display's pixels are.
#[repr(transparent)]
pub struct Resources(Object);

// SAFETY: generated from `android/content/res/Resources.class`: `#[repr(transparent)]` over
// `Object`, its superclass; its own cell.
unsafe impl Class for Resources {
    const NAME: &'static str = "android/content/res/Resources";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Resources::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Resources> for Resources {}

impl Deref for Resources {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Resources {
    /// `public android.content.res.Configuration getConfiguration()`.
    pub fn get_configuration<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, Configuration>>, Error<'l>> {
        static M: Method = Method::new("getConfiguration");
        env.call::<Resources, _, _>(self, &M, ())
    }

    /// `public android.util.DisplayMetrics getDisplayMetrics()`.
    pub fn get_display_metrics<'l>(
        &self,
        env: &mut Env<'l>,
    ) -> Result<Option<Local<'l, DisplayMetrics>>, Error<'l>> {
        static M: Method = Method::new("getDisplayMetrics");
        env.call::<Resources, _, _>(self, &M, ())
    }
}
