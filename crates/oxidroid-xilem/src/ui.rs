//! The interface as an Android app has it: `oxi_view`'s, with Android's events and what it says of how the app
//! last ended.

use std::ops::Range;
use std::time::Duration;

use masonry::accesskit::{Action, Node, NodeId};
use masonry::core::{PointerEvent, TextEvent};
use masonry::kurbo::Rect;
use oxi_view::raster::{Raster, Way};
use oxi_view::{Asked, Device, Fonts, LetGo, Look, Parts, Size, Wants};
use oxidroid_activity::input::{Input, Phase, Touch};
use oxidroid_ending::Last;
use xilem_masonry::WidgetView;
use xilem_masonry::core::map_state;

use crate::App;

/// The app as `oxi_view` knows one.
struct Shown<A>(A);

impl<A: App> oxi_view::App for Shown<A> {
    type Look = A::Look;

    fn view(&mut self) -> impl WidgetView<Shown<A>> + use<A> {
        map_state(self.0.view(), |shown: &mut Shown<A>| &mut shown.0)
    }

    fn device(&mut self, device: &Device) {
        self.0.device(device);
    }

    fn theme(&self, device: &Device) -> <A::Look as Look>::Theme {
        self.0.theme(device)
    }

    fn window(&mut self, window: Option<Size>) {
        self.0.window(window);
    }

    fn place(&self) -> &'static str {
        self.0.place()
    }

    fn back(&mut self) {
        self.0.back();
    }

    fn let_go(&mut self, how: LetGo) {
        self.0.let_go(how);
    }

    fn news(&mut self) {
        self.0.news();
    }
}

/// The interface: the app's state, its view, Masonry's root, and the pixels.
pub struct Ui<A: App> {
    ui: oxi_view::Ui<Shown<A>>,
    /// How the app last ended, all of it: said until the card is closed.
    last: Option<Last>,
    /// The gesture that goes on is the app's own.
    keeps: bool,
}

impl<A: App> std::fmt::Debug for Ui<A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.ui.fmt(f)
    }
}

impl<A: App> Ui<A> {
    /// The interface of an `app` begun on `device`, for a window of `width` by `height` pixels at
    /// `scale` pixels to the logical pixel (Android's density over 160). `before` is called before each
    /// frame.
    ///
    /// # Errors
    /// If the runtime Xilem's views are handed, or the pixels, cannot be made.
    pub fn new(
        app: A,
        device: Device,
        window: (u32, u32),
        scale: f64,
        fonts: Fonts,
        before: fn(&A, Duration) -> Way,
    ) -> Result<Ui<A>, String> {
        let before = move |shown: &Shown<A>, now| before(&shown.0, now);
        Ok(Ui {
            ui: oxi_view::Ui::new(Shown(app), device, window, scale, fonts, before)?,
            last: None,
            keeps: false,
        })
    }

    /// The app.
    pub fn app(&self) -> &A {
        &self.ui.app().0
    }

    /// Changes the app, and makes its view again.
    pub fn change(&mut self, change: impl FnOnce(&mut A)) -> Wants {
        self.ui.change(|shown| change(&mut shown.0))
    }

    /// One step back.
    pub fn back(&mut self) -> Wants {
        self.ui.back()
    }

    /// The app takes what news there is.
    pub fn news(&mut self) -> Wants {
        self.ui.news()
    }

    /// The window is so now, or gone: only the app is told ([`Ui::resize`] is the interface's).
    pub fn laid(&mut self, window: Option<Size>) -> Wants {
        self.ui.laid(window)
    }

    /// A touch, before the interface has it: whether the app keeps it.
    pub fn keeps(&mut self, touch: &Input) -> bool {
        let Input::Touch { phase, .. } = touch else {
            return false;
        };
        let first = *phase == Phase::Down;
        if !first && !self.keeps {
            return false;
        }
        let keeps = self.take(|app| app.touched(touch)) || !first;
        self.keeps = keeps && !matches!(phase, Phase::Up | Phase::Cancel);
        keeps
    }

    /// Takes something from the app that changes nothing of what is seen: its view is not made again.
    pub fn take<R>(&mut self, take: impl FnOnce(&mut A) -> R) -> R {
        self.ui.take(|shown| take(&mut shown.0))
    }

    /// The device is so now.
    pub fn device(&mut self, device: Device) -> Wants {
        self.ui.device(device)
    }

    /// Says on a card over the app how it last ended, until that is closed.
    pub fn tell_ended(&mut self, last: Last) -> Wants {
        let wants = self.ui.tell_ended(last.line.clone());
        self.last = Some(last);
        wants
    }

    /// How it last ended, while the card says so.
    pub fn ended(&self) -> Option<&Last> {
        self.last.as_ref().filter(|_| self.ui.ended().is_some())
    }

    /// Takes the card away, with what it says.
    pub fn take_ended(&mut self) -> Option<Last> {
        self.ui.take_ended().and(self.last.take())
    }

    /// The text to be shared, once for each time that was pressed on the card.
    pub fn take_share(&mut self) -> Option<String> {
        let asked = self.ui.take_share();
        let last = self.last.as_ref().filter(|_| asked)?;
        Some(last.text.clone())
    }

    /// Where one is, and whether the card lies over it: for the record of what was done last.
    pub fn place(&self) -> (&'static str, bool) {
        (self.app().place(), self.ui.ended().is_some())
    }

    /// How often the view was made again since the start.
    pub fn rebuilds(&self) -> u64 {
        self.ui.rebuilds()
    }

    /// The window has a new size.
    ///
    /// # Errors
    /// If the pixels or the threads cannot be made.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<Wants, String> {
        self.ui.resize(width, height)
    }

    /// So many pixels are a logical one from now on: the window is on another display. [`Ui::resize`] says its size.
    pub fn rescale(&mut self, scale: f64) -> Wants {
        self.ui.rescale(scale)
    }

    /// What a mouse did, in the window's pixels. It hovers, and presses at once; its wheel moves what is under it. Where
    /// a finger does the same, [`Ui::touch`] first finds out what that is about.
    pub fn pointer(&mut self, event: PointerEvent) -> Wants {
        self.ui.pointer(event)
    }

    /// What a keyboard did, or what was pasted; and whether the view had any use for it. The key Tab goes to what can be
    /// pressed next.
    pub fn text(&mut self, event: TextEvent) -> (bool, Wants) {
        self.ui.text(event)
    }

    /// What who does not see the screen has done to a part of it, by its name in [`Ui::spoken`].
    pub fn access(&mut self, target_node: NodeId, action: Action) -> Wants {
        self.ui.access(target_node, action)
    }

    /// Takes what the view asks of the window since.
    pub fn take_asked(&mut self) -> Asked {
        self.ui.take_asked()
    }

    /// The window gained or lost the focus.
    pub fn focus(&mut self, focused: bool) -> Wants {
        self.ui.focus(focused)
    }

    /// The finger was at this place in the window's pixels `then`, on its way to where it is said to be
    /// next: the display's signals are fewer than a finger's places, and Android hands over the
    /// places between two of them with the last.
    pub fn passed(&mut self, place: (f64, f64), then: Duration) {
        self.ui.passed(place, then);
    }

    /// A touch on the window, at `now` by the clock the frames are drawn by. What it is about is
    /// [`Finger`](crate::finger::Finger)'s to say.
    pub fn touch(&mut self, touch: Touch, now: Duration) -> Wants {
        let touch = match touch {
            Touch::Down(x, y) => oxi_view::Touch::Down(x, y),
            Touch::Move(x, y) => oxi_view::Touch::Move(x, y),
            Touch::Up(x, y) => oxi_view::Touch::Up(x, y),
            Touch::Cancel => oxi_view::Touch::Cancel,
        };
        self.ui.touch(touch, now)
    }

    /// How long until [`Ui::timers`] has something to do, `now`, if ever.
    pub fn next_timer(&self, now: Duration) -> Option<Duration> {
        self.ui.next_timer(now)
    }

    /// Does what was to wait until `now`: a press on what scrolls, and Masonry's timers.
    pub fn timers(&mut self, now: Duration) -> Wants {
        self.ui.timers(now)
    }

    /// Whether something moves, and wants the next frame.
    pub fn moving(&self) -> bool {
        self.ui.moving()
    }

    /// Draws a frame into the pixels, at `now` by the host's clock: what moves goes on by the time
    /// since the last frame in which something moved. Says which rows were drawn again.
    ///
    /// # Errors
    /// What the renderer says when it cannot draw it.
    pub fn draw(&mut self, now: Duration) -> Result<Option<Range<u32>>, String> {
        self.ui.draw(now)
    }

    /// The same; `rasters` is called when the picture is made and the raster threads begin.
    ///
    /// # Errors
    /// As [`Ui::draw`].
    pub fn draw_told(
        &mut self,
        now: Duration,
        rasters: impl FnOnce(),
    ) -> Result<Option<Range<u32>>, String> {
        self.ui.draw_told(now, rasters)
    }

    /// How long the parts of the last frame took.
    pub fn parts(&self) -> Parts {
        self.ui.parts()
    }

    /// What is said of the screen to who does not see it: the whole tree of it.
    pub fn spoken(&mut self) -> Vec<(NodeId, Node)> {
        self.ui.spoken()
    }

    /// The pixels as last drawn.
    pub fn pixels(&self) -> &Raster {
        self.ui.pixels()
    }

    /// The window's size in pixels.
    pub fn window(&self) -> (u32, u32) {
        self.ui.window()
    }

    /// The boxes in the window's pixels of what can be pressed, in the order of the view.
    pub fn buttons(&self) -> Vec<Rect> {
        self.ui.buttons()
    }
}
