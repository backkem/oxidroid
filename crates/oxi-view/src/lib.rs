//! Runs a [Xilem](https://docs.rs/xilem_masonry) view where there is no window library: you say how large the screen
//! is and when a finger touched it, and get the picture as pixels.
//!
//! It is what a program needs between Xilem and a screen of any kind: a phone's window, a canvas, a file in a test. It
//! calls no system and reads no clock for what moves: sizes, touches and times are handed in. The same ones give the
//! same picture on every system, but for a few pixels that a processor without a fused multiply-add rounds otherwise, by
//! 1 of 255.
//!
//! ```
//! use std::time::Duration;
//! use oxi_view::raster::Way;
//! use oxi_view::{App, Device, Fonts, Insets, Letters, Plain, Touch, Ui};
//! use xilem_masonry::WidgetView;
//! use xilem_masonry::view::text_button;
//!
//! struct Lamp { on: bool }
//!
//! impl App for Lamp {
//!     type Look = Plain;
//!
//!     fn view(&mut self) -> impl WidgetView<Lamp> + use<> {
//!         text_button(if self.on { "Off" } else { "On" }, |lamp: &mut Lamp| lamp.on = !lamp.on)
//!     }
//! }
//!
//! # fn main() -> Result<(), String> {
//! let device = Device { insets: Insets::default(), dark: true, letters: Letters::DRAWN, still: false };
//! let way = |_: &Lamp, _| Way { threads: 1, changed_only: true };
//! let mut ui = Ui::new(Lamp { on: false }, device, (400, 800), 2.0, Fonts::System, way)?;
//!
//! let at = ui.buttons()[0].center();
//! let _ = ui.touch(Touch::Down(at.x, at.y), Duration::from_millis(0));
//! let wants = ui.touch(Touch::Up(at.x, at.y), Duration::from_millis(50));
//! assert!(wants.frame && ui.app().on);
//!
//! ui.draw(Duration::from_millis(60))?;
//! let first_row: &[u8] = ui.pixels().row(0);
//! # assert_eq!(first_row.len(), 400 * 4);
//! # Ok(())
//! # }
//! ```
//!
//! - [`App`]: what is on the screen, and what it hears.
//! - [`Look`]: how it looks, and what scrolls; [`Plain`] is Masonry's look.
//! - [`Ui`]: the two together with the pixels. A host calls it and does what it [`Wants`].
//! - [`finger`]: what a finger is about, a press or a drag.
//! - [`raster`]: a frame made into pixels, only where it changed and by several threads if there are.
//! - [`pace`]: how often one is drawn.
//!
//! Words are drawn with a font that is handed in, or with the system's ([`Fonts`]).
//!
//! It also runs in a WebAssembly component, built with `--cfg tokio_unstable` in `RUSTFLAGS`: Xilem asks tokio for its
//! threads, which it does not use, and tokio refuses them there without that.

pub mod finger;
mod letters;
mod look;
pub mod pace;
pub mod raster;
mod ui;

use std::time::Duration;

use xilem_masonry::WidgetView;

pub use letters::Letters;
pub use look::{Look, Plain, Scroll, Wheel};
pub use ui::{Asked, Fonts, Parts, Ui, Wants};

/// An app. It must say its look and what is on the screen; the rest has the answer of an app of one screen to which
/// nothing happens by itself.
pub trait App: Sized + 'static {
    /// How it looks.
    type Look: Look;

    /// What is on the screen, over the whole window: to leave [`Device::insets`] free is the app's. The
    /// app may first tidy what its last change left (a sheet whose matter is gone).
    fn view(&mut self) -> impl WidgetView<Self> + use<Self>;

    /// The user has set the device otherwise, or the window lies on it otherwise. The app keeps of it
    /// what it draws with.
    fn device(&mut self, _device: &Device) {}

    /// What it is drawn with now. The host's own card, [`Ui::tell_ended`], is drawn with it too.
    fn theme(&self, device: &Device) -> <Self::Look as Look>::Theme {
        Self::Look::theme(device)
    }

    /// The window has come, or has another size, or is gone.
    fn window(&mut self, _window: Option<Size>) {}

    /// Where one is, in a word or two ("the list", "a call, ringing"), for a log.
    fn place(&self) -> &'static str {
        "its one screen"
    }

    /// One step back.
    fn back(&mut self) {}

    /// A finger let go what it scrolled. For an app that looks into its fingers: the view is not made
    /// again.
    fn let_go(&mut self, _how: LetGo) {}

    /// There is news: the app takes what there is.
    fn news(&mut self) {}
}

/// A touch, in the window's pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    /// The finger down.
    Down(f64, f64),
    /// The finger moved.
    Move(f64, f64),
    /// The finger up.
    Up(f64, f64),
    /// The gesture taken away by the system.
    Cancel,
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

/// A window's size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    /// Pixels across.
    pub width: u32,
    /// Rows of them.
    pub height: u32,
    /// Pixels to the logical pixel.
    pub scale: f64,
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
