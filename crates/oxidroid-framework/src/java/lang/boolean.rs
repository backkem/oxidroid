//! `java.lang.Boolean`, and `java.lang.Void` and `java.lang.CharSequence` (type identities only).

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Field, Is, JString, Local, Object};

/// `public final class java.lang.Boolean`: a `boolean` as an object, what a `Consumer<Boolean>`
/// takes.
#[repr(transparent)]
pub struct Boolean(Object);

// SAFETY: generated from `java/lang/Boolean.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Boolean {
    const NAME: &'static str = "java/lang/Boolean";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Boolean::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Boolean> for Boolean {}

impl Deref for Boolean {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Boolean {
    /// `public static final Boolean TRUE`.
    pub fn true_field<'l>(env: &mut Env<'l>) -> Result<Option<Local<'l, Boolean>>, Error<'l>> {
        static F: Field = Field::new("TRUE");
        env.get_static_object_field::<Boolean, _>(&F)
    }

    /// `public static final Boolean FALSE`.
    pub fn false_field<'l>(env: &mut Env<'l>) -> Result<Option<Local<'l, Boolean>>, Error<'l>> {
        static F: Field = Field::new("FALSE");
        env.get_static_object_field::<Boolean, _>(&F)
    }
}

/// `public final class java.lang.Void`: the type argument of an answer that carries no value
/// (`OutcomeReceiver<Void, Throwable>`). It has no instances; its result is always null.
#[repr(transparent)]
pub struct Void(Object);

// SAFETY: generated from `java/lang/Void.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Void {
    const NAME: &'static str = "java/lang/Void";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Void::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Void> for Void {}

impl Deref for Void {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

/// `public interface java.lang.CharSequence`: text, of which a `String` is one: what a
/// notification's title and text are.
#[repr(transparent)]
pub struct CharSequence(Object);

// SAFETY: generated from `java/lang/CharSequence.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for CharSequence {
    const NAME: &'static str = "java/lang/CharSequence";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(CharSequence::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<CharSequence> for CharSequence {}
// SAFETY: from `java/lang/String.class`, which implements `java.lang.CharSequence`.
unsafe impl Is<CharSequence> for JString {}

impl Deref for CharSequence {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}
