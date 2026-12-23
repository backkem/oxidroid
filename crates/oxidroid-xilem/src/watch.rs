//! The display's signals, noted by a thread that does nothing else: so that those the app had no
//! time for are counted too, and the display's rate is measured, not taken from a setting.
//!
//! One thread for as long as the activity lives, for Android makes a choreographer for each thread that
//! asks and never lets it go when the thread ends (AOSP's `Choreographer.cpp`). It waits for no other
//! thread of the app, so it also looks once a second whether one is stuck (`marks`), and tells it.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::Duration;

use oxidroid_activity::{Choreographer, Looper, Poll, Priority, Waker, log};

use crate::marks::{Eye, Marks, Told};
use crate::sys;

/// How many are kept: four seconds at 240 a second.
const KEPT: usize = 960;
/// How often the marks are looked at while there is a window, in milliseconds, and while there is none.
const LOOK: (i32, i32) = (1000, 10_000);

#[derive(Default)]
struct Shared {
    ticks: Mutex<VecDeque<Duration>>,
    looks: AtomicBool,
    over: AtomicBool,
}

/// The thread, and its waker if it could be made.
pub struct Watch {
    shared: Arc<Shared>,
    waker: Option<Waker>,
}

impl Watch {
    /// Starts the thread, which looks at `marks` from now on.
    pub fn new(marks: Arc<Marks>) -> Watch {
        let shared = Arc::new(Shared::default());
        let (tx, rx) = mpsc::sync_channel(1);
        let theirs = shared.clone();
        let started = std::thread::Builder::new()
            .name("watch".into())
            .spawn(move || {
                let Some(looper) = Looper::prepare() else {
                    return;
                };
                if tx.send(looper.waker()).is_ok() {
                    watch(&theirs, &looper, &marks);
                }
            });
        if let Err(e) = started {
            log(Priority::Error, &format!("nothing is watched: {e}"));
        }
        Watch {
            shared,
            waker: rx.recv().ok(),
        }
    }

    /// The signals are noted from here on.
    pub fn look(&self) {
        if self.shared.looks.swap(true, Ordering::Relaxed) {
            return;
        }
        self.note().clear();
        self.wake();
    }

    /// Nobody looks.
    pub fn rest(&self) {
        self.shared.looks.store(false, Ordering::Relaxed);
    }

    /// The signals of the last seconds, in order.
    pub fn ticks(&self) -> Vec<Duration> {
        self.note().iter().copied().collect()
    }

    fn note(&self) -> std::sync::MutexGuard<'_, VecDeque<Duration>> {
        let ticks = &self.shared.ticks;
        ticks.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Has the thread look at once: a window came.
    pub fn wake(&self) {
        if let Some(waker) = &self.waker {
            waker.wake();
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.shared.over.store(true, Ordering::Relaxed);
        self.wake();
    }
}

fn watch(shared: &Shared, looper: &Looper, marks: &Marks) {
    let mut choreographer = None;
    let mut asked = false;
    let mut eye = Eye::default();
    let mut looked = Duration::ZERO;
    while !shared.over.load(Ordering::Relaxed) {
        if shared.looks.load(Ordering::Relaxed) && !asked {
            choreographer = choreographer.or_else(|| Choreographer::instance(looper));
            if let Some(choreographer) = &choreographer {
                asked = true;
                choreographer.post_frame();
            }
        }
        // Until the signal asked for, until somebody looks, or for the next look at the marks.
        let _: Poll = looper.poll(if marks.is_up() { LOOK.0 } else { LOOK.1 });
        let now = sys::now();
        if now.saturating_sub(looked) >= Duration::from_millis(900) {
            looked = now;
            for told in eye.look(marks, now) {
                let line = match told {
                    Told::Stuck(words) => oxidroid_ending::stood_still(&words),
                    Told::WentOn(words) => oxidroid_ending::went_on(&words),
                };
                log(Priority::Warn, &line);
                marks.keep(line);
            }
        }
        let Some(at) = choreographer.as_ref().and_then(Choreographer::take_frame) else {
            continue;
        };
        asked = false;
        let mut ticks = shared.ticks.lock().unwrap_or_else(PoisonError::into_inner);
        if ticks.len() == KEPT {
            ticks.pop_front();
        }
        ticks.push_back(Duration::from_nanos(at.unsigned_abs()));
    }
}
