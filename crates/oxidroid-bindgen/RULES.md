# How a class of Java's becomes Rust

The rules `oxidroid-bindgen` writes by, and its sources cite by number. "The list" is the bind list: the classes
and members an app wants, and what the API's text does not say.

1. **A class is a type**, `#[repr(transparent)] pub struct X(Super)` over the type of its nearest bound
   superclass (`Object` for a root class or an interface). A nested class's `$` goes (`Base$Rust` is
   `BaseRust`). A generic class carries its type variables: `Receiver<R: Class, E: Is<Throwable>>`, a bound
   `extends T` becoming `Is<T>`.
2. **`unsafe impl Class`** with the Java name, the superclass's type and the class's own cell.
3. **`Deref` to that superclass**: its methods are there on the subclass, with no call into Java.
4. **`unsafe impl Is<Y> for X`** for `X` itself, every bound ancestor and every interface of `X` or of an
   ancestor, transitively. An interface gets one `as_<interface>()`, a cast upwards that asks nothing, on the
   class that first implements it.
5. **Down and across only by asking Java**: no `From`; `env.cast::<T, _>(x)` is `Option<&T>`.
6. **A method** is `pub fn name<'l>(&self, env: &mut Env<'l>, …) -> Result<R, Error<'l>>`, its identity in a
   `static M: Method` in its body, called virtually through the class that declares it. A static method has
   no `&self`; a constructor is `new`. Only `public` and `protected` members are bound.
7. **Names** are in snake case. One that is a keyword of Rust's, or a method every type or reference has
   (`clone`, `into`, `try_into`, `to_owned`, `borrow`, `type_id`), gets a trailing `_`. A parameter likewise.
8. **Overloads**: the declaring class's overload of the earliest API level keeps the name; then the one the list
   says `keeps-name`, the one of fewest parameters, the first by descriptor. Every other is
   `<name>_<parameter types>` (`add_int_int`). One that a subclass adds always has the suffix, so that it neither
   hides the base's nor is called in its place.
9. **An override is not written again**, but for a narrower result (`Middle::self_` gives a `Middle`, before
   `Base::self_`). A class has the interface methods it declares. A call through the base reaches the override.
10. **Types**: `int` is `i32`, `long` `i64`, `float` `f32`, `boolean` `bool`. A reference argument is
    `Option<&T>` (`&T` when `@NonNull`); a reference result `Option<Local<'l, T>>` (`Local<'l, T>` when
    `@NonNull`, null then being `Error::Null`).
11. **Generics**: a type variable is the type parameter; an erased argument goes as `sig::Erased::<Bound>`, so
    its descriptor is the erasure's. A type argument is a claim nobody checks, so a value never enters Rust on
    its word: wherever Java hands over a value whose declared type is a type variable, the call is made with
    the erasure's type and the value checked against Rust's type argument before Rust sees it. A wrong one
    is `Error::WrongType`. A type variable inside another type (`Holder<T>`) is passed on as the claim it
    is, and checked when a `T` comes out of it. So a `Local<T>` is always an instance of `T`'s class.
12. **Constants** (`static final` with a constant value) are associated constants.
13. **Fields**: `<name>_field`, and `set_<name>_field` for one that is not `final`, for now of a primitive type
    only.
14. **Protected members** are only on the forwarder's view (`BaseRust`), gathered from every bound ancestor, with
    a `super_<name>` for each method that can be overridden: a call of the class's own.
15. **Extending a class**, where the list says `extend`. In Java the forwarder `X$Rust`, which stores its number
    before the superclass's constructor runs, so that a constructor's call of an overridden method already reaches
    Rust's state. In Rust the view `XRust`, `trait XImpl: Send + Sync + 'static` (an abstract method required,
    every other calling `super` if it is not given) and `XRust::new(env, state)`. A final method is not in the
    trait; a final class has no forwarder. A `@CallSuper` method returns a token that only `super_` makes. Once
    the state is closed, an abstract method is refused in words and every other runs the one it overrides.
16. **Implementing an interface**, where the list says `implement`: a final forwarder `I$Rust`, `trait IImpl` whose
    defaults go to the interface's own, `IRust::new`, and for an interface with one abstract method
    `IRust::from_fn`. A generic interface's forwarder is raw, and its natives check each erased argument.
17. **An answer by callback**: a method whose last parameter is an interface that the list says `answers`
    gets `<name>_async(env, …)`, which gives the first answer to a future.
18. **API levels**: a method says since when it is there, if that is above the oldest level the bindings are cut
    from, and that a release may have it switched off where the text flags it. One the device lacks is
    `Error::Missing`. One added above the list's `min-sdk` is `Method::since(name, level)`: on an older device
    the call is `Error::Newer` before anything is looked up, so that a method that happens to have the name is
    never called in its place.
19. **Natives** of a forwarder are `#[unsafe(no_mangle)] pub unsafe extern "C" fn Java_<class>_<method>`, each
    body one `native::call`, `native::object` or `native::callback` around the state's method: one `unsafe`
    block with its reason, written here and never by a user.
20. **Members of an ancestor that is not bound** are on the nearest subclass that is: `attachBaseContext` is
    `ContextWrapper`'s, and is found on `ApplicationRust`.
21. **A forwarder overrides only the methods the list names**: a class of the framework has dozens. One that is not
    named is not in the trait.
22. **A forwarder's static initializer loads the app's library**, so that a class Android loads first brings the
    library with it.
23. **A method whose type variable a `Class<T>` argument gives** takes it from Rust's type parameter:
    `get_system_service_class::<ActivityManager>()`, the result checked. One that has its own type variable for a
    result and takes no `Class<T>` is generic over `T: Is<bound>`, and checked the same way.
24. **An override is on its own class at its own level** where the text of a level has it there. Through a reference
    to the base, the base's level holds.
25. **An array of objects as a parameter** is a slice of references (`&[&JString]`), made into Java's array for the
    call. Arrays of primitives but `byte[]`, of several dimensions, varargs and arrays as results are refused in
    words until something needs them.
26. **Made by name only where the list says so**: a class the manifest names (`Application`, `Service`) has a
    constructor without arguments, which asks the factory that `XRust::set_factory` was given. A class that Rust
    makes itself has `XRust::new` only.
27. **Names of nested classes and constants**: a nested class is its outer class's name and its own
    (`WindowInsets.Type` is `WindowInsetsType`); a constant with lower case letters goes into upper snake case.
    `Class<?>` is `JClass`.
28. **A class the runtime binds by hand is the interfaces it implements**, said in the interface's file: a
    `JString` goes where Java takes a `CharSequence`.
29. **A primitive parameter of a method Rust implements** is the native's JNI type and the trait's Rust one; an
    object keeps its type arguments (`Option<&Consumer<Boolean>>`). A default method the list does not name stays
    the interface's own.
30. **A member an interface inherits** is found up the interfaces it extends, breadth first.
31. **An answer whose receiver is `@NonNull`** (rule 17) passes it by reference. A static field named by a keyword
    of Rust's is `<name>_field`, with no second underscore.
32. **A type variable of the class goes as its erasure** wherever the descriptor has it: `List<X>.get` asks for
    `get(I)Ljava/lang/Object;` and checks the answer. A bound the list does not bind is refused in words, never
    taken for `Object`.
33. **A `void` method of an interface Rust implements says its failure and returns.** Android calls such a method
    on its main thread with nothing to catch, where an exception ends the app. `native::callback` has the runtime
    print the exception to the log, clears it, and tells the app's one hook, `native::on_callback_error`. A method
    with a result, and an override of a class's method, throw: no result can honestly be made up for them.
34. **`byte[]` is `ByteArray`**, an object like any other, made from Rust's bytes by `ByteArray::new` and read back
    by `to_vec`. An overload that takes one is named by its element in the plural: `put_extra_string_bytes`.
35. **A forwarder made by name serves named subclasses**, so that an app can have two services or two receivers of one
    class, each its own component of the manifest with its own state. A class `<forwarder>$<name>`
    (`rust.android.app.Service$Rust$Second`) extends the forwarder with nothing but a constructor that asks for the
    state of that name, from the factory set by `ServiceRust::set_factory_as("Second", …)`.
