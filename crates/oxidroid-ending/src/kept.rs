//! What a run keeps for the next: a panic, written to a file by the panic hook before the process
//! ends of it, and each time the app found itself standing still.

use std::fmt;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::end::when;

/// A file of this run's, and where those of earlier runs wait to be told.
type Kept = (&'static str, &'static str);
/// The panics.
pub(crate) const PANIC: Kept = ("ending-panic.txt", "ending-panic-before.txt");
/// The times it stood still.
pub(crate) const STOOD: Kept = ("ending-stood.txt", "ending-stood-before.txt");
/// What it said of itself.
pub(crate) const SAID: Kept = ("ending-said.txt", "ending-said-before.txt");
/// How many of one run are kept: an app that stands still again and again fills no phone.
const MOST: usize = 20;
/// Before a line that says it went on.
const WENT_ON: &str = "  ";

/// The app's directory and its build, once [`keep`] has them.
static RUN: OnceLock<(PathBuf, Build)> = OnceLock::new();

/// Which build of the app it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Build {
    /// The app's name, as its user knows it.
    pub name: &'static str,
    /// Its version.
    pub version: &'static str,
    /// What it was built from.
    pub commit: &'static str,
}

impl fmt::Display for Build {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} ({})", self.name, self.version, self.commit)
    }
}

/// From here on every panic of the process, on any thread, is written to a file in `dir`: the
/// thread, the message, the place and the build. The hook that was there runs after it, so this is
/// called after the app has set its own. What an earlier run kept is put aside to be told.
///
/// Called again (each time Android makes the activity) it does nothing more.
pub fn keep(dir: &Path, build: Build) {
    RUN.get_or_init(|| {
        // Of the run before this one alone, which may have said nothing.
        let _ = std::fs::remove_file(dir.join(SAID.1));
        for (now, before) in [PANIC, STOOD, SAID] {
            let _ = std::fs::rename(dir.join(now), dir.join(before));
        }
        let file: PathBuf = dir.join(PANIC.0);
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let thread = std::thread::current();
            let place = info
                .location()
                .map_or_else(|| "an unknown place".to_owned(), ToString::to_string);
            let words = info.payload_as_str().unwrap_or("(no message)");
            write(
                &file,
                &line(build, thread.name().unwrap_or("unnamed"), &place, words),
            );
            before(info);
        }));
        (dir.to_owned(), build)
    });
}

/// What this run is like, for whoever reads how it ended: a way it had to choose on this phone. Told with an ending of this run and
/// never by itself. The words take the place of those before them; nothing before [`keep`].
pub fn says(words: &str) {
    if let Some((dir, _)) = RUN.get() {
        // Not written: the text lacks it.
        let _ = std::fs::write(dir.join(SAID.0), words);
    }
}

/// The app found that it stands still, or did: `words` say what it knows of it. Kept to be
/// told at the next start as a panic is, for a fault that mends itself in silence hides the next.
/// Nothing before [`keep`]; the first twenty of a run are kept. Gives the line back, with its time and
/// the build.
pub fn stood_still(words: &str) -> String {
    note("", words)
}

/// It went on, after what [`stood_still`] said: kept with it, and not counted as another time.
pub fn went_on(words: &str) -> String {
    note(WENT_ON, words)
}

/// How often it stood still, by the lines that were kept.
pub(crate) fn times(kept: &str) -> usize {
    kept.lines().filter(|l| !l.starts_with(WENT_ON)).count()
}

fn note(mark: &str, words: &str) -> String {
    static KEPT: AtomicUsize = AtomicUsize::new(0);
    let Some((dir, build)) = RUN.get() else {
        return words.to_owned();
    };
    let since = std::time::SystemTime::UNIX_EPOCH.elapsed();
    let at = when(since.map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(0)));
    let line = format!("{mark}{at} UTC, {build}: {words}");
    if KEPT.fetch_add(1, Ordering::Relaxed) < MOST {
        write(&dir.join(STOOD.0), &format!("{line}\n"));
    }
    line
}

fn line(build: Build, thread: &str, place: &str, words: &str) -> String {
    let pid = std::process::id();
    format!("{build}, process {pid}, thread {thread}, at {place}: {words}\n")
}

/// Added to what is there: the first panic is the cause of those that follow it.
fn write(file: &Path, line: &str) {
    let opened = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file);
    if let Ok(mut file) = opened {
        let _ = file.write_all(line.as_bytes());
    }
}

/// What earlier runs kept, once.
pub(crate) fn take(dir: &Path, (_, before): Kept) -> Option<String> {
    let path = dir.join(before);
    let text = std::fs::read(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    Some(String::from_utf8_lossy(&text).into_owned())
}
