//! What a thread is at, marked where another can read it, so that one that is stuck inside a call is
//! told by the other while it still is. A mark is one atomic and takes no lock, and what was touched last
//! is locked only while it is written: whoever is stuck holds nothing the reader needs. Pure: the host
//! brings the times.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

/// This long at one thing is no work any more, but waiting for what does not come.
const LONG: Duration = Duration::from_secs(2);
/// How many lines of a run are kept to be shared.
const MOST: usize = 20;

macro_rules! words {
    ($(#[$doc:meta])* $name:ident { $($(#[$of:meta])* $case:ident = $words:literal,)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($(#[$of])* $case,)* }

        impl $name {
            #[allow(dead_code, reason = "only a step is read back from its number")]
            const ALL: &'static [$name] = &[$($name::$case),*];

            /// It in a few words.
            pub fn words(self) -> &'static str {
                match self { $($name::$case => $words,)* }
            }
        }
    };
}

words! {
    /// What a thread is at. Whatever may block has one of its own.
    Step {
        /// Nothing: the app thread is in its looper's poll, the main thread in Android's.
        Rest = "at rest",
        /// The interface: the state, the layout, the picture.
        Interface = "the interface",
        /// The events taken from the input queue and given back.
        Events = "the input queue",
        /// The picture into pixels, by all the raster threads.
        Raster = "the raster threads",
        /// A buffer of the window's, to draw into.
        Buffer = "a buffer of the window's",
        /// The buffer handed to the display.
        Post = "the buffer's way to the display",
        /// Android told of the window's rate, or a window or a queue given back to it.
        Android = "a call of Android's",
        /// A command of the main thread's taken, or acknowledged.
        Command = "the main thread's commands",
        /// Main: Android's framework asked, through Java.
        Java = "a call into Java",
        /// Main: until the app thread has drawn.
        Drawn = "the app thread, to draw",
        /// Main: until the app thread has let the window go.
        WindowGone = "the app thread, to let the window go",
        /// Main: until the app thread has let the input queue go.
        QueueGone = "the app thread, to let the input queue go",
        /// Main: until the app thread has begun or ended.
        Thread = "the app thread, to begin or to end",
    }
}

words! {
    /// What the user did.
    Did {
        /// A finger came.
        Down = "a finger down",
        /// It moved.
        Move = "a finger moved",
        /// It left.
        Up = "a finger up",
        /// Android took the gesture away.
        Cancel = "a gesture taken away",
        /// Something with more fingers than one.
        Fingers = "more than one finger",
        /// The system's way back.
        Back = "the way back",
        /// A key.
        Key = "a key",
        /// Anything else.
        Other = "another event",
    }
}

/// A small number and a time in milliseconds in one atomic, so that they are read together.
#[derive(Debug, Default)]
struct Mark(AtomicU64);

impl Mark {
    fn set(&self, a: u8, now: Duration) {
        let ms = u64::try_from(now.as_millis()).unwrap_or(0) & (u64::MAX >> 8);
        self.0.store(u64::from(a) << 56 | ms, Ordering::Relaxed);
    }
}

fn unpack(mark: u64) -> (usize, Duration) {
    let since = Duration::from_millis(mark & (u64::MAX >> 8));
    (usize::from(mark.to_be_bytes()[0]), since)
}

/// What the user did last: where, and whether the card of the last ending lay over it.
#[derive(Clone, Copy, Debug)]
struct Touched {
    did: Did,
    place: &'static str,
    card: bool,
    at: Duration,
}

/// The threads that are marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    /// The app thread.
    App,
    /// Android's main thread, while it is in this app's own code.
    Main,
}

/// The marks of one activity's threads, and what was told of them.
#[derive(Debug, Default)]
pub struct Marks {
    app: Mark,
    main: Mark,
    did: Mutex<Option<Touched>>,
    /// Whether there is a window.
    up: AtomicBool,
    both: AtomicU32,
    lost: AtomicU32,
    stuck: AtomicU32,
    lines: Mutex<Vec<String>>,
}

/// The kinds of standing still, each counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The looper named something else in a poll in which the display's signal had come.
    Both,
    /// A frame that was asked for did not come.
    Lost,
    /// A thread did not come back from a call.
    Stuck,
}

impl Marks {
    /// `who` is at `step` from `now` on.
    pub fn at(&self, who: Who, step: Step, now: Duration) {
        let mark = match who {
            Who::App => &self.app,
            Who::Main => &self.main,
        };
        mark.set(step as u8, now);
    }

    /// The user did something at `place`, in the words of `App::place`; `card`: the card of the last
    /// ending lay over it.
    pub fn did(&self, did: Did, (place, card): (&'static str, bool), at: Duration) {
        let touched = Touched {
            did,
            place,
            card,
            at,
        };
        *self.did.lock().unwrap_or_else(PoisonError::into_inner) = Some(touched);
    }

    /// The window came, or went.
    pub fn window(&self, up: bool) {
        self.up.store(up, Ordering::Relaxed);
    }

    /// Whether there is one.
    pub fn is_up(&self) -> bool {
        self.up.load(Ordering::Relaxed)
    }

    /// What the user did last, and how long before `now`.
    pub fn last_done(&self, now: Duration) -> String {
        let touched = *self.did.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(Touched {
            did,
            place,
            card,
            at,
        }) = touched
        else {
            return "nothing touched yet".to_owned();
        };
        format!(
            "last touched: {}, {:.1} s before, on {place}{}",
            did.words(),
            now.saturating_sub(at).as_secs_f64(),
            match card {
                true => ", the card of the last ending over it",
                false => "",
            }
        )
    }

    /// One more of a kind.
    pub fn count(&self, kind: Kind) {
        let count = match kind {
            Kind::Both => &self.both,
            Kind::Lost => &self.lost,
            Kind::Stuck => &self.stuck,
        };
        count.fetch_add(1, Ordering::Relaxed);
    }

    /// The counts in a line.
    pub fn counts(&self) -> String {
        let [both, lost, stuck] =
            [&self.both, &self.lost, &self.stuck].map(|n| n.load(Ordering::Relaxed));
        format!("Both at once {both}, no frame {lost}, stuck {stuck}")
    }

    /// Keeps a line to be shared: the first twenty of a run.
    pub fn keep(&self, line: String) {
        let mut lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);
        if lines.len() < MOST {
            lines.push(line);
        }
    }

    /// The counts and the lines kept, as text.
    pub fn text(&self) -> String {
        let mut text = self.counts();
        for line in &*self.lines.lock().unwrap_or_else(PoisonError::into_inner) {
            text.push('\n');
            text.push_str(line);
        }
        text
    }
}

/// What a look found, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// A thread does not come back from a call.
    Stuck(String),
    /// One of which that was told came back.
    WentOn(String),
}

/// Who looks at the marks: about once a second, on a thread that waits for none of those marked.
#[derive(Debug, Default)]
pub struct Eye {
    /// The marks at the last look, and whether each was told as stuck.
    seen: [(u64, bool); 2],
}

impl Eye {
    /// What is to be told: a thread that was at the same thing at the last look and has been for two
    /// seconds, and one told so that went on.
    pub fn look(&mut self, marks: &Marks, now: Duration) -> Vec<Told> {
        let mut lines = Vec::new();
        let threads = [
            ("the app thread", &marks.app),
            ("the main thread", &marks.main),
        ];
        for ((name, mark), seen) in threads.into_iter().zip(&mut self.seen) {
            let (last, told) = *seen;
            let mark = mark.0.load(Ordering::Relaxed);
            let (step, since) = unpack(last);
            let step = Step::ALL.get(step).copied().unwrap_or(Step::Rest);
            let long = now.saturating_sub(since);
            let secs = long.as_secs_f64();
            if mark != last {
                if told {
                    let words = step.words();
                    let line = format!("{name} went on, after {secs:.1} s at {words}");
                    lines.push(Told::WentOn(line));
                }
                *seen = (mark, false);
            } else if !told && step != Step::Rest && long >= LONG {
                marks.count(Kind::Stuck);
                lines.push(Told::Stuck(format!(
                    "{name} is stuck, for {secs:.1} s, at {}; {}; {}",
                    step.words(),
                    marks.last_done(now),
                    marks.counts()
                )));
                seen.1 = true;
            }
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    #[test]
    fn a_thread_that_is_stuck_is_told_once_and_once_more_when_it_goes_on() {
        let (marks, mut eye) = (Marks::default(), Eye::default());
        marks.did(Did::Up, ("a call, its tools open", true), ms(9_500));
        marks.at(Who::App, Step::Buffer, ms(10_000));
        assert!(eye.look(&marks, ms(10_500)).is_empty());
        assert!(eye.look(&marks, ms(11_500)).is_empty(), "not long yet");
        assert_eq!(eye.look(&marks, ms(12_500)), [Told::Stuck("the app thread is stuck, for 2.5 s, at a buffer of the window's; last touched: a finger up, 3.0 s before, on a call, its tools open, the card of the last ending over it; Both at once 0, no frame 0, stuck 1".into())]
        );
        assert!(eye.look(&marks, ms(13_500)).is_empty(), "once");
        marks.at(Who::App, Step::Rest, ms(14_000));
        assert_eq!(
            eye.look(&marks, ms(14_500)),
            [Told::WentOn(
                "the app thread went on, after 4.5 s at a buffer of the window's".into()
            )]
        );
        assert!(eye.look(&marks, ms(20_000)).is_empty(), "at rest for ever");
    }

    #[test]
    fn who_works_or_has_only_just_been_seen_is_not_stuck() {
        let (marks, mut eye) = (Marks::default(), Eye::default());
        // The same step again and again, each anew.
        for i in 0..10 {
            marks.at(Who::App, Step::Interface, ms(1_000 + i * 1_000));
            assert!(eye.look(&marks, ms(1_900 + i * 1_000)).is_empty());
        }
        marks.at(Who::App, Step::Rest, ms(11_000));
        // The process was frozen at the start of a step: the time went by, the thread did not run.
        marks.at(Who::Main, Step::Java, ms(20_000));
        assert!(eye.look(&marks, ms(90_000)).is_empty());
        assert_eq!(eye.look(&marks, ms(91_000)).len(), 1);
    }

    #[test]
    fn a_mark_comes_back_as_it_was_set() {
        let mark = Mark::default();
        for (a, step) in Step::ALL.iter().enumerate() {
            assert_eq!(*step as usize, a);
            mark.set(*step as u8, ms(123_456_789_012));
            let found = unpack(mark.0.load(Ordering::Relaxed));
            assert_eq!(found, (a, ms(123_456_789_012)));
        }
    }
}
