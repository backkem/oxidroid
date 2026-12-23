//! `android.app.Person.Builder`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Constructor, Env, Error, Is, Local, Method, Object};

use crate::android::app::Person;
use crate::java::lang::CharSequence;

/// `public static class android.app.Person.Builder`: makes a `Person`.
#[repr(transparent)]
pub struct PersonBuilder(Object);

// SAFETY: generated from `android/app/Person$Builder.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for PersonBuilder {
    const NAME: &'static str = "android/app/Person$Builder";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(PersonBuilder::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<PersonBuilder> for PersonBuilder {}

impl Deref for PersonBuilder {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl PersonBuilder {
    /// `public Person.Builder()`.
    pub fn new<'l>(env: &mut Env<'l>) -> Result<Local<'l, PersonBuilder>, Error<'l>> {
        static M: Constructor = Constructor::new();
        env.new_object::<PersonBuilder, _>(&M, ())
    }

    /// `public @NonNull android.app.Person.Builder setName(@Nullable CharSequence name)`.
    pub fn set_name<'l>(
        &self,
        env: &mut Env<'l>,
        name: Option<&CharSequence>,
    ) -> Result<Local<'l, PersonBuilder>, Error<'l>> {
        static M: Method = Method::new("setName");
        env.call::<PersonBuilder, _, _>(self, &M, (name,))
    }

    /// `public @NonNull android.app.Person build()`.
    pub fn build<'l>(&self, env: &mut Env<'l>) -> Result<Local<'l, Person>, Error<'l>> {
        static M: Method = Method::new("build");
        env.call::<PersonBuilder, _, _>(self, &M, ())
    }
}
