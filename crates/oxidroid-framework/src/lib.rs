//! Bindings to classes of Android's framework: typed, over JNI, with no `unsafe` left to whoever uses them.
//! They are here to be used as they are; nobody has to run what wrote them.
//!
//! Every file but this one is the output of `oxidroid-bindgen`, byte for byte, from the API's own signature files
//! and `bind.list` beside this crate, which names each class and member bound and says what the signatures
//! cannot. For another class, or another member, add it there and write them again. How each becomes Rust
//! is in the generator's `RULES.md`.
//!
//! What the generator writes is made from files of the Android Open Source Project, and so is under the Apache License 2.0,
//! with the `NOTICE` beside this crate; this file is under that or the MIT licence, as you choose.
//!
//! A class Rust extends, or an interface it implements, has a forwarding class in the app, in a package of
//! its own: `rust.`, then the name Android has for it. `Application$Rust` is seen from Rust as
//! [`android::app::ApplicationRust`], `Runnable$Rust` as [`java::lang::RunnableRust`]. `src/forwarders.txt` lists
//! them all for `oxidroid-build`, which writes them into the app.
//!
//! Every `unsafe` here is one of the two claims the generator makes: a type's identity, and a native method's
//! arguments.
//!
//! # What the types rule out
//!
//! A wrong type: an activity where an application is wanted (across only by asking Java).
//!
//! ```compile_fail,E0308
//! use oxidroid_framework::android::app::{Activity, Application};
//! fn wants_application(_: &Application) {}
//! fn wrong(activity: &Activity) { wants_application(activity) }
//! ```
//!
//! A null not looked at: `myLooper()` is `@Nullable`.
//!
//! ```compile_fail,E0599
//! use oxidroid_framework::android::os::Looper;
//! fn wrong<'l>(env: &mut oxidroid_jni::Env<'l>) -> Result<bool, oxidroid_jni::Error<'l>> {
//!     Looper::my_looper(env)?.is_current_thread(env)
//! }
//! ```
//!
//! An exception not looked at: a result used as its value.
//!
//! ```compile_fail,E0600
//! use oxidroid_framework::android::os::Looper;
//! fn wrong<'l>(env: &mut oxidroid_jni::Env<'l>, looper: &Looper) -> bool {
//!     !looper.is_current_thread(env)
//! }
//! ```
//!
//! A protected method from outside a subclass: `attachBaseContext` is only on the forwarder's
//! view.
//!
//! ```compile_fail,E0599
//! use oxidroid_framework::android::app::Application;
//! use oxidroid_framework::android::content::Context;
//! fn wrong<'l>(env: &mut oxidroid_jni::Env<'l>, app: &Application, base: &Context) {
//!     let _ = app.attach_base_context(env, Some(base));
//! }
//! ```
//!
//! An override that must call the one it replaces (`@CallSuper`) and does not: its result is a
//! token only the super call gives.
//!
//! ```compile_fail,E0423
//! use oxidroid_framework::android::app::{ApplicationImpl, ApplicationRust, OnCreateCalled};
//! struct Mine;
//! impl ApplicationImpl for Mine {
//!     fn on_create<'l>(&self, _: &mut oxidroid_jni::Env<'l>, _: &ApplicationRust) -> Result<OnCreateCalled, oxidroid_jni::Error<'l>> {
//!         Ok(OnCreateCalled(()))
//!     }
//! }
//! ```
//!
//! A final class extended: `Looper` has no `LooperImpl`.
//!
//! ```compile_fail,E0432
//! use oxidroid_framework::android::os::LooperImpl;
//! ```
//!
//! A method that `bind.list` does not name as an override is not in the trait (`getPackageName`).
//!
//! ```compile_fail,E0407
//! use oxidroid_framework::android::app::{ApplicationImpl, ApplicationRust};
//! struct Mine;
//! impl ApplicationImpl for Mine {
//!     fn get_package_name<'l>(&self, _: &mut oxidroid_jni::Env<'l>, _: &ApplicationRust) {}
//! }
//! ```
//!
//! An answer's type argument that is not a `Throwable`.
//!
//! ```compile_fail,E0277
//! use oxidroid_framework::android::os::{OutcomeReceiver, OutcomeReceiverRust};
//! fn wrong<'l>(env: &mut oxidroid_jni::Env<'l>) -> Result<oxidroid_jni::Local<'l, OutcomeReceiver<oxidroid_jni::JString, oxidroid_jni::JString>>, oxidroid_jni::Error<'l>> {
//!     OutcomeReceiverRust::from_fn(env, |_, _: Option<&oxidroid_jni::JString>| Ok(()))
//! }
//! ```
//!
//! And what must compile: an application and an activity where a context is wanted; a global
//! looper sent to another thread; an override that calls the one it replaces.
//!
//! ```
//! use oxidroid_framework::android::app::{Activity, Application, ApplicationImpl, ApplicationRust, OnCreateCalled};
//! use oxidroid_framework::android::content::Context;
//! use oxidroid_framework::android::os::Looper;
//! fn wants_context(_: &Context) {}
//! fn up(app: &Application, activity: &Activity) { wants_context(app); wants_context(activity) }
//! fn send(looper: oxidroid_jni::Global<Looper>) { std::thread::spawn(move || drop(looper)); }
//! struct Mine;
//! impl ApplicationImpl for Mine {
//!     fn on_create<'l>(&self, env: &mut oxidroid_jni::Env<'l>, this: &ApplicationRust) -> Result<OnCreateCalled, oxidroid_jni::Error<'l>> {
//!         this.super_on_create(env)
//!     }
//! }
//! ```

// A method has as many parameters as Android gave it.
#![allow(clippy::too_many_arguments)]

pub mod android;
pub mod java;
