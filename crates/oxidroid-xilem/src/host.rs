//! The host: between Android's callbacks and an app's interface, in safe code. Two threads: the main one, which
//! Android calls and which only hands on what it is told, and one an activity, which owns the interface, the window and
//! the touches.
//!
//! - **Only the rows that changed** are written into the window's buffer, when only those are drawn
//!   (`Window::lock_rows`); Android keeps the others from the last frame posted.
//! - **The way back** ([`OnBack`]): the app thread says after each step where it leads, and hears of each
//!   time it is gone, in the order of everything else it hears.
//! - **Where one is** outlives the activity in its saved state ([`App::kept`]).
//! - **How the app last ended** is said on a card over it, once.
//! - **News** ([`changed`](crate::changed)): said from any thread, taken by the app on its own.
//! - **What an app has done beside** ([`Beside`]), for one that measures its frames.
//!
//! With the feature `faults`, the system property `debug.oxidroid.fault`, read when an activity is made, breaks
//! the app on purpose: `panic` or `native` ends it after three seconds, `asks` asks something of an activity just
//! before its end and just after, neither of which may be done, and [`Fault`] has the others; `debug.oxidroid.late`,
//! `1`, has the app thread come late to its looper.

use std::cell::Cell;
use std::sync::{Arc, Mutex, Once, PoisonError, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use oxidroid_activity::handoff::{Changes, Handoff, Seen, Wakers};
use oxidroid_activity::input::{Input, Passed, Phase, Touch};
use oxidroid_activity::{
    Born, Choreographer, InputQueue, Life, Lifecycle, Looper, Poll, Priority, Waker, Window, log,
    property,
};
use oxidroid_ending as ending;
use oxidroid_framework::android::app::Activity;
use oxidroid_jni::{Env, Error};

use crate::asked::Asked;
use crate::java::{Back, Its, OnBack};
use crate::marks::{Did, Kind, Marks, Step, Who};
use crate::pace::Pace;
use crate::raster::Way;
use crate::watch::Watch;
use crate::{
    App, Build, Device, Fonts, Insets, Led, Letters, Parts, Size, Ui, Wants, WayBack, java, sys,
};

/// The identifier the input queue answers the app thread's looper with.
const INPUT: i32 = 1;
const SECOND: Duration = Duration::from_secs(1);
/// How late the app thread comes when it is to: longer than the time between two signals of the
/// display, 67 ms on an emulator that shows 15 a second, so that a finger in that time finds one
/// there.
const LATE: Duration = Duration::from_millis(200);
/// How long it is stuck when it is to be.
const STUCK: Duration = Duration::from_secs(4);
/// The frame after which what is broken on purpose is.
const BROKEN_AT: u64 = 60;

/// Said by [`news`]; each app thread has its app take what there is when it sees a change.
static NEWS: Changes = Changes::new();
/// Each app thread's looper while it runs. Two may run at once, while one activity ends and the next is
/// made; each takes away its own.
static WAKERS: Wakers<Waker> = Wakers::new();

/// There is news for the apps.
pub(crate) fn news() {
    NEWS.say();
    WAKERS.each(Waker::wake);
}

/// Lets this app thread's looper go from [`WAKERS`] when the thread ends, and no other's.
struct Forget(u64);

impl Drop for Forget {
    fn drop(&mut self) {
        WAKERS.remove(self.0);
    }
}

/// The phone, as far as an app may ask something of it (`App::act`): each is done soon, and without
/// waiting for it.
#[derive(Clone, Copy, Debug)]
pub struct Phone {
    its: Its,
}

impl Phone {
    /// Opens Android's share sheet with `text`.
    pub fn share(&self, title: &'static str, text: String) {
        java::share(self.its, title, text);
    }

    /// Has `f` run on the main thread with the activity: a clipboard, a service, another app opened. What
    /// fails is logged as `what`, and an activity that has ended by then is asked nothing.
    pub fn on_main(
        &self,
        what: &'static str,
        f: impl for<'l> Fn(&mut Env<'l>, &Activity) -> Result<(), Error<'l>> + Send + Sync + 'static,
    ) {
        java::on_main_soon(self.its, what, f);
    }
}

/// What an app has its host do beside showing it: one that measures its own frames has much of it, and `()` is none. All of it is called on the app thread.
pub trait Beside<A: App>: Default + 'static {
    /// Before a frame is drawn at `now`, as [`Ui::new`] has it; and the way that is drawn.
    fn before(_app: &A, _now: Duration) -> Way {
        Way {
            threads: 4,
            changed_only: true,
        }
    }

    /// The app was begun with what was `kept`.
    fn begun(&mut self, _app: &A, _kept: &[u8]) {}

    /// After whatever may have changed the app.
    fn seen(&mut self, _app: &A) {}

    /// Something pressed was given to the app, which has had its own wishes done.
    fn acted(&mut self, _ui: &mut Ui<A>, _with: &With<'_>) -> Wants {
        Wants::default()
    }

    /// Whether frames are measured now: no finger reaches the app then, and [`Beside::signal`] says when
    /// a frame is drawn.
    fn measures(&self) -> bool {
        false
    }

    /// How often a frame is wanted.
    fn pace(&self) -> Pace {
        Pace::Sixty
    }

    /// Whether the display's own signals are to be counted: [`With::watch`] has them.
    fn watches(&self, _app: &A) -> bool {
        false
    }

    /// The display's signal of `now`, while frames are measured: whether one is drawn at it.
    fn signal(&mut self, _ui: &mut Ui<A>, _now: Duration, _with: &With<'_>) -> bool {
        true
    }

    /// The frame of `at` is posted: its parts; how long a free buffer was waited for, how long the
    /// handing over took, and the whole of it.
    fn drawn(&mut self, _at: Duration, _parts: Parts, _wait_post_whole: [Duration; 3]) {}

    /// Measuring is over before its end.
    fn give_up(&mut self, _ui: &mut Ui<A>) {}

    /// A second went by with a window there.
    fn second(&mut self, _ui: &mut Ui<A>, _with: &With<'_>) -> Wants {
        Wants::default()
    }
}

impl<A: App> Beside<A> for () {}

/// What the host lends for [`Beside`].
pub struct With<'a> {
    /// The display's signals.
    pub watch: &'a Watch,
    /// What each thread is at, and what stood still.
    pub marks: &'a Marks,
    /// The phone.
    pub phone: &'a Phone,
    /// Pixels to the logical pixel.
    pub scale: f64,
    /// Whether the display's signals are asked for: without motion they are not.
    pub signals: bool,
}

/// Begins an activity of the app `A`, with `B` beside it: what [`app!`](crate::app) does, and an app's own entry, through
/// `oxidroid_activity::activity!`. `build` is the app's, told where it tells how it ended ([`App::TELLS_ENDING`]).
///
/// A panic is logged and ends the process. An app that has a thread whose panics end only that thread sets a hook of its
/// own after this, which keeps those from this one.
pub fn start<A: App, B: Beside<A>>(born: Born<'_>, build: Build) -> Box<dyn Life> {
    let its = Its::next();
    let host = Host::create::<A, B>(its, &born);
    java::activity_made(its, born.java);
    if let Some(dir) = born.files.filter(|_| A::TELLS_ENDING) {
        // After the host has set its own panic hook, which runs after this one.
        ending::keep(dir, build);
        java::ask_ended(its, dir.to_owned(), build);
    }
    Box::new(host)
}

/// What the main thread hands the app thread.
enum Command {
    Focus(bool),
    /// Whether the device is in its dark mode, and how large it has its letters.
    Device(bool, Letters),
    WindowCreated(Window),
    WindowResized,
    RedrawNeeded,
    WindowDestroyed,
    InputQueueCreated(InputQueue),
    InputQueueDestroyed,
    /// In the window's pixels: left, top, right, bottom.
    Insets([i32; 4]),
    /// Of the system's way back.
    Back(Back),
    Destroy,
}

/// The main thread's side: one per activity.
struct Host {
    /// Its activity.
    its: Its,
    /// The app's own word on it, of being in front or not.
    front: fn(bool),
    handoff: Arc<Handoff<Command>>,
    waker: Waker,
    thread: Option<JoinHandle<()>>,
    /// The insets last handed over.
    insets: Mutex<Option<[i32; 4]>>,
    /// How the device was last said to be set.
    device: Mutex<Option<(bool, Letters)>>,
    /// Where one is, as bytes, as the app thread last had it; empty before it had any.
    place: Arc<Mutex<Vec<u8>>>,
    marks: Arc<Marks>,
}

fn info(text: &str) {
    log(Priority::Info, text);
}

/// What the app thread is started with.
#[derive(Clone, Copy, Debug)]
struct Settings {
    /// The activity it is the host of.
    its: Its,
    /// Pixels to the logical pixel.
    scale: f64,
    /// Whether anything moves.
    motion: bool,
    /// Whether the app thread comes late to its looper, so that a finger and the display's signal
    /// are both there when it does: `debug.oxidroid.late`, for a check.
    late: bool,
    /// What is broken, for a check.
    fault: Option<Fault>,
}

/// What `debug.oxidroid.fault` breaks in the loop, by its name there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    /// `lost`: one of the display's signals, once.
    Lost,
    /// `stuck`: the app thread, once, for four seconds, where it waits for a buffer.
    Stuck,
    /// `names`: a signal is heeded only when the looper names it, and a frame that does not come is
    /// not asked for again, as it was until 0.2.0.
    Names,
}

impl Host {
    /// Starts the app thread and waits until its looper exists. A density not known is taken as 160
    /// dots per inch.
    fn create<A: App, B: Beside<A>>(its: Its, born: &Born<'_>) -> Host {
        let (sdk, density) = (born.sdk, born.density);
        set_panic_hook();
        let settings = Settings {
            its,
            scale: if density > 0 {
                f64::from(density) / 160.0
            } else {
                1.0
            },
            motion: property(c"debug.oxidroid.motion").as_deref() != Some("off"),
            late: on_purpose(c"debug.oxidroid.late").as_deref() == Some("1"),
            fault: match on_purpose(c"debug.oxidroid.fault").as_deref() {
                Some("lost") => Some(Fault::Lost),
                Some("stuck") => Some(Fault::Stuck),
                Some("names") => Some(Fault::Names),
                _ => None,
            },
        };
        info(&format!(
            "create: sdk {sdk}, density {density}, motion {}",
            if settings.motion { "on" } else { "off" },
        ));
        end_soon();
        let marks = Arc::new(Marks::default());
        marks.at(Who::Main, Step::Thread, sys::now());
        let handoff = Arc::new(Handoff::new());
        let (tx, rx) = mpsc::sync_channel(1);
        // Kept as it was given until the app thread has read it: an activity that is ended before
        // it had a window gives it on.
        let place = Arc::new(Mutex::new(born.saved.to_vec()));
        let theirs = (handoff.clone(), marks.clone(), place.clone());
        let thread = thread::Builder::new()
            .name("app".into())
            .spawn(move || {
                let Some(looper) = Looper::prepare() else {
                    panic!("the app thread has no looper");
                };
                if tx.send(looper.waker()).is_ok() {
                    run::<A, B>(&theirs.0, &looper, settings, theirs.1, theirs.2);
                }
            })
            .unwrap_or_else(|e| panic!("the app thread did not start: {e}"));
        let Ok(waker) = rx.recv() else {
            panic!("the app thread ended before its looper was made");
        };
        marks.at(Who::Main, Step::Rest, sys::now());
        Host {
            its,
            front: A::front,
            marks,
            handoff,
            place,
            waker,
            thread: Some(thread),
            insets: Mutex::new(None),
            device: Mutex::new(None),
        }
    }

    fn post(&self, command: Command) {
        self.handoff.post(command);
        self.waker.wake();
    }

    /// `until`: what the main thread waits for.
    fn post_and_wait(&self, command: Command, until: Step) {
        self.marks.at(Who::Main, until, sys::now());
        let ticket = self.handoff.post(command);
        self.waker.wake();
        self.handoff.wait(ticket);
        self.marks.at(Who::Main, Step::Rest, sys::now());
    }

    /// Asks Android for the window's insets, and hands them over when they are others than before.
    /// There is no listener for them: each callback of the window asks, and that is enough.
    fn ask_insets(&self) {
        self.marks.at(Who::Main, Step::Java, sys::now());
        let found = java::insets(self.its);
        self.marks.at(Who::Main, Step::Rest, sys::now());
        let Some(found) = found else {
            return;
        };
        let mut last = self.insets.lock().unwrap_or_else(PoisonError::into_inner);
        if *last != Some(found) {
            *last = Some(found);
            info(&format!(
                "insets, left, top, right, bottom: {found:?} pixels"
            ));
            self.post(Command::Insets(found));
        }
    }

    /// Asks Android how the user has set the device, and hands it over when it is otherwise than
    /// before.
    fn ask_device(&self) {
        self.marks.at(Who::Main, Step::Java, sys::now());
        let found = java::device(self.its);
        self.marks.at(Who::Main, Step::Rest, sys::now());
        let mut last = self.device.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((dark, letters)) = found
            && *last != found
        {
            *last = found;
            info(&format!("device: dark {dark}, {letters:?}"));
            self.post(Command::Device(dark, letters));
        }
    }
}

impl Life for Host {
    fn lifecycle(&self, event: Lifecycle) {
        info(&format!("{event:?}"));
        if event == Lifecycle::ConfigurationChanged {
            self.ask_device();
            self.ask_insets();
        }
        match event {
            Lifecycle::Resume => (self.front)(true),
            Lifecycle::Pause => (self.front)(false),
            _ => {}
        }
    }

    /// Where one is.
    fn saved(&self) -> Vec<u8> {
        let place = self.place.lock().unwrap_or_else(PoisonError::into_inner);
        info(&format!("kept: {place:?}"));
        place.clone()
    }

    fn focus(&self, focused: bool) {
        self.ask_insets();
        self.post(Command::Focus(focused));
    }

    fn window_created(&self, window: Window) {
        let g = window.geometry();
        info(&format!("window created {}x{}", g.width, g.height));
        self.ask_device();
        self.ask_insets();
        self.post(Command::WindowCreated(window));
    }

    fn window_resized(&self) {
        self.ask_insets();
        self.post(Command::WindowResized);
    }

    fn redraw_needed(&self) {
        self.ask_insets();
        self.post_and_wait(Command::RedrawNeeded, Step::Drawn);
    }

    fn window_destroyed(&self) {
        info("window destroyed");
        self.post_and_wait(Command::WindowDestroyed, Step::WindowGone);
    }

    fn input_queue_created(&self, queue: InputQueue) {
        self.post(Command::InputQueueCreated(queue));
    }

    fn input_queue_destroyed(&self) {
        self.post_and_wait(Command::InputQueueDestroyed, Step::QueueGone);
    }

    fn content_rect(&self, _rect: [i32; 4]) {
        self.ask_insets();
    }

    fn destroy(mut self: Box<Self>) {
        let asks = on_purpose(c"debug.oxidroid.fault").as_deref() == Some("asks");
        if asks {
            ask_late(self.its, "asked before its end");
            // The asking thread has put it to this one, which is here and does it only after the end.
            thread::sleep(SECOND);
        }
        java::activity_ends(self.its);
        if asks {
            ask_late(self.its, "asked after its end");
        }
        self.marks.at(Who::Main, Step::Thread, sys::now());
        self.post(Command::Destroy);
        if let Some(thread) = self.thread.take() {
            // A panic on the thread aborts the process, so a join does not see one.
            let _ = thread.join();
        }
        self.marks.at(Who::Main, Step::Rest, sys::now());
        info("destroyed: the app thread has ended");
    }
}

/// Asks something of the activity that must find it gone.
fn ask_late(its: Its, what: &'static str) {
    java::on_main_soon(its, what, move |_, _| {
        log(
            Priority::Error,
            &format!("{what}: done with an activity that has ended"),
        );
        Ok(())
    });
}

/// The app thread: owns the interface, the window and the input queue.
struct AppThread<A: App, B> {
    settings: Settings,
    /// Made when the first window comes, at its size; kept when the window goes.
    ui: Option<Ui<A>>,
    window: Option<Window>,
    /// The window has shown nothing yet: all of it is to be posted.
    fresh: bool,
    /// The window as the app was last told of it.
    laid: Option<Size>,
    queue: Option<InputQueue>,
    device: Device,
    phone: Phone,
    /// With motion on: the choreographer, and the frame callback asked of it.
    choreographer: Option<Choreographer>,
    asked: Asked,
    /// What this thread is at, for the watch to see.
    marks: Arc<Marks>,
    /// The signal a frame was last drawn at.
    last: Option<Duration>,
    /// What Android was told of this window's rate.
    told: Option<Pace>,
    watch: Watch,
    beside: B,
    /// The system's way back, and whether it was said that it is the app's.
    on_back: OnBack,
    /// Where one is, for the activity's saved state.
    kept: Arc<Mutex<Vec<u8>>>,
    /// Whether what is under the system's bars is light, as Android was told.
    light: Option<[bool; 2]>,
    /// When the next second is over.
    tick_at: Instant,
    frames: u64,
}

fn run<A: App, B: Beside<A>>(
    handoff: &Arc<Handoff<Command>>,
    looper: &Looper,
    settings: Settings,
    marks: Arc<Marks>,
    kept: Arc<Mutex<Vec<u8>>>,
) {
    // Declared first, so dropped last: the window and the queue are let go before the hand-off
    // is closed and the main thread's waits return.
    let _closer = handoff.closer();
    let choreographer = settings
        .motion
        .then(|| Choreographer::instance(looper))
        .flatten();
    if settings.motion && choreographer.is_none() {
        log(Priority::Warn, "no choreographer: nothing is measured");
    }
    let on_back = {
        let (handoff, waker) = (handoff.clone(), looper.waker());
        OnBack::new(settings.its, move |back| {
            handoff.post(Command::Back(back));
            waker.wake();
        })
    };
    let mut state = AppThread::<A, B> {
        settings,
        on_back,
        kept,
        light: None,
        ui: None,
        window: None,
        fresh: true,
        laid: None,
        queue: None,
        device: Device {
            insets: Insets::default(),
            dark: false,
            letters: Letters::DRAWN,
            still: !settings.motion,
        },
        phone: Phone { its: settings.its },
        choreographer,
        asked: Asked::default(),
        watch: Watch::new(marks.clone()),
        marks,
        last: None,
        told: None,
        beside: B::default(),
        tick_at: Instant::now() + SECOND,
        frames: 0,
    };
    // Read before the waker is added: what is said in between is in the app when it is begun, which is after
    // both, at its first frame.
    let mut seen = Seen::now(&NEWS);
    let _forget = Forget(WAKERS.add(looper.waker()));
    loop {
        if settings.late && state.asked.is_awaited() {
            thread::sleep(LATE);
        }
        state.at(Step::Rest);
        let answer = looper.poll(state.timeout_ms());
        heed("its looper");
        state.at(Step::Interface);
        let came = state.came(answer);
        match answer {
            Poll::Ready(INPUT) => state.input(),
            Poll::Other(n) => log(Priority::Warn, &format!("the looper answered {n}")),
            _ => {}
        }
        // The looper names one of the things that are ready, not all: when a finger and the
        // display's signal are there together it has called back for the signal and names the
        // finger. So whatever it answers, each is looked for; the finger first, for the frame to
        // show it.
        if let Some(at) = came {
            state.signal(at);
        }
        if seen.news(&NEWS) {
            state.news();
        }
        state.timers();
        state.second();
        state.go_on_if_it_stands(answer);
        loop {
            state.at(Step::Command);
            let Some(mut taken) = handoff.take() else {
                break;
            };
            let Some(command) = taken.command() else {
                continue;
            };
            state.at(Step::Interface);
            let goes_on = state.apply(command, looper);
            state.at(Step::Command);
            if !goes_on {
                state.give_ended_back();
                return;
            }
        }
        state.at(Step::Interface);
        state.tell_place();
    }
}

/// Says once that the system has attached this thread to Java, found after `what`: from then on nothing
/// here may count on its not being so (`java::on_main_soon`).
fn heed(what: &str) {
    thread_local!(static TOLD: Cell<bool> = const { Cell::new(false) });
    if !TOLD.get() && oxidroid_jni::is_attached() {
        TOLD.set(true);
        info(&format!("this thread was attached to Java by {what}"));
    }
}

impl<A: App, B: Beside<A>> AppThread<A, B> {
    /// How long the looper may wait: until the next second or Masonry's next timer; for
    /// ever while there is no window.
    fn timeout_ms(&self) -> i32 {
        if self.window.is_none() {
            return -1;
        }
        let tick = self.tick_at.saturating_duration_since(Instant::now());
        let timer = self.ui.as_ref().and_then(|ui| ui.next_timer(sys::now()));
        let wait = timer.map_or(tick, |timer| timer.min(tick));
        i32::try_from(wait.as_millis() + 1).unwrap_or(i32::MAX)
    }

    /// The card of the last ending, not closed yet, is for the next activity to show.
    fn give_ended_back(&mut self) {
        if let Some(ui) = self.ui.as_mut() {
            ui.take_ended().into_iter().for_each(java::give_ended);
        }
    }

    /// Where one is, when it has changed: written for the activity's saved state, and the system
    /// told whether its way back is the app's, and what its bars are written on.
    fn tell_place(&mut self) {
        let Some(ui) = self.ui.as_ref() else { return };
        self.on_back.leads(ui.app().way_back() != WayBack::Androids);
        self.beside.seen(ui.app());
        let light = ui.app().light_bars(&self.device);
        if self.window.is_some() && self.light != Some(light) {
            info(&format!(
                "bars: light at the top {}, at the bottom {}",
                light[0], light[1]
            ));
            java::light_bars(self.settings.its, light);
            self.light = Some(light);
        }
        let kept = ui.app().kept();
        let mut last = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if *last != kept {
            *last = kept;
        }
    }

    /// The system's way back was gone. It leads out of the app where that is the app's own way
    /// ([`WayBack::OutOfSight`]), or when a second came before the system had heard that the first had left
    /// nothing to go back from: the app is then put out of sight, and never ended.
    fn back(&mut self) {
        let Some(ui) = self.ui.as_mut() else { return };
        let place = ui.place();
        self.marks.did(Did::Back, place, sys::now());
        if self.beside.measures() {
            // Not a step back: only what is measured is given up.
            info("the run is given up: the way back was gone");
            self.beside.give_up(ui);
            self.redraw();
            return;
        }
        let stays = ui.app().way_back() == WayBack::Step;
        let wants = stays.then(|| ui.back());
        info(&format!(
            "back: from {} to {}",
            place.0,
            match stays {
                true => ui.app().place(),
                false => "out of the app",
            }
        ));
        match wants {
            Some(wants) => self.act(wants),
            None => java::leave(self.settings.its),
        }
    }

    /// A finger is on the way back, or let go of it too early.
    fn led(&mut self, back: Back) {
        // What is measured is not to be moved.
        let Some(ui) = self.ui.as_mut().filter(|_| !self.beside.measures()) else {
            return;
        };
        let finger = match back {
            Back::Led { by, right } => Some(Led { by, right }),
            _ => None,
        };
        let wants = ui.change(|app| app.led(finger));
        if back == Back::GivenUp {
            info("back: given up");
        }
        self.act(wants);
    }

    /// What this thread is at from here on.
    fn at(&self, step: Step) {
        self.marks.at(Who::App, step, sys::now());
    }

    /// The display's signal, if this poll called back for it, whatever it `answer`ed; that it named
    /// something else is counted, for a host that heeded the name alone would now stand still.
    fn came(&mut self, answer: Poll) -> Option<Duration> {
        let at = self.choreographer.as_ref()?.take_frame()?;
        if answer != Poll::Callback {
            self.marks.count(Kind::Both);
            // An ordinary event, but the check that brings it about counts these lines.
            if self.settings.late {
                info(&format!("both at once: the looper answered {answer:?}"));
            }
            if self.settings.fault == Some(Fault::Names) {
                return None;
            }
        }
        if self.settings.fault == Some(Fault::Lost) && self.frames > BROKEN_AT {
            // As if it had never come.
            self.settings.fault = None;
            return None;
        }
        Some(Duration::from_nanos(at.unsigned_abs()))
    }

    /// Acts on one command; false when the thread is to end.
    fn apply(&mut self, command: Command, looper: &Looper) -> bool {
        match command {
            Command::Focus(focused) => {
                self.asked.before(sys::now(), focused);
                if let Some(ui) = self.ui.as_mut() {
                    let wants = ui.focus(focused);
                    self.act(wants);
                }
            }
            Command::Device(dark, letters) => {
                (self.device.dark, self.device.letters) = (dark, letters);
                self.device_changed();
            }
            Command::Back(Back::Gone) => self.back(),
            Command::Back(led) => self.led(led),
            Command::Insets(insets) => {
                self.device.insets = self.logical(insets);
                self.device_changed();
            }
            Command::WindowCreated(window) => {
                self.window = Some(window);
                self.marks.window(true);
                self.watch.wake();
                self.told = None;
                self.tell_pace();
                self.watching();
                self.redraw();
            }
            Command::WindowResized | Command::RedrawNeeded => self.redraw(),
            Command::WindowDestroyed => {
                self.at(Step::Android);
                self.window = None;
                self.at(Step::Interface);
                self.marks.window(false);
                self.lay(None);
                if let (true, Some(ui)) = (self.beside.measures(), self.ui.as_mut()) {
                    info("the run is given up: the window is gone");
                    self.beside.give_up(ui);
                }
                self.watch.rest();
            }
            Command::InputQueueCreated(mut queue) => {
                self.at(Step::Android);
                queue.attach(looper, INPUT);
                self.queue = Some(queue);
            }
            Command::InputQueueDestroyed => {
                self.at(Step::Android);
                self.queue = None;
            }
            Command::Destroy => return false,
        }
        true
    }

    /// The app is told of the window, when it is another than the one it knows of.
    fn lay(&mut self, window: Option<Size>) {
        if let Some(ui) = self.ui.as_mut().filter(|_| self.laid != window) {
            self.laid = window;
            let wants = ui.laid(window);
            self.act(wants);
        }
    }

    fn device_changed(&mut self) {
        if let Some(ui) = self.ui.as_mut() {
            let wants = ui.device(self.device);
            self.act(wants);
        }
    }

    /// Insets in the window's pixels, in logical ones.
    fn logical(&self, insets: [i32; 4]) -> Insets {
        let [left, top, right, bottom] = insets.map(|d| f64::from(d.max(0)) / self.settings.scale);
        Insets {
            left,
            top,
            right,
            bottom,
        }
    }

    /// The whole window drawn and posted, at once.
    fn redraw(&mut self) {
        self.fresh = true;
        self.draw(sys::now());
        self.go_on();
    }

    fn input(&mut self) {
        let measuring = self.beside.measures();
        let AppThread {
            ui, queue, marks, ..
        } = self;
        let Some(queue) = queue else { return };
        let place = ui.as_ref().map_or(("nothing", false), Ui::place);
        let mut wants = Wants::default();
        let mut events = 0_u32;
        marks.at(Who::App, Step::Events, sys::now());
        queue.drain_passed(|input: &Input, passed: &[Passed]| {
            let now = sys::now();
            marks.did(did(input), place, now);
            marks.at(Who::App, Step::Interface, now);
            if ui.as_mut().is_some_and(|ui| ui.keeps(input)) {
                events += 1;
                marks.at(Who::App, Step::Events, sys::now());
                return true;
            }
            // A finger would change what is measured.
            if let (Some(ui), Some((touch, at)), false) = (ui.as_mut(), first(input), measuring) {
                for place in passed {
                    ui.passed((place.x.into(), place.y.into()), place.at);
                }
                wants = wants.and(ui.touch(touch, at));
            }
            events += 1;
            marks.at(Who::App, Step::Events, sys::now());
            input.handled()
        });
        heed("what the finger did");
        marks.at(Who::App, Step::Interface, sys::now());
        (0..events).for_each(|_| self.asked.event());
        if wants.tick {
            java::tick(self.settings.its);
        }
        self.act(wants);
        self.watching();
    }

    /// The app takes what news there is.
    fn news(&mut self) {
        if let Some(ui) = self.ui.as_mut() {
            let wants = ui.news();
            self.act(wants);
        }
    }

    /// The app was given what was pressed: its wishes are done.
    fn acted(&mut self) -> Wants {
        let Some(ui) = self.ui.as_mut() else {
            return Wants::default();
        };
        if let Some(text) = ui.take_share() {
            self.phone.share("How the app ended", text);
        }
        let wants = ui.change(|app| app.act(&self.phone));
        let with = With {
            watch: &self.watch,
            marks: &self.marks,
            phone: &self.phone,
            scale: self.settings.scale,
            signals: self.choreographer.is_some(),
        };
        wants.and(self.beside.acted(ui, &with))
    }

    /// The display is watched while someone reads what it says.
    fn watching(&mut self) {
        let app = self.ui.as_ref().map(Ui::app);
        if !app.is_some_and(|app| self.beside.watches(app)) {
            self.watch.rest();
        } else if self.choreographer.is_some() {
            self.watch.look();
        }
    }

    fn timers(&mut self) {
        let now = sys::now();
        if let Some(ui) = self.ui.as_mut()
            && ui.next_timer(now) == Some(Duration::ZERO)
        {
            let wants = ui.timers(now);
            self.act(wants);
        }
    }

    /// Once a second.
    fn second(&mut self) {
        if self.window.is_none() || Instant::now() < self.tick_at {
            return;
        }
        self.tick_at = Instant::now() + SECOND;
        let Some(ui) = self.ui.as_mut() else { return };
        // The card is the activity's that is before the user: one that is on its way out has it no more.
        if self.asked.is_before()
            && let Some(last) = java::take_ended()
        {
            let wants = ui.tell_ended(last);
            self.act(wants);
            return;
        }
        let with = With {
            watch: &self.watch,
            marks: &self.marks,
            phone: &self.phone,
            scale: self.settings.scale,
            signals: self.choreographer.is_some(),
        };
        let wants = self.beside.second(ui, &with);
        self.act(wants);
    }

    /// The display's signal of `now`.
    fn signal(&mut self, now: Duration) {
        self.asked.came();
        if let (true, Some(ui)) = (self.beside.measures(), self.ui.as_mut()) {
            let with = With {
                watch: &self.watch,
                marks: &self.marks,
                phone: &self.phone,
                scale: self.settings.scale,
                signals: self.choreographer.is_some(),
            };
            if self.beside.signal(ui, now, &with) {
                self.draw(now);
            }
            self.tell_pace();
            self.ask_frame();
            return;
        }
        if !Pace::Sixty.due(self.last, now) {
            // Wanted still, and drawn at the next.
            self.ask_frame();
            return;
        }
        self.draw(now);
        self.go_on();
    }

    /// Tells Android how often this window will be given a frame, when that is new.
    fn tell_pace(&mut self) {
        let pace = self.beside.pace();
        let (Some(window), Some(_)) = (&self.window, &self.choreographer) else {
            return;
        };
        if self.told.replace(pace) != Some(pace) {
            self.marks.at(Who::App, Step::Android, sys::now());
            if !sys::frame_rate(window, pace.rate()) {
                log(
                    Priority::Warn,
                    "Android was not told how often a frame comes",
                );
            }
            self.at(Step::Interface);
        }
    }

    /// Does what the interface asked for after a call into it.
    fn act(&mut self, mut wants: Wants) {
        if wants.acted {
            wants = wants.and(self.acted());
        }
        if !wants.frame {
            return;
        }
        if self.choreographer.is_some() {
            self.ask_frame();
        } else {
            self.draw(sys::now());
        }
    }

    /// The next frame asked for, while something moves.
    fn go_on(&mut self) {
        if self.beside.measures() || self.ui.as_ref().is_some_and(Ui::moving) {
            self.ask_frame();
        }
    }

    fn ask_frame(&mut self) {
        if self.window.is_none() {
            return;
        }
        if let Some(choreographer) = self.choreographer.as_ref()
            && self.asked.ask(sys::now())
        {
            choreographer.post_frame();
        }
    }

    /// A frame asked for that has not come is told and asked for again: the screen would stand
    /// still for ever. `answer` is what the looper answered last.
    fn go_on_if_it_stands(&mut self, answer: Poll) {
        if self.window.is_none() || self.settings.fault == Some(Fault::Names) {
            return;
        }
        let Some(stood) = self.asked.overdue(sys::now()) else {
            return;
        };
        self.marks.count(Kind::Lost);
        let line = format!(
            "{stood}; the looper last answered {answer:?}; {} frames drawn; {}; {}",
            self.frames,
            self.marks.last_done(sys::now()),
            self.marks.counts()
        );
        log(Priority::Warn, &format!("stood still: {line}"));
        self.marks.keep(oxidroid_ending::stood_still(&line));
        self.ask_frame();
    }

    /// Draws a frame at `now` and posts it: only the rows that changed, when only those are drawn;
    /// nothing, when none did.
    fn draw(&mut self, now: Duration) {
        self.last = Some(now);
        if let Err(e) = self.try_draw(now) {
            // What the window shows is no longer known.
            self.fresh = true;
            log(Priority::Error, &format!("a frame not drawn: {e}"));
        }
        // After the frame, which is the interface's first look at the window's size.
        if let (Some(_), Some(ui)) = (&self.window, &self.ui) {
            let (width, height) = ui.window();
            let scale = self.settings.scale;
            self.lay(Some(Size {
                width,
                height,
                scale,
            }));
        }
    }

    fn try_draw(&mut self, now: Duration) -> Result<(), String> {
        let Some(window) = self.window.as_mut() else {
            return Ok(());
        };
        let start = Instant::now();
        let g = window.geometry();
        let (Ok(width), Ok(height)) = (u32::try_from(g.width), u32::try_from(g.height)) else {
            return Err(format!("a window of {}x{}", g.width, g.height));
        };
        let ui = match &mut self.ui {
            Some(ui) => ui,
            none => {
                let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
                let app = A::begin(&kept, &self.device);
                self.beside.begun(&app, &kept);
                drop(kept);
                none.insert(make::<A, B>(
                    app,
                    self.device,
                    (width, height),
                    self.settings.scale,
                )?)
            }
        };
        if ui.window() != (width, height) {
            let _ = ui.resize(width, height)?;
            self.fresh = true;
        }
        let at = |step| self.marks.at(Who::App, step, sys::now());
        let drawn = ui.draw_told(now, || at(Step::Raster))?;
        at(Step::Interface);
        let rows = if self.fresh || !ui.pixels().way().changed_only {
            0..height
        } else if let Some(rows) = drawn {
            rows
        } else {
            return Ok(());
        };
        let locking = Instant::now();
        at(Step::Buffer);
        if self.settings.fault == Some(Fault::Stuck) && self.frames > BROKEN_AT {
            self.settings.fault = None;
            thread::sleep(STUCK);
        }
        let (mut buffer, given) = window.lock_rows(rows.clone()).map_err(|e| e.to_string())?;
        let copying = Instant::now();
        heed("asking for a buffer");
        at(Step::Interface);
        let (w, h, stride, _) = buffer.layout();
        if (w, h) != (width as usize, height as usize) {
            return Err(format!("a buffer of {w}x{h} for {width}x{height}"));
        }
        ui.pixels().copy_to(given.clone(), buffer.pixels(), stride);
        at(Step::Post);
        buffer.post().map_err(|e| format!("not posted: {e:?}"))?;
        heed("posting a buffer");
        at(Step::Interface);
        self.fresh = false;
        let (wait, post) = (copying - locking, copying.elapsed());
        let (parts, whole) = (ui.parts(), start.elapsed());
        self.frames += 1;
        if self.frames <= 3 || !self.settings.motion || self.settings.late {
            info(&format!(
                "frame {}: rows {rows:?} drawn, {given:?} written, {} ms",
                self.frames,
                whole.as_millis()
            ));
        }
        self.beside.drawn(now, parts, [wait, post, whole]);
        Ok(())
    }
}

/// What the first finger did, and when. It ends the touch when it is lifted, though others are
/// still down: those are nobody's.
fn first(input: &Input) -> Option<(Touch, Duration)> {
    match *input {
        Input::Touch {
            phase: Phase::PointerUp,
            pointer: 0,
            x,
            y,
            at,
            ..
        } => Some((Touch::Up(x.into(), y.into()), at)),
        Input::Touch {
            phase: Phase::Move,
            pointer: 1..,
            ..
        } => None,
        Input::Touch { at, .. } => input.touch().map(|touch| (touch, at)),
        _ => None,
    }
}

/// What the user did, of an event.
fn did(input: &Input) -> Did {
    match input {
        Input::Touch { phase, .. } => match phase {
            Phase::Down => Did::Down,
            Phase::Up => Did::Up,
            Phase::Move => Did::Move,
            Phase::Cancel => Did::Cancel,
            Phase::PointerDown | Phase::PointerUp => Did::Fingers,
            _ => Did::Other,
        },
        Input::Key { .. } => Did::Key,
        _ => Did::Other,
    }
}

/// The interface for the first window.
fn make<A: App, B: Beside<A>>(
    app: A,
    device: Device,
    window: (u32, u32),
    scale: f64,
) -> Result<Ui<A>, String> {
    let start = Instant::now();
    let ui = Ui::new(app, device, window, scale, Fonts::System, B::before)?;
    info(&format!(
        "interface made for {window:?} at scale {scale}: {} ms",
        start.elapsed().as_millis()
    ));
    Ok(ui)
}

/// Sets the hook that writes a panic to the log before the process aborts: Android's log is where a person
/// looks, and the standard error goes nowhere in an app. In an app built with `panic = "unwind"`, which has
/// a thread that outlives its panics, the hook ends the process itself ([`start`] says what such an app does).
fn set_panic_hook() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            let thread = thread::current();
            let name = thread.name().unwrap_or("unnamed");
            log(Priority::Fatal, &format!("on thread {name}: {info}"));
            #[cfg(panic = "unwind")]
            oxidroid_activity::abort(&info.to_string());
        }));
    });
}

/// What a check asks for by a property a shell sets: nothing, in an app without the feature `faults`.
fn on_purpose(name: &std::ffi::CStr) -> Option<String> {
    property(name).filter(|_| cfg!(feature = "faults"))
}

/// Ends the app soon, if that is asked for.
fn end_soon() {
    if let Some(fault) =
        on_purpose(c"debug.oxidroid.fault").filter(|f| f == "panic" || f == "native")
    {
        let broken = move || {
            thread::sleep(Duration::from_secs(3));
            if fault == "native" {
                sys::fault();
            }
            panic!("on purpose: {fault}");
        };
        let _ = thread::Builder::new().name("fault".into()).spawn(broken);
    }
}
