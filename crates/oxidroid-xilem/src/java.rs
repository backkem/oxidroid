//! What is asked of Android's framework, through its bindings: how far the system's bars reach into
//! the window, its way back, a tick under the finger, the share sheet, and how the app last ended. The
//! app has no Java of its own but forwarders to Rust: Android's `NativeActivity` is its activity.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, mpsc};

use crate::Letters;
use oxidroid_ending::{self as ending, Build, Last};
use oxidroid_framework::android::app::Activity;
use oxidroid_framework::android::content::Intent;
use oxidroid_framework::android::content::res::Configuration;
use oxidroid_framework::android::util::TypedValue;
use oxidroid_framework::android::view::{
    HapticFeedbackConstants, WindowInsetsController, WindowInsetsType,
};
use oxidroid_framework::android::window::{
    BackEvent, OnBackAnimationCallback, OnBackAnimationCallbackImpl, OnBackAnimationCallbackRust,
    OnBackInvokedDispatcher,
};
use oxidroid_framework::java::lang::{CharSequence, RunnableRust};
use oxidroid_jni::{Env, Error, Global, JString};

use oxidroid_activity::{Java, Priority, log, property};

use crate::sys;

/// One of the app's activities, by the order they were made. There may be two at a time: Android may make
/// the next before it destroys the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Its(u64);

/// How many there were.
static LATEST: AtomicU64 = AtomicU64::new(0);

/// Those that live, from their `onCreate` to the start of their `onDestroy`.
static ACTIVITIES: Mutex<BTreeMap<Its, Global<Activity>>> = Mutex::new(BTreeMap::new());

impl Its {
    /// One more is being made.
    pub fn next() -> Its {
        Its(LATEST.fetch_add(1, Ordering::Relaxed) + 1)
    }
}

/// The activity is made: kept until [`activity_ends`].
pub fn activity_made(its: Its, java: Java<'_>) {
    sys::with_activity(java, "the activity not kept", |env, activity| {
        let activity = Global::new(env, activity)?;
        let mut living = ACTIVITIES.lock().unwrap_or_else(PoisonError::into_inner);
        living.insert(its, activity);
        Ok(())
    });
}

/// At the start of its `onDestroy`: it is let go, and nothing is asked of it from here on. What was
/// asked before and has not run yet will find it gone.
pub fn activity_ends(its: Its) {
    let mut living = ACTIVITIES.lock().unwrap_or_else(PoisonError::into_inner);
    let gone = living.remove(&its);
    // Let go outside the lock.
    drop(living);
    drop(gone);
}

/// The activity, for the time of one ask; none when it has ended.
fn activity<'l>(env: &mut Env<'l>, its: Its) -> Result<Option<Global<Activity>>, Error<'l>> {
    let living = ACTIVITIES.lock().unwrap_or_else(PoisonError::into_inner);
    living
        .get(&its)
        .map(|kept| Global::new(env, &**kept))
        .transpose()
}

/// How far the system's bars and the display's cutout reach into the window, in its pixels: left,
/// top, right, bottom. Asked on the main thread, in a callback of the window's; none until the
/// window is part of the screen, and on any other thread.
pub fn insets(its: Its) -> Option<[i32; 4]> {
    let mut found = None;
    sys::on_main(|env| match ask_insets(env, its) {
        Ok(insets) => found = insets,
        Err(e) => {
            let words = e.describe(env);
            log(Priority::Warn, &format!("no window insets: {words}"));
        }
    });
    found
}

fn ask_insets<'l>(env: &mut Env<'l>, its: Its) -> Result<Option<[i32; 4]>, Error<'l>> {
    let Some(activity) = activity(env, its)? else {
        return Ok(None);
    };
    let Some(window) = activity.get_window(env)? else {
        return Ok(None);
    };
    let view = window.get_decor_view(env)?;
    let Some(insets) = view.get_root_window_insets(env)? else {
        return Ok(None);
    };
    let kinds = WindowInsetsType::system_bars(env)? | WindowInsetsType::display_cutout(env)?;
    let i = insets.get_insets(env, kinds)?;
    Ok(Some([
        i.left_field(env)?,
        i.top_field(env)?,
        i.right_field(env)?,
        i.bottom_field(env)?,
    ]))
}

/// How the user has set the device for all that is shown on it: whether it is in its dark mode, and
/// how large it has its letters. Asked on the main thread; none on any other.
pub fn device(its: Its) -> Option<(bool, Letters)> {
    let mut found = None;
    sys::on_main(|env| match ask_device(env, its) {
        Ok(device) => found = device,
        Err(e) => {
            let words = e.describe(env);
            log(
                Priority::Warn,
                &format!("neither dark mode nor letters: {words}"),
            );
        }
    });
    found
}

fn ask_device<'l>(env: &mut Env<'l>, its: Its) -> Result<Option<(bool, Letters)>, Error<'l>> {
    let Some(activity) = activity(env, its)? else {
        return Ok(None);
    };
    let Some(resources) = activity.get_resources(env)? else {
        return Ok(None);
    };
    let (Some(set), Some(metrics)) = (
        resources.get_configuration(env)?,
        resources.get_display_metrics(env)?,
    ) else {
        return Ok(None);
    };
    let night = set.ui_mode_field(env)? & Configuration::UI_MODE_NIGHT_MASK;
    // Android's own answer, in pixels: since Android 14 it grows large letters by less than small
    // ones.
    let pixel =
        TypedValue::apply_dimension(env, TypedValue::COMPLEX_UNIT_DIP, 1.0, Some(&metrics))?;
    let mut failed = None;
    let letters = Letters::of(|size| {
        TypedValue::apply_dimension(env, TypedValue::COMPLEX_UNIT_SP, size, Some(&metrics))
            .map(|high| high / pixel)
            .unwrap_or_else(|e| {
                failed.get_or_insert(e);
                size
            })
    });
    match failed {
        Some(e) => Err(e),
        None => Ok(Some((night == Configuration::UI_MODE_NIGHT_YES, letters))),
    }
}

/// The system's way back, as an activity's app thread has it: Android is told to call the app only
/// while its way back is the app's (`App::way_back`). At other times it does
/// its own, and shows under the finger that the app is about to be left.
///
/// Android takes this on its main thread, and hands each time the way is gone over there: both lag
/// behind the app thread. What is told is only the last word of it, so none can be lost or come in a
/// wrong order. When the way is gone and the app has nothing to go back from any more, it is the app
/// that has to [`leave`]; when it is gone before Android knows that there is something, Android takes
/// the app away as it stands, and that is what one finds again.
pub struct OnBack(Arc<Told>);

/// What is heard of the way back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Back {
    /// A finger is on it, so much of its way, from 0 to 1, in from the `right` edge or the left. A
    /// button makes none of this.
    Led {
        /// How far it is.
        by: f64,
        /// The edge it came from.
        right: bool,
    },
    /// The finger let go too early.
    GivenUp,
    /// It was gone.
    Gone,
}

struct Told {
    its: Its,
    /// Whether it is the app's, as the app thread last had it.
    leads: AtomicBool,
    heard: Box<dyn Fn(Back) + Send + Sync>,
    /// From the first time on that it is.
    with: Mutex<Option<With>>,
}

struct With {
    callback: Global<OnBackAnimationCallback>,
    registered: bool,
}

impl OnBack {
    /// `heard` is called on the main thread, and must not wait.
    pub fn new(its: Its, heard: impl Fn(Back) + Send + Sync + 'static) -> OnBack {
        OnBack(Arc::new(Told {
            its,
            leads: AtomicBool::new(false),
            heard: Box::new(heard),
            with: Mutex::new(None),
        }))
    }

    /// Whether the way back is the app's.
    pub fn leads(&self, somewhere: bool) {
        if self.0.leads.swap(somewhere, Ordering::Relaxed) == somewhere {
            return;
        }
        let told = self.0.clone();
        on_main_soon(self.0.its, "the way back", move |env, activity| {
            told.settle(env, activity)
        });
    }
}

impl Drop for OnBack {
    /// The activity ends, and with it what it was told: the callback holds this, and this it.
    fn drop(&mut self) {
        // What is on its way to the main thread still is to register nothing.
        self.0.leads.store(false, Ordering::Relaxed);
        *self.0.with.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

impl Told {
    /// On the main thread: Android has the callback if the way back is the app's now.
    fn settle<'l>(
        self: &Arc<Told>,
        env: &mut Env<'l>,
        activity: &Activity,
    ) -> Result<(), Error<'l>> {
        let mut with = self.with.lock().unwrap_or_else(PoisonError::into_inner);
        let leads = self.leads.load(Ordering::Relaxed);
        let with = match &mut *with {
            Some(with) => with,
            None if !leads => return Ok(()),
            none => {
                let callback = OnBackAnimationCallbackRust::new(env, Hears(self.clone()))?;
                none.insert(With {
                    callback: Global::new(env, &*callback)?,
                    registered: false,
                })
            }
        };
        if leads != with.registered {
            let dispatcher = activity.get_on_back_invoked_dispatcher(env)?;
            if leads {
                let priority = OnBackInvokedDispatcher::PRIORITY_DEFAULT;
                dispatcher.register_on_back_invoked_callback(
                    env,
                    priority,
                    with.callback.as_on_back_invoked_callback(),
                )?;
            } else {
                dispatcher.unregister_on_back_invoked_callback(
                    env,
                    with.callback.as_on_back_invoked_callback(),
                )?;
            }
            with.registered = leads;
        }
        Ok(())
    }
}

struct Hears(Arc<Told>);

impl Hears {
    fn led<'l>(&self, env: &mut Env<'l>, event: Option<&BackEvent>) -> Result<(), Error<'l>> {
        if let Some(event) = event {
            let by = event.get_progress(env)?.into();
            let right = event.get_swipe_edge(env)? == BackEvent::EDGE_RIGHT;
            (self.0.heard)(Back::Led { by, right });
        }
        Ok(())
    }
}

impl OnBackAnimationCallbackImpl for Hears {
    fn on_back_started<'l>(
        &self,
        env: &mut Env<'l>,
        _: &OnBackAnimationCallbackRust,
        event: Option<&BackEvent>,
    ) -> Result<(), Error<'l>> {
        self.led(env, event)
    }

    fn on_back_progressed<'l>(
        &self,
        env: &mut Env<'l>,
        _: &OnBackAnimationCallbackRust,
        event: Option<&BackEvent>,
    ) -> Result<(), Error<'l>> {
        self.led(env, event)
    }

    fn on_back_cancelled<'l>(
        &self,
        _: &mut Env<'l>,
        _: &OnBackAnimationCallbackRust,
    ) -> Result<(), Error<'l>> {
        (self.0.heard)(Back::GivenUp);
        Ok(())
    }

    fn on_back_invoked<'l>(
        &self,
        _: &mut Env<'l>,
        _: &OnBackAnimationCallbackRust,
    ) -> Result<(), Error<'l>> {
        (self.0.heard)(Back::Gone);
        Ok(())
    }
}

/// Puts the app out of sight, and it lives on. Android's own way back does so only if the home app opened
/// it: one opened by the installer's button, a notification or another app is ended by that.
pub fn leave(its: Its) {
    on_main_soon(its, "leaving", |env, activity| {
        activity.move_task_to_back(env, true)?;
        Ok(())
    });
}

/// Has Android write in dark on its bars where what is under them is light, at the top and at the
/// bottom, and in white elsewhere. It does not look for itself: `PhoneWindow` takes it from the
/// theme when it makes the window, and has white where the theme says nothing.
pub fn light_bars(its: Its, [top, bottom]: [bool; 2]) {
    let of = |light, bar| if light { bar } else { 0 };
    let status = WindowInsetsController::APPEARANCE_LIGHT_STATUS_BARS;
    let navigation = WindowInsetsController::APPEARANCE_LIGHT_NAVIGATION_BARS;
    let light = of(top, status) | of(bottom, navigation);
    on_main_soon(its, "the system's bars", move |env, activity| {
        let window = activity.get_window(env)?;
        let window = window.ok_or_else(|| Error::Null("the activity's window".into()))?;
        let bars = window.get_insets_controller(env)?;
        let bars = bars.ok_or_else(|| Error::Null("the window's bars".into()))?;
        bars.set_system_bars_appearance(env, light, status | navigation)
    });
}

/// What was asked of an activity that has ended since. It is nothing gone wrong, and is told.
fn ended<'l>(what: &str) -> Result<(), Error<'l>> {
    log(Priority::Info, &format!("{what}: its activity has ended"));
    Ok(())
}

/// Has `f` done with the activity, if it has not ended.
fn with<'l>(
    env: &mut Env<'l>,
    its: Its,
    what: &str,
    f: impl FnOnce(&mut Env<'l>, &Activity) -> Result<(), Error<'l>>,
) -> Result<(), Error<'l>> {
    match activity(env, its)? {
        Some(activity) => f(env, &activity),
        None => ended(what),
    }
}

/// What is asked of Java by the thread that asks, in a frame of its own.
type Ask = Box<dyn for<'l> FnOnce(&mut Env<'l>) + Send>;

/// Has `f` run on the main thread with the activity, soon, in the order asked; from any thread. What
/// fails is logged as `what`. An activity that has ended by then is asked nothing: it ends on the main
/// thread too, so it cannot end while `f` runs.
///
/// One thread does the asking and nothing else. The app's own thread cannot: the system's libraries
/// may attach it to Java while it draws, and never let it go, and `oxidroid_jni::attach` rightly refuses a
/// thread it finds attached.
pub fn on_main_soon(
    its: Its,
    what: &'static str,
    f: impl for<'l> Fn(&mut Env<'l>, &Activity) -> Result<(), Error<'l>> + Send + Sync + 'static,
) {
    static ASKS: OnceLock<mpsc::Sender<Ask>> = OnceLock::new();
    fn fails<'l>(what: &str, env: &mut Env<'l>, e: Error<'l>) -> Result<(), Error<'l>> {
        let words = e.describe(env);
        log(Priority::Error, &format!("{what}: {words}"));
        Ok(())
    }
    let asks = ASKS.get_or_init(|| {
        let (asks, asked) = mpsc::channel::<Ask>();
        std::thread::spawn(move || {
            let attached = oxidroid_jni::attach("asks", |env| {
                for ask in asked {
                    let _ = env.frame(16, |env| {
                        ask(env);
                        Ok(())
                    });
                }
            });
            if let Err(e) = attached {
                log(Priority::Error, &format!("no thread to ask Java: {e}"));
            }
        });
        asks
    });
    let ask: Ask = Box::new(move |env| {
        let run = RunnableRust::from_fn(env, move |env| {
            with(env, its, what, &f).or_else(|e| fails(what, env, e))
        });
        let asked = run.and_then(|run| {
            with(env, its, what, |env, activity| {
                activity.run_on_ui_thread(env, Some(&run))
            })
        });
        let _ = asked.or_else(|e| fails(what, env, e));
    });
    if asks.send(ask).is_err() {
        let words = format!("{what}: not asked, the thread that asks Java is gone");
        log(Priority::Error, &words);
    }
}

/// A tick under the finger, as Android's own buttons on a screen make it: it follows the system's
/// setting for it, and needs no permission. It returns at once: a thread kept for it asks Android,
/// and what fails is logged once.
pub fn tick(its: Its) {
    static TICKS: OnceLock<mpsc::SyncSender<Its>> = OnceLock::new();
    let ticks = TICKS.get_or_init(|| {
        let (ticks, asked) = mpsc::sync_channel(1);
        std::thread::spawn(move || {
            let mut said = false;
            let attached = oxidroid_jni::attach("tick", |env| {
                for its in asked {
                    let _ = env.frame(16, |env| {
                        if let Err(e) = ask_tick(env, its)
                            && !std::mem::replace(&mut said, true)
                        {
                            let words = e.describe(env);
                            log(Priority::Warn, &format!("no tick: {words}"));
                        }
                        Ok(())
                    });
                }
            });
            if let Err(e) = attached {
                log(Priority::Error, &format!("no tick: {e}"));
            }
        });
        ticks
    });
    // One that waits is enough for two fingers.
    let _ = ticks.try_send(its);
}

fn ask_tick<'l>(env: &mut Env<'l>, its: Its) -> Result<(), Error<'l>> {
    let Some(activity) = activity(env, its)? else {
        return Ok(());
    };
    if let Some(window) = activity.get_window(env)? {
        let view = window.get_decor_view(env)?;
        view.perform_haptic_feedback(env, HapticFeedbackConstants::VIRTUAL_KEY)?;
    }
    Ok(())
}

/// Opens Android's share sheet with `text`, on a thread of its own; what fails is logged.
pub fn share(its: Its, title: &'static str, text: String) {
    std::thread::spawn(move || {
        let attached = oxidroid_jni::attach("share", |env| {
            env.frame(32, |env| {
                if let Err(e) = send(env, its, title, &text) {
                    let words = e.describe(env);
                    log(Priority::Error, &format!("not shared: {words}"));
                }
                Ok(())
            })
            .is_ok()
        });
        match attached {
            Ok(true) => {}
            Ok(false) => log(Priority::Error, "not shared: no room for references"),
            Err(e) => log(Priority::Error, &format!("not shared: {e}")),
        }
    });
}

fn send<'l>(env: &mut Env<'l>, its: Its, title: &str, text: &str) -> Result<(), Error<'l>> {
    let Some(activity) = activity(env, its)? else {
        return ended("the share sheet");
    };
    let action = JString::new(env, Intent::ACTION_SEND)?;
    let intent = Intent::new_string_uri(env, Some(&action), None)?;
    let kind = JString::new(env, "text/plain")?;
    intent.set_type(env, Some(&kind))?;
    let name = JString::new(env, Intent::EXTRA_TEXT)?;
    let value = JString::new(env, text)?;
    intent.put_extra_string_string(env, Some(&name), Some(&value))?;
    let title = JString::new(env, title)?;
    let title: &CharSequence = oxidroid_jni::up(&*title);
    let chooser = Intent::create_chooser(env, Some(&intent), Some(title))?
        .ok_or_else(|| Error::Null("createChooser".into()))?;
    activity.start_activity(env, Some(&*chooser))
}

/// How the app last ended, found and not yet shown.
static ENDED: Mutex<Option<Last>> = Mutex::new(None);

/// Asks Android how the app last ended, on a thread of its own; [`take_ended`] then has it. `dir` is
/// the app's own directory.
pub fn ask_ended(its: Its, dir: PathBuf, build: Build) {
    std::thread::spawn(move || {
        let facts = [phone(), format!("in {}", dir.display())];
        let attached = oxidroid_jni::attach("ended", |env| {
            env.frame(32, |env| {
                let last = match activity(env, its) {
                    Ok(Some(activity)) => ending::last(env, &activity, &dir, build, &facts),
                    // The next one asks for itself.
                    Ok(None) => return Ok(()),
                    Err(e) => Err(e),
                };
                match last {
                    Ok(Some(last)) => {
                        for line in last.text.lines() {
                            log(Priority::Info, &format!("ended: {line}"));
                        }
                        *ENDED.lock().unwrap_or_else(PoisonError::into_inner) = Some(last);
                    }
                    Ok(None) => log(Priority::Info, "ended: nothing to tell"),
                    Err(e) => {
                        let words = e.describe(env);
                        log(Priority::Error, &format!("how it ended not asked: {words}"));
                    }
                }
                Ok(())
            })
            .is_ok()
        });
        match attached {
            Ok(true) => {}
            Ok(false) => log(
                Priority::Error,
                "how it ended not asked: no room for references",
            ),
            Err(e) => log(Priority::Error, &format!("how it ended not asked: {e}")),
        }
    });
}

/// Keeps it for whoever takes next: it was shown, and not closed.
pub fn give_ended(last: Last) {
    *ENDED.lock().unwrap_or_else(PoisonError::into_inner) = Some(last);
}

/// What [`ask_ended`] found, once.
pub fn take_ended() -> Option<Last> {
    ENDED.lock().unwrap_or_else(PoisonError::into_inner).take()
}

/// The phone, in a line.
pub fn phone() -> String {
    let say = |name| property(name).unwrap_or_else(|| "?".into());
    let cores = std::thread::available_parallelism().map_or(0, usize::from);
    format!(
        "{}, Android {} (API {}), {cores} cores",
        say(c"ro.product.model"),
        say(c"ro.build.version.release"),
        say(c"ro.build.version.sdk"),
    )
}
