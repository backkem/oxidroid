//! An app's state and view in Masonry's `RenderRoot`, and the driver a host needs around them.

use std::ops::Range;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use masonry::accesskit::{Action, ActionRequest, Node, NodeId, Role, TreeId};
use masonry::app::{
    RenderRoot, RenderRootOptions, RenderRootSignal, VisualLayerKind, WindowSizePolicy,
};
use masonry::core::{
    CursorIcon, ErasedAction, PointerButton, PointerButtonEvent, PointerEvent, PointerId,
    PointerInfo, PointerScrollEvent, PointerState, PointerType, PointerUpdate, ScrollDelta,
    TextEvent, Widget, WidgetId, WidgetMut, WidgetRef, WindowEvent,
};
use masonry::dpi::{PhysicalPosition, PhysicalSize};
use masonry::imaging::Painter;
use masonry::imaging::record::{Scene, replay_transformed};
use masonry::kurbo::{Affine, Point, Rect};
use masonry::layout::{Dim, UnitPoint};
use masonry::peniko::{Blob, Color};
use xilem_masonry::core::{
    DynMessage, MessageCtx, MessageResult, ProxyError, RawProxy, SendMessage, View, ViewId,
    ViewPathTracker, map_state,
};
use xilem_masonry::style::Style;
use xilem_masonry::view::{ZStackExt, sized_box, zstack};
use xilem_masonry::{MasonryRoot, ViewCtx};

use crate::finger::{Act, Finger, Place, Under};
use crate::raster::{Raster, Way};
use crate::{App, Device, LetGo, Look, Scroll, Size, Touch};

/// The look's word on what scrolls.
type Scrolls<A> = <<A as App>::Look as Look>::Scroll;

/// The app, and what the host shows over it.
struct Shell<A> {
    app: A,
    device: Device,
    /// How the app last ended, on a card, until that is closed.
    ended: Option<String>,
    /// All of it is to be shared.
    shares: bool,
}

/// The whole view: the app's, and over it how it last ended.
fn view<A: App>(shell: &mut Shell<A>) -> MasonryRoot<Shell<A>> {
    let app = map_state(shell.app.view(), |shell: &mut Shell<A>| &mut shell.app);
    // Over the whole window: a stack that is asked to fit is as wide as its parts would like to be.
    let app = sized_box(app).dims(Dim::Stretch);
    let ended = shell.ended.as_ref().map(|line| {
        let (top, theme) = (shell.device.insets.top, shell.app.theme(&shell.device));
        let share = |shell: &mut Shell<A>| shell.shares = true;
        let close = |shell: &mut Shell<A>| shell.ended = None;
        A::Look::ended(line, top, &theme, share, close).alignment(UnitPoint::TOP)
    });
    MasonryRoot::new(zstack((app, ended)))
}

/// Where the text's fonts come from.
#[derive(Clone, Debug)]
pub enum Fonts {
    /// The system's, as `fontique` finds them.
    System,
    /// This one font and no other.
    Only(Blob<u8>),
}

/// What the host is to do after a call into the interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[must_use = "a frame not drawn is not seen"]
pub struct Wants {
    /// A frame should be drawn.
    pub frame: bool,
    /// The app asked to end.
    pub exit: bool,
    /// Something was pressed: a tick under the finger tells it.
    pub tick: bool,
    /// The app was given what was pressed, a step back or news, and may have left a wish for the host.
    pub acted: bool,
}

impl Wants {
    /// These and `more`.
    pub fn and(self, more: Wants) -> Wants {
        Wants {
            frame: self.frame | more.frame,
            exit: self.exit | more.exit,
            tick: self.tick | more.tick,
            acted: self.acted | more.acted,
        }
    }
}

/// What a view asks of a window with a mouse and a keyboard, or with a clipboard, since that was taken last
/// ([`Ui::take_asked`]): the last word on each. A phone has no use for it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asked {
    /// The mouse over the window is to look so.
    pub cursor: Option<CursorIcon>,
    /// This is to be on the clipboard.
    pub copy: Option<String>,
    /// Somebody writes text, so a keyboard that composes is to be on; or nobody does any more.
    pub writes: Option<bool>,
    /// What is written is here, in the window's logical pixels: what a keyboard shows is to be beside it.
    pub writes_at: Option<Rect>,
}

/// How long the parts of a frame took, by the wall clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    /// The view made again and held against the last one, since the last frame: nothing, but when
    /// the state changed.
    pub view: Duration,
    /// Masonry's pass for an animation frame: the widgets' motion, and layout where it is needed.
    pub layout: Duration,
    /// The widgets' drawing commands, recorded and put together at the window's scale.
    pub paint: Duration,
    /// The commands' reach found, and the commands held against the last frame's.
    pub compare: Duration,
    /// The commands into pixels.
    pub raster: Duration,
}

/// The view's state in Xilem's tree.
type ViewState<A> = <MasonryRoot<Shell<A>> as View<Shell<A>, (), ViewCtx>>::ViewState;

/// What is done to an app before a frame of it is drawn at a time by the host's clock, by what the view
/// holds and not by making it again; and how that frame is to be made into pixels.
type Before<A> = Box<dyn Fn(&A, Duration) -> Way>;

/// The interface: the app's state, its view, Masonry's root, and the pixels.
pub struct Ui<A: App> {
    shell: Shell<A>,
    before: Before<A>,
    view: MasonryRoot<Shell<A>>,
    view_state: ViewState<A>,
    ctx: ViewCtx,
    root: RenderRoot,
    signals: mpsc::Receiver<RenderRootSignal>,
    asked: Asked,
    raster: Raster,
    window: (u32, u32),
    finger: Finger,
    /// What the finger scrolls, or could.
    scrolls: Option<WidgetId>,
    /// When the last frame of a running animation was drawn, by the host's clock.
    last_frame: Option<Duration>,
    /// Time spent on the view since the last frame.
    view_time: Duration,
    parts: Parts,
    rebuilds: u64,
}

impl<A: App> std::fmt::Debug for Ui<A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ui")
            .field("place", &self.shell.app.place())
            .field("window", &self.window)
            .field("raster", &self.raster)
            .finish_non_exhaustive()
    }
}

/// The proxy Xilem's views send asynchronous messages through: no view here has a task, so none is
/// sent; one that is, is refused as if the driver had ended.
#[derive(Debug)]
struct NoAsync;

impl RawProxy for NoAsync {
    fn send_message(&self, _path: Arc<[ViewId]>, message: SendMessage) -> Result<(), ProxyError> {
        Err(ProxyError::DriverFinished(message))
    }

    fn dyn_debug(&self) -> &dyn std::fmt::Debug {
        self
    }
}

impl<A: App> Ui<A> {
    /// The interface of an `app` begun on `device`, for a window of `width` by `height` pixels at
    /// `scale` pixels to the logical pixel. `before` is called before each
    /// frame.
    ///
    /// # Errors
    /// If the runtime Xilem's views are handed, or the pixels, cannot be made.
    pub fn new(
        app: A,
        device: Device,
        (width, height): (u32, u32),
        scale: f64,
        fonts: Fonts,
        before: impl Fn(&A, Duration) -> Way + 'static,
    ) -> Result<Ui<A>, String> {
        let raster = Raster::new(width, height, before(&app, Duration::ZERO))?;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .map_err(|e| format!("no runtime for Xilem's views: {e}"))?;
        let mut ctx = ViewCtx::new(Arc::new(NoAsync), Arc::new(runtime));
        let mut shell = Shell {
            app,
            device,
            ended: None,
            shares: false,
        };
        let view = view(&mut shell);
        let (element, view_state) = view.build(&mut ctx, &mut shell);
        let (sender, signals) = mpsc::channel();
        let (use_system_fonts, test_font) = match fonts {
            Fonts::System => (true, None),
            Fonts::Only(font) => (false, Some(font)),
        };
        let root = RenderRoot::new(
            element.0.new_widget.erased(),
            move |signal| {
                // The receiver lives as long as the root that holds this.
                let _ = sender.send(signal);
            },
            RenderRootOptions {
                default_properties: Arc::new(A::Look::defaults()),
                use_system_fonts,
                size_policy: WindowSizePolicy::User,
                size: PhysicalSize::new(width, height),
                scale_factor: scale,
                test_font,
            },
        );
        let mut ui = Ui {
            shell,
            before: Box::new(before),
            view,
            view_state,
            ctx,
            root,
            signals,
            asked: Asked::default(),
            raster,
            window: (width, height),
            finger: Finger::default(),
            scrolls: None,
            last_frame: None,
            view_time: Duration::ZERO,
            parts: Parts::default(),
            rebuilds: 0,
        };
        // As Xilem's driver does at its start: text goes to the root's child when nothing has focus.
        let fallback = ui
            .root
            .get_subwindow_root(0)
            .downcast::<masonry::widgets::Passthrough>()
            .map(|root| root.inner().inner_id());
        ui.root.set_focus_fallback(fallback);
        let _ = ui.settle();
        Ok(ui)
    }

    /// The app.
    pub fn app(&self) -> &A {
        &self.shell.app
    }

    /// Changes the app, and makes its view again.
    pub fn change(&mut self, change: impl FnOnce(&mut A)) -> Wants {
        change(&mut self.shell.app);
        self.rebuild();
        self.settle()
    }

    /// One step back.
    pub fn back(&mut self) -> Wants {
        self.told(App::back)
    }

    /// The app takes what news there is.
    pub fn news(&mut self) -> Wants {
        self.told(App::news)
    }

    /// The window is so now, or gone: only the app is told ([`Ui::resize`] is the interface's).
    pub fn laid(&mut self, window: Option<Size>) -> Wants {
        self.told(|app| app.window(window))
    }

    /// Changes the app by something it may answer with a wish, as it may a press.
    fn told(&mut self, change: impl FnOnce(&mut A)) -> Wants {
        let wants = self.change(change);
        Wants {
            acted: true,
            ..wants
        }
    }

    /// Takes something from the app that changes nothing of what is seen: its view is not made again.
    pub fn take<R>(&mut self, take: impl FnOnce(&mut A) -> R) -> R {
        take(&mut self.shell.app)
    }

    /// The device is so now.
    pub fn device(&mut self, device: Device) -> Wants {
        self.shell.device = device;
        self.change(|app| app.device(&device))
    }

    /// Says on a card over the app how it last ended, in this line, until that is closed ([`Look::ended`]).
    pub fn tell_ended(&mut self, line: String) -> Wants {
        self.shell.ended = Some(line);
        self.rebuild();
        self.settle()
    }

    /// The line, while the card says it.
    pub fn ended(&self) -> Option<&str> {
        self.shell.ended.as_deref()
    }

    /// Takes the card away, with what it says.
    pub fn take_ended(&mut self) -> Option<String> {
        self.shell.ended.take()
    }

    /// Whether all of it is to be shared: once for each time that was pressed on the card.
    pub fn take_share(&mut self) -> bool {
        std::mem::take(&mut self.shell.shares) && self.shell.ended.is_some()
    }

    /// How often the view was made again since the start.
    pub fn rebuilds(&self) -> u64 {
        self.rebuilds
    }

    /// The window has a new size.
    ///
    /// # Errors
    /// If the pixels or the threads cannot be made.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<Wants, String> {
        self.raster = Raster::new(width, height, self.raster.way())?;
        self.window = (width, height);
        self.root
            .handle_window_event(WindowEvent::Resize(PhysicalSize::new(width, height)));
        Ok(self.settle())
    }

    /// So many pixels are a logical one from now on: the window is on another display. [`Ui::resize`] says its size.
    pub fn rescale(&mut self, scale: f64) -> Wants {
        self.root.handle_window_event(WindowEvent::Rescale(scale));
        self.settle()
    }

    /// What a mouse did, in the window's pixels. It hovers, and presses at once; its wheel moves what is under it. Where
    /// a finger does the same, [`Ui::touch`] first finds out what that is about.
    pub fn pointer(&mut self, event: PointerEvent) -> Wants {
        self.root.handle_pointer_event(event);
        self.settle()
    }

    /// What a keyboard did, or what was pasted; and whether the view had any use for it. The key Tab goes to what can be
    /// pressed next.
    pub fn text(&mut self, event: TextEvent) -> (bool, Wants) {
        let taken = self.root.handle_text_event(event).is_handled();
        (taken, self.settle())
    }

    /// What who does not see the screen has done to a part of it, by its name in [`Ui::spoken`].
    pub fn access(&mut self, target_node: NodeId, action: Action) -> Wants {
        self.root.handle_access_event(ActionRequest {
            action,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        });
        self.settle()
    }

    /// Takes what the view asks of the window since.
    pub fn take_asked(&mut self) -> Asked {
        std::mem::take(&mut self.asked)
    }

    /// The window gained or lost the focus.
    pub fn focus(&mut self, focused: bool) -> Wants {
        self.root
            .handle_text_event(TextEvent::WindowFocusChange(focused));
        self.settle()
    }

    /// The finger was at `x`, `y` in the window's pixels `then`, on its way to where it is said to be
    /// next: the display's signals are fewer than a finger's places, and a system may hand over
    /// the places between two of them with the last.
    pub fn passed(&mut self, (x, y): (f64, f64), then: Duration) {
        let scale = self.root.scale_factor();
        self.finger.passed((x / scale, y / scale), then);
    }

    /// A touch on the window, at `now` by the clock the frames are drawn by. What it is about is
    /// [`Finger`]'s to say.
    pub fn touch(&mut self, touch: Touch, now: Duration) -> Wants {
        let scale = self.root.scale_factor();
        let logical = |x: f64, y: f64| (x / scale, y / scale);
        let acts = match touch {
            Touch::Down(x, y) => {
                let place = logical(x, y);
                let root = self.root.get_subwindow_root(0);
                self.scrolls = under::<Scrolls<A>>(root, place.into());
                let rolled = self.with_scroll(Scrolls::<A>::hold);
                let under = match rolled {
                    None => Under::Fixed,
                    Some(false) => Under::Scrolls,
                    Some(true) => Under::Rolled,
                };
                let let_go = self.finger.cancel();
                self.act(let_go, now);
                self.finger.down(place, under, now)
            }
            Touch::Move(x, y) => self.finger.moved(logical(x, y), now),
            Touch::Up(x, y) => self.finger.up(logical(x, y)),
            Touch::Cancel => self.finger.cancel(),
        };
        self.act(acts, now);
        self.settle()
    }

    /// Does `f` with what the finger scrolls, if it is still there.
    fn with_scroll<R>(&mut self, f: impl FnOnce(WidgetMut<'_, dyn Widget>) -> R) -> Option<R> {
        let id = self.scrolls.filter(|id| self.root.has_widget(*id))?;
        Some(self.root.edit_widget(id, f))
    }

    /// Does what came of the finger. To Masonry it is a pointer that moves to where it goes down,
    /// presses, and leaves when it is lifted.
    fn act(&mut self, acts: Vec<Act>, now: Duration) {
        let scale = self.root.scale_factor();
        let info = PointerInfo {
            pointer_id: Some(PointerId::PRIMARY),
            persistent_device_id: None,
            pointer_type: PointerType::Touch,
        };
        let state = |(x, y): Place, pressed: bool| {
            let mut s = PointerState {
                time: u64::try_from(now.as_nanos()).unwrap_or(u64::MAX),
                position: PhysicalPosition::new(x * scale, y * scale),
                scale_factor: scale,
                ..PointerState::default()
            };
            if pressed {
                s.buttons.insert(PointerButton::Primary);
                s.pressure = 0.5;
            }
            s
        };
        let moved = |place, pressed| {
            PointerEvent::Move(PointerUpdate {
                pointer: info,
                current: state(place, pressed),
                coalesced: Vec::new(),
                predicted: Vec::new(),
            })
        };
        let button = |place, pressed| PointerButtonEvent {
            pointer: info,
            button: Some(PointerButton::Primary),
            state: state(place, pressed),
        };
        for act in acts {
            match act {
                Act::Press(at) => {
                    self.root.handle_pointer_event(moved(at, false));
                    self.root
                        .handle_pointer_event(PointerEvent::Down(button(at, true)));
                }
                Act::Move(at) => {
                    self.root.handle_pointer_event(moved(at, true));
                }
                Act::Lift(at) => {
                    self.root.handle_pointer_event(moved(at, true));
                    self.root
                        .handle_pointer_event(PointerEvent::Up(button(at, false)));
                    self.root.handle_pointer_event(PointerEvent::Leave(info));
                }
                Act::Drop => {
                    self.root.handle_pointer_event(PointerEvent::Cancel(info));
                }
                Act::Scroll(at, by) => {
                    // Something else may be there by now.
                    if self.scrolls.is_some_and(|id| self.root.has_widget(id)) {
                        let wheel = PointerEvent::Scroll(PointerScrollEvent {
                            pointer: info,
                            delta: ScrollDelta::PixelDelta(PhysicalPosition::new(0.0, by * scale)),
                            state: state(at, false),
                        });
                        self.root.handle_pointer_event(wheel);
                        // No finger hovers.
                        self.root.handle_pointer_event(PointerEvent::Leave(info));
                    }
                }
                Act::LetGo => {
                    let went = self.finger.lately().to_vec();
                    let goes = |scroll: WidgetMut<'_, dyn Widget>| {
                        Scrolls::<A>::let_go(scroll, &went, now)
                    };
                    let speed = self.with_scroll(goes).unwrap_or(0.0);
                    let (after, far) = self.finger.went(now);
                    self.shell.app.let_go(LetGo { speed, after, far });
                    // It goes on from when it was let go, not from the next frame: that one would
                    // show it standing.
                    self.last_frame.get_or_insert(now);
                }
            }
        }
    }

    /// How long until [`Ui::timers`] has something to do, `now`, if ever.
    pub fn next_timer(&self, now: Duration) -> Option<Duration> {
        let finger = self.finger.due().map(|at| at.saturating_sub(now));
        let masonry = self
            .root
            .next_timer_deadline()
            .map(|at| at.saturating_duration_since(Instant::now()));
        finger.into_iter().chain(masonry).min()
    }

    /// Does what was to wait until `now`: a press on what scrolls, and Masonry's timers.
    pub fn timers(&mut self, now: Duration) -> Wants {
        let acts = self.finger.wait(now);
        self.act(acts, now);
        self.root.handle_timers();
        self.settle()
    }

    /// Whether something moves, and wants the next frame.
    pub fn moving(&self) -> bool {
        self.root.needs_anim()
    }

    /// Draws a frame into the pixels, at `now` by the host's clock: what moves goes on by the time
    /// since the last frame in which something moved. Says which rows were drawn again.
    ///
    /// # Errors
    /// What the renderer says when it cannot draw it.
    pub fn draw(&mut self, now: Duration) -> Result<Option<Range<u32>>, String> {
        self.draw_told(now, || {})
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
        let elapsed = self
            .last_frame
            .map_or(Duration::ZERO, |last| now.saturating_sub(last));
        let way = (self.before)(&self.shell.app, now);
        if way != self.raster.way() {
            self.raster = Raster::new(self.window.0, self.window.1, way)?;
        }
        let start = Instant::now();
        self.root
            .handle_window_event(WindowEvent::AnimFrame(elapsed));
        self.last_frame = self.moving().then_some(now);
        let laid_out = start.elapsed();
        let (layers, _access) = self.root.redraw();
        let _ = self.settle();
        let mut scene = Scene::new();
        let (w, h) = (f64::from(self.window.0), f64::from(self.window.1));
        Painter::new(&mut scene).fill_rect(Rect::new(0.0, 0.0, w, h), Color::BLACK);
        let scale = Affine::scale(self.root.scale_factor());
        for layer in &layers.layers {
            if let VisualLayerKind::Scene(painted) = &layer.kind {
                replay_transformed(painted, &mut scene, scale * layer.transform);
            }
        }
        let painted = start.elapsed();
        rasters();
        let rows = self.raster.show(scene);
        self.parts = Parts {
            view: std::mem::take(&mut self.view_time),
            layout: laid_out,
            paint: painted.saturating_sub(laid_out),
            compare: self.raster.compared(),
            raster: start
                .elapsed()
                .saturating_sub(painted + self.raster.compared()),
        };
        rows
    }

    /// How long the parts of the last frame took.
    pub fn parts(&self) -> Parts {
        self.parts
    }

    /// What is said of the screen to who does not see it: the whole tree of it.
    pub fn spoken(&mut self) -> Vec<(NodeId, Node)> {
        self.root.handle_window_event(WindowEvent::EnableAccessTree);
        let (_, tree) = self.root.redraw();
        self.root
            .handle_window_event(WindowEvent::DisableAccessTree);
        tree.map(|tree| tree.nodes).unwrap_or_default()
    }

    /// The pixels as last drawn.
    pub fn pixels(&self) -> &Raster {
        &self.raster
    }

    /// The window's size in pixels.
    pub fn window(&self) -> (u32, u32) {
        self.window
    }

    /// The boxes in the window's pixels of what can be pressed, in the order of the view.
    pub fn buttons(&self) -> Vec<Rect> {
        let scale = Affine::scale(self.root.scale_factor());
        let mut found = Vec::new();
        let mut stack = vec![self.root.get_subwindow_root(0)];
        while let Some(widget) = stack.pop() {
            if widget.accessibility_role() == Role::Button {
                found.push(scale.transform_rect_bbox(widget.ctx().bounding_box()));
            }
            // Last child first off the stack: pushed in reverse, the view's order is kept.
            stack.extend(widget.children().into_iter().rev());
        }
        found
    }

    /// Takes Masonry's signals and acts on them until none is left; says what the host is to do.
    fn settle(&mut self) -> Wants {
        let mut wants = Wants::default();
        while let Ok(signal) = self.signals.try_recv() {
            match signal {
                RenderRootSignal::Action(action, widget) => {
                    wants.tick |= A::Look::pressed(&action);
                    wants.acted = true;
                    self.action(action, widget);
                    wants.frame = true;
                }
                RenderRootSignal::RequestRedraw | RenderRootSignal::RequestAnimFrame => {
                    wants.frame = true;
                }
                RenderRootSignal::Exit => wants.exit = true,
                RenderRootSignal::SetCursor(cursor) => self.asked.cursor = Some(cursor),
                RenderRootSignal::ClipboardStore(text) => self.asked.copy = Some(text),
                RenderRootSignal::StartIme => self.asked.writes = Some(true),
                RenderRootSignal::EndIme => self.asked.writes = Some(false),
                RenderRootSignal::ImeMoved(at, size) => {
                    let corner = Point::new(at.x, at.y);
                    let size = (size.width, size.height);
                    self.asked.writes_at = Some(Rect::from_origin_size(corner, size));
                }
                // The window's own size and title, and subwindows: none is used by this view.
                _ => {}
            }
        }
        wants.frame |= self.root.needs_rewrite_passes() || self.moving();
        wants
    }

    /// The view made again from the state, and the widgets changed to match.
    fn rebuild(&mut self) {
        let start = Instant::now();
        let next = view(&mut self.shell);
        next.rebuild(
            &self.view,
            &mut self.view_state,
            &mut self.ctx,
            &mut self.root,
            &mut self.shell,
        );
        self.ctx.reset_changed_props();
        self.ctx.reset_changed_transforms();
        self.view = next;
        self.rebuilds += 1;
        self.view_time += start.elapsed();
    }

    /// An action of a widget, sent back through the view tree as Xilem's driver does.
    fn action(&mut self, action: ErasedAction, widget: WidgetId) {
        let Some(path) = self.ctx.get_id_path(widget).cloned() else {
            return;
        };
        let env = std::mem::take(self.ctx.environment());
        let mut message = MessageCtx::new(env, path, DynMessage(action));
        let result = self.view.message(
            &mut self.view_state,
            &mut message,
            &mut self.root,
            &mut self.shell,
        );
        let (env, _, _) = message.finish();
        *self.ctx.environment() = env;
        match result {
            MessageResult::Action(()) | MessageResult::RequestRebuild => self.rebuild(),
            MessageResult::Nop | MessageResult::Stale => {}
        }
    }
}

/// The innermost of what scrolls under `place`, in the window's logical pixels. `root` is the whole of the window.
fn under<S: Scroll>(root: WidgetRef<'_, dyn Widget>, place: Point) -> Option<WidgetId> {
    /// Where `under` is in `widget`, the innermost that scrolls and holds it, itself among them.
    fn above<S: Scroll>(
        widget: WidgetRef<'_, dyn Widget>,
        under: WidgetId,
    ) -> Option<Option<WidgetId>> {
        let found = match widget.id() == under {
            true => None,
            false => widget
                .children()
                .into_iter()
                .find_map(|child| above::<S>(child, under))?,
        };
        Some(found.or_else(|| S::scrolls(&widget).then(|| widget.id())))
    }
    let under = root.find_widget_under_pointer(place)?.id();
    above::<S>(root, under)?
}
