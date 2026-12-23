//! An Android app as a [Xilem](https://docs.rs/xilem_masonry) view, with no Java of its own: this runs its
//! activity, draws its frames, and hands it its touches and the system's way back.
//!
//! An app is a plain value that says what is on the screen ([`App`]). It knows nothing of Android, and the same value
//! draws the same picture on the build machine, where a test presses it ([`Ui`]). [`app!`] is the whole of its entry:
//!
//! ```
//! use oxidroid_xilem::{App, Device, Plain};
//! use xilem_masonry::WidgetView;
//! use xilem_masonry::view::text_button;
//!
//! struct Lamp { on: bool }
//!
//! impl App for Lamp {
//!     type Look = Plain;
//!
//!     fn begin(_: &[u8], _: &Device) -> Lamp {
//!         Lamp { on: false }
//!     }
//!
//!     fn view(&mut self) -> impl WidgetView<Lamp> + use<> {
//!         text_button(if self.on { "Off" } else { "On" }, |lamp: &mut Lamp| lamp.on = !lamp.on)
//!     }
//! }
//!
//! oxidroid_xilem::app!(Lamp);
//! ```
//!
//! The host keeps one app for each activity, on that activity's app thread, and calls it from no other: an app may
//! block nothing there, and has nothing to lock. After every call that may change the app its view is made again;
//! what then differs is drawn, by Vello's renderer on the processor, and only the rows that differ.
//!
//! How an app looks is its own ([`Look`]); [`Plain`] is Masonry's look, for one that has none.
//!
//! # In the manifest
//!
//! The activity is `android.app.NativeActivity`, with the library's name as the meta-data `android.app.lib_name`.
//! The application is `android:name="rust.android.app.Application$Rust"`: that class loads the library, before
//! Android calls anything in it. `android:enableOnBackInvokedCallback="true"` gives the app its way back. The least
//! Android is API 34.
//!
//! # For an app that measures its frames
//!
//! [`raster`], [`pace`] and [`marks`] say how a frame is made into pixels, how often one is, and what each thread is
//! at; on Android `Beside` is told of each. The system property `debug.oxidroid.motion`, `off` when the activity is
//! made, has nothing move and each frame be drawn as soon as it is wanted: for a check that looks at still pictures.

#![deny(unsafe_code)]

#[cfg(any(target_os = "android", test))]
#[cfg_attr(test, allow(dead_code))]
mod asked;
pub mod finger;
mod letters;
mod look;
pub mod marks;
pub mod pace;
pub mod raster;
mod ui;

#[cfg(target_os = "android")]
mod host;
#[cfg(target_os = "android")]
mod java;
#[cfg(target_os = "android")]
#[allow(unsafe_code)]
mod sys;
#[cfg(target_os = "android")]
mod watch;

use std::time::Duration;

use xilem_masonry::WidgetView;

#[cfg(target_os = "android")]
pub use host::{Beside, Phone, With, start};
#[cfg(target_os = "android")]
pub use java::phone;
pub use letters::Letters;
pub use look::{Look, Plain, Scroll, Wheel};
#[doc(hidden)]
pub use oxidroid_activity;
pub use oxidroid_activity::input::Touch;
pub use oxidroid_ending::{Build, Last};
#[cfg(target_os = "android")]
pub use sys::{now, on_load, with_activity};
pub use ui::{Fonts, Parts, Ui, Wants};
#[cfg(target_os = "android")]
pub use watch::Watch;

/// There is news for the app, from whatever thread has it: [`App::news`] is called soon, on the app's own. An
/// app that is not begun yet finds what there is when it is. On the build machine nobody waits for it.
pub fn changed() {
    #[cfg(target_os = "android")]
    host::news();
}

/// A package's name, with a NUL after it, as the log takes it.
#[doc(hidden)]
pub const fn tag(name: &'static str) -> &'static std::ffi::CStr {
    match std::ffi::CStr::from_bytes_with_nul(name.as_bytes()) {
        Ok(tag) => tag,
        Err(_) => c"app",
    }
}

/// The app's entries, both of them: what Android calls when it has loaded the library, and for each activity it
/// makes. Once in an app, in its library; elsewhere than on Android it is nothing. The app's name in the log is its
/// package's, and so is its version where it tells how it ended.
///
/// An app that has more to do at either (a service of its own, a commit to name) writes that entry itself, and has it
/// call `on_load` or `start`.
#[macro_export]
macro_rules! app {
    ($app:ty) => {
        $crate::oxidroid_activity::activity!(|born| $crate::start::<$app, ()>(
            born,
            $crate::Build {
                name: env!("CARGO_PKG_NAME"),
                version: env!("CARGO_PKG_VERSION"),
                commit: "a build by hand",
            },
        ));

        #[cfg(target_os = "android")]
        #[unsafe(no_mangle)]
        #[doc(hidden)]
        pub unsafe extern "C" fn JNI_OnLoad(
            vm: *mut ::core::ffi::c_void,
            _: *mut ::core::ffi::c_void,
        ) -> i32 {
            // SAFETY: the runtime calls this, with its VM, on the thread that loads the library.
            unsafe { $crate::on_load(vm, $crate::tag(concat!(env!("CARGO_PKG_NAME"), "\0"))) }
        }
    };
}

/// An app. It must say its look, how it begins and what is on the screen; the rest has the answer of an app of one
/// screen to which nothing happens by itself.
pub trait App: Sized + 'static {
    /// How it looks.
    type Look: Look;

    /// Whether the app says at its start that it ended badly the last time, on a card with a way to share the whole
    /// of it ([`Look::ended`]). If not, nothing is kept of how it ends and Android is not asked.
    const TELLS_ENDING: bool = true;

    /// The app as an activity opens it. `kept` is what [`App::kept`] last gave, when Android ended the
    /// app out of sight and the user comes back to it; else it is empty. It may be an older build's:
    /// what is not understood is begun anew.
    fn begin(kept: &[u8], device: &Device) -> Self;

    /// What is on the screen, over the whole window: to leave [`Device::insets`] free is the app's. The
    /// app may first tidy what its last change left (a sheet whose matter is gone).
    fn view(&mut self) -> impl WidgetView<Self> + use<Self>;

    /// The user has set the device otherwise, or the window lies on it otherwise. The app keeps of it
    /// what it draws with.
    fn device(&mut self, _device: &Device) {}

    /// What it is drawn with now. The host's own card, of how the app last ended, is drawn with it too.
    fn theme(&self, device: &Device) -> <Self::Look as Look>::Theme {
        Self::Look::theme(device)
    }

    /// Where one is, in a word or two ("the list", "a call, ringing"), for the log and for the record of how the
    /// app ended. The user may send that on: words of the program's own, so nothing of theirs is in it.
    fn place(&self) -> &'static str {
        "its one screen"
    }

    /// Whether what lies under the system's bars is light, at the top and at the bottom: Android writes
    /// on them in dark there, else in white. For an app that has another ground there than the theme's.
    fn light_bars(&self, device: &Device) -> [bool; 2] {
        [Self::Look::light(&self.theme(device)); 2]
    }

    /// Where one is, to be given to [`App::begin`]: a place, not data, for Android keeps it in its own
    /// memory and allows little.
    fn kept(&self) -> Vec<u8> {
        Vec::new()
    }

    /// Where the system's way back leads now.
    fn way_back(&self) -> WayBack {
        WayBack::Androids
    }

    /// One step back: called only where the way back is a [`WayBack::Step`].
    fn back(&mut self) {}

    /// A finger is on the way back, so far; none when it let go too early, and one stays.
    fn led(&mut self, _finger: Option<Led>) {}

    /// A finger let go what it scrolled. For an app that looks into its fingers: the view is not made
    /// again.
    fn let_go(&mut self, _how: LetGo) {}

    /// Another thread has said that there is news ([`changed`]): the app takes what there is.
    fn news(&mut self) {}

    /// The app has come to the front, or no longer is there: the user is at another, or a dialog of
    /// Android's lies over it. Called on the main thread, and not for one app but for all of the process: it
    /// is to return at once.
    #[cfg(target_os = "android")]
    fn front(_here: bool) {}

    /// Has the phone do what the last press, step back or news asked for: only a phone can share, copy or
    /// start a service. That itself leaves the wish in the app. The build machine never calls this, so a test finds
    /// the wish there.
    #[cfg(target_os = "android")]
    fn act(&mut self, _phone: &Phone) {}
}

/// The device, as far as it shapes a screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Device {
    /// How far the system's bars and the display's cutout reach into the window.
    pub insets: Insets,
    /// The user has it in its dark mode.
    pub dark: bool,
    /// How large the user has its letters.
    pub letters: Letters,
    /// Nothing is to move.
    pub still: bool,
}

/// How far something reaches in from the window's edges, in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    /// From the left.
    pub left: f64,
    /// From the top.
    pub top: f64,
    /// From the right.
    pub right: f64,
    /// From the bottom.
    pub bottom: f64,
}

/// Where the system's way back leads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WayBack {
    /// Out of the app, by Android's own way, which shows where to. It may end the activity.
    #[default]
    Androids,
    /// One step within the app: [`App::back`].
    Step,
    /// Out of sight, the activity not ended: something in it goes on.
    OutOfSight,
}

/// A finger on the system's way back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Led {
    /// How much of its way it is, from 0 to 1.
    pub by: f64,
    /// It came in from the right edge, not the left.
    pub right: bool,
}

/// How a finger let go what it scrolled. Of its way, down is above zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LetGo {
    /// How fast that goes on, in logical pixels a second; none if the finger had stopped before.
    pub speed: f64,
    /// How long after the finger's last move it was lifted.
    pub after: Duration,
    /// How far that move was from where it came down, in logical pixels.
    pub far: f64,
}
