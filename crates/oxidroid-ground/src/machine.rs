//! The phone as a machine: started by wasmshim's runner, and typed to.
//!
//! On a build of Android for developers the console is a shell. All that is wanted of the phone is typed there, a line for each
//! thing: each waits for the one before it, so no line needs a time. Before and after each the console says its number, which is how
//! what it wrote is told apart from all else.

use std::ffi::OsString;
use std::fs::File;
use std::io::{BufRead as _, BufReader, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use crate::Ground;
use crate::build::Node;
use crate::error::Error;
use crate::script::SCREEN;

const BEGIN: &str = "@@begin ";
const END: &str = "@@end ";
/// Written by the phone where it is to be saved.
const SAVE: &str = "@@save";
/// The name of the saved phone, in its directory.
pub(crate) const SAVED: &str = "saved";
/// The first program, as `init` is told to find the hardware by the name `cutf_cvm`, which is the image's own for it.
const FIRST: &str = "/first-stage";

/// What the boot loader of a phone tells Android of the hardware.
const HARDWARE: [&str; 12] = [
    "androidboot.hardware=cutf_cvm",
    "androidboot.boot_devices=pci0000:00/0000:00:05.0",
    "androidboot.vendor.apex.com.android.hardware.keymint=com.android.hardware.keymint.rust_nonsecure",
    // A screen and no GPU: the system's OpenGL over a Vulkan that draws by the processor.
    "androidboot.hardware.egl=angle",
    "androidboot.hardware.vulkan=pastel",
    "androidboot.hardware.gralloc=minigbm",
    "androidboot.hardware.hwcomposer=ranchu",
    "androidboot.hardware.hwcomposer.mode=client",
    "androidboot.hardware.hwcomposer.display_finder_mode=drm",
    "androidboot.hardware.guest_disable_renderer_preload=true",
    "androidboot.opengles.version=196609",
    "androidboot.lcd_density=320",
];

/// What says in the kernel's log that Android has given up.
const LOST: [&str; 3] = [
    "*** FATAL EXCEPTION IN SYSTEM PROCESS",
    "Watchdog: ",
    "Kernel panic",
];
/// Its processor is compiled before the first word of the first run. That took seconds on a machine of today, and may take long on a small one.
const FIRST_WORD: Duration = Duration::from_secs(60 * 60);
/// A phone that says nothing for so long has stopped.
const QUIET: Duration = Duration::from_secs(20 * 60);
/// Nothing that is done here takes so long.
const LONGEST: Duration = Duration::from_secs(3 * 60 * 60);

/// What a phone is started for.
#[derive(Clone, Debug, Default)]
pub(crate) struct Job<'a> {
    /// It starts, is saved after the last line, and ends. Without this the saved one goes on.
    pub(crate) save: bool,
    /// A file that the phone finds as a partition of its disk, `inbox`.
    pub(crate) inbox: Option<&'a Path>,
    /// What is typed, one line after another.
    pub(crate) lines: Vec<String>,
}

/// What the phone answered to a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Answer {
    /// Which line, from zero.
    pub(crate) line: usize,
    /// How it ended: zero is well.
    pub(crate) status: i32,
    pub(crate) output: String,
}

impl Ground {
    /// Whether all is there for a run.
    ///
    /// # Errors
    /// What is not there yet, and which command makes it.
    pub fn ready(&self) -> Result<(), Error> {
        for file in [
            self.runner(),
            self.node(Node::Fast),
            self.node(Node::Saving),
        ] {
            if !file.is_file() {
                let why = "is not built: `cargo oxidroid wasmshim DIR`";
                return Err(Error::at(&file, why));
            }
        }
        let set = self.set();
        match set.is_file() {
            true => Ok(()),
            false => {
                let why = "there is no phone yet: `cargo oxidroid phone IMAGE.zip`";
                Err(Error::at(&set, why))
            }
        }
    }

    /// Starts the phone for `job`, and hands each answer to `heard` when it comes. The phone is stopped after the last one, or
    /// when `heard` finds something wrong.
    pub(crate) fn machine(
        &self,
        job: &Job,
        mut heard: impl FnMut(&Answer) -> Result<(), Error>,
    ) -> Result<(), Error> {
        self.ready()?;
        let runner = self.runner();
        let node = if job.save { Node::Saving } else { Node::Fast };
        let node = self.node(node);
        let set = self.set();
        let mut command = Command::new(&runner);
        command.args(arguments(job, &node, &set, &self.phone()));
        // What it compiles is kept with all else, and not in the user's own cache.
        command.env("LINUX_RUN_CACHE", self.shim().join("compiled"));
        command.stdin(Stdio::null());
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        let child = command.spawn().map_err(Error::with(&runner))?;
        let mut child = Stopped(child);
        let (to, from) = channel();
        let console = self.phone().join("console.txt");
        let log = self.phone().join("log.txt");
        follow(child.0.stdout.take(), &console, true, to.clone())?;
        follow(child.0.stderr.take(), &log, false, to)?;
        listen(&from, job, &mut heard).map_err(|why| {
            let (console, log) = (console.display(), log.display());
            Error::new(format!(
                "{why}\nWhat the phone said: {console}, and its log: {log}"
            ))
        })?;
        if !job.save {
            return Ok(());
        }
        let status = child.0.wait().map_err(Error::with(&runner))?;
        match status.success() && self.phone().join(SAVED).is_file() {
            true => Ok(()),
            false => Err(Error::at(
                &log,
                "the phone was not saved; its last lines say why",
            )),
        }
    }
}

/// A program that does not go on without this one.
struct Stopped(Child);

impl Drop for Stopped {
    fn drop(&mut self) {
        // One that has ended by itself is not there to be stopped.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The runner's arguments: its own, the node, the node's, and the phone's first program.
fn arguments(job: &Job, node: &Path, set: &Path, phone: &Path) -> Vec<OsString> {
    let mut all: Vec<OsString> = vec!["--image".into(), set.into()];
    all.extend(["--checkpoint-dir".into(), phone.into()]);
    if let Some(inbox) = job.inbox {
        let mut name = OsString::from("inbox=");
        name.push(inbox);
        all.extend(["--disk-load".into(), name]);
    }
    all.push(node.into());
    let mut more = |words: &[&str]| all.extend(words.iter().map(OsString::from));
    // The machine itself. A saved one goes on only in one that is the same.
    let (width, height) = SCREEN;
    more(&["--drm", &format!("{width}x{height}@15")]);
    more(&["--touch", &format!("{width}x{height}"), "--keys"]);
    more(&["--disk", "frp=512K,inbox=1G", "--ns-per-insn", "0.1"]);
    for said in HARDWARE {
        more(&["--bootconfig", said]);
    }
    // All of the kernel's log, which Android's first steps write to.
    more(&["--console-loglevel", "8"]);
    if job.save {
        let to = format!("/checkpoint/{SAVED}");
        more(&[
            "--checkpoint-on",
            SAVE,
            "--checkpoint-out",
            &to,
            "--checkpoint-stop",
        ]);
    }
    let last = job.lines.len().checked_sub(1).filter(|_| job.save);
    for (at, line) in job.lines.iter().enumerate() {
        more(&[
            "--type",
            &format!("0={}", typed(at, line, last == Some(at))),
        ]);
    }
    match job.save {
        true => more(&[FIRST, "data=tmpfs"]),
        false => more(&["--restore", &format!("/checkpoint/{SAVED}")]),
    };
    all
}

/// What is typed for a line, its number said before and after it; and the phone saved right after it if `save`.
fn typed(at: usize, line: &str, save: bool) -> String {
    // The shell reads its next line itself, so what it starts is to read nothing.
    let line = format!("echo {BEGIN}{at}; {{ {line}; }} </dev/null 2>&1; echo {END}{at} $?");
    let line = match save {
        // The phone is saved in this short sleep, and reads its next line, another run's, when that ends.
        true => format!("{line}; echo {SAVE}; toybox sleep 0.3"),
        false => line,
    };
    // The node takes a backslash as the beginning of a sign that cannot be typed.
    line.replace('\\', "\\\\")
}

/// Hands on each line of `from`, and keeps them in `file`.
fn follow(
    from: Option<impl Read + Send + 'static>,
    file: &Path,
    console: bool,
    to: Sender<(bool, String)>,
) -> Result<(), Error> {
    let mut kept = File::create(file).map_err(Error::with(file))?;
    let mut from = BufReader::new(from.ok_or_else(|| Error::at(file, "nothing to read"))?);
    std::thread::spawn(move || {
        let mut line = Vec::new();
        while from
            .read_until(b'\n', &mut line)
            .is_ok_and(|count| count > 0)
        {
            // What is only kept for people is no reason to stop.
            let _ = kept.write_all(&line);
            let text = String::from_utf8_lossy(&line);
            let text = text.trim_end_matches(['\n', '\r']).to_owned();
            if to.send((console, text)).is_err() {
                break;
            }
            line.clear();
        }
    });
    Ok(())
}

/// Hears the phone out: until its last answer, or, if it is to be saved, until it ends.
fn listen(
    from: &Receiver<(bool, String)>,
    job: &Job,
    heard: &mut impl FnMut(&Answer) -> Result<(), Error>,
) -> Result<(), Error> {
    let start = Instant::now();
    let mut answers = Answers::default();
    let mut last = String::new();
    loop {
        if start.elapsed() > LONGEST {
            return Err(Error::new(format!(
                "the phone is not done after {} hours",
                LONGEST.as_secs() / 3600
            )));
        }
        let quiet = if last.is_empty() { FIRST_WORD } else { QUIET };
        let (console, line) = match from.recv_timeout(quiet) {
            Ok(line) => line,
            Err(RecvTimeoutError::Timeout) => {
                let minutes = quiet.as_secs() / 60;
                return Err(Error::new(format!(
                    "the phone said nothing for {minutes} minutes"
                )));
            }
            Err(RecvTimeoutError::Disconnected) if job.save && answers.next == job.lines.len() => {
                return Ok(());
            }
            Err(RecvTimeoutError::Disconnected) => {
                return Err(Error::new(format!("the phone ended too early: {last}")));
            }
        };
        if !console && let Some(lost) = LOST.iter().find(|lost| line.contains(*lost)) {
            return Err(Error::new(format!("Android has given up: {lost}")));
        }
        if console && let Some(answer) = answers.hear(&line) {
            heard(&answer)?;
            if !job.save && answers.next == job.lines.len() {
                return Ok(());
            }
        }
        if !line.is_empty() {
            last = line;
        }
    }
}

/// What the console says, taken apart into answers.
#[derive(Debug, Default)]
struct Answers {
    /// The line that is answered next, or now.
    next: usize,
    /// What was written since its beginning.
    now: Option<String>,
}

impl Answers {
    /// Hears a line, which may be the end of an answer.
    fn hear(&mut self, line: &str) -> Option<Answer> {
        if line
            .strip_prefix(BEGIN)
            .is_some_and(|at| at.parse() == Ok(self.next))
        {
            self.now = Some(String::new());
            return None;
        }
        let output = self.now.as_mut()?;
        // Something that ends without a new line has its end on the same one.
        if let Some((rest, end)) = line.rsplit_once(END)
            && let Some((at, status)) = end.split_once(' ')
            && at.parse() == Ok(self.next)
            && let Ok(status) = status.parse()
        {
            output.push_str(rest);
            let output = self.now.take().unwrap_or_default();
            let line = self.next;
            self.next += 1;
            return Some(Answer {
                line,
                status,
                output,
            });
        }
        output.push_str(line);
        output.push('\n');
        None
    }
}

/// Where a phone's files are.
impl Ground {
    pub(crate) fn phone(&self) -> PathBuf {
        self.target.join("phone")
    }

    pub(crate) fn set(&self) -> PathBuf {
        self.phone().join("set.tar")
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::mpsc::channel;

    use super::{Answer, Job, arguments, listen, typed};
    use crate::error::Error;

    fn words(job: &Job) -> Vec<String> {
        let all = arguments(job, Path::new("node"), Path::new("set"), Path::new("phone"));
        all.into_iter()
            .map(|word| word.into_string().unwrap())
            .collect()
    }

    #[test]
    fn a_saved_phone_goes_on_in_the_same_machine() {
        let lines = vec!["one".to_owned(), "two".to_owned()];
        let save = Job {
            save: true,
            lines: lines.clone(),
            ..Job::default()
        };
        let on = Job {
            inbox: Some(Path::new("a.apk")),
            lines,
            ..Job::default()
        };
        let [save, on] = [save, on].map(|job| words(&job));
        let machine = |words: &[String]| {
            let from = words.iter().position(|word| word == "--drm").unwrap();
            let to = words
                .iter()
                .position(|word| word == "--console-loglevel")
                .unwrap();
            words[from..to].to_vec()
        };
        assert_eq!(machine(&save), machine(&on));
        assert_eq!(save[save.len() - 2..], ["/first-stage", "data=tmpfs"]);
        assert_eq!(on[on.len() - 2..], ["--restore", "/checkpoint/saved"]);
        assert_eq!(
            on[4..9],
            ["--disk-load", "inbox=a.apk", "node", "--drm", "720x1280@15"]
        );
        let typed: Vec<&String> = save.iter().filter(|word| word.starts_with("0=")).collect();
        assert!(!typed[0].contains("@@save") && typed[1].contains("; echo @@save; "));
    }

    #[test]
    fn a_line_is_typed_between_its_numbers() {
        assert_eq!(
            typed(3, r"echo a\b", false),
            r"echo @@begin 3; { echo a\\b; } </dev/null 2>&1; echo @@end 3 $?"
        );
    }

    /// What is heard when the phone writes `said` on its console and `log` in its log, and ends.
    fn heard(said: &str, log: &str, save: bool) -> (Vec<Answer>, Result<(), Error>) {
        let (to, from) = channel();
        for (console, lines) in [(false, log), (true, said)] {
            for line in lines.lines() {
                to.send((console, line.to_owned())).unwrap();
            }
        }
        drop(to);
        let job = Job {
            save,
            lines: vec![String::new(); 2],
            ..Job::default()
        };
        let mut all = Vec::new();
        let done = listen(&from, &job, &mut |answer: &Answer| {
            all.push(answer.clone());
            match answer.status {
                0 | 1 => Ok(()),
                status => Err(Error::new(status.to_string())),
            }
        });
        (all, done)
    }

    #[test]
    fn answers_are_told_apart() {
        let said =
            "[a word before]\n@@begin 0\none\n\n@@end 0 0\n@@begin 1\nno new line@@end 1 1\n";
        let (answers, done) = heard(said, "@@begin 0\n", false);
        done.unwrap();
        let answer = |line, status, output: &str| Answer {
            line,
            status,
            output: output.to_owned(),
        };
        assert_eq!(
            answers,
            [answer(0, 0, "one\n\n"), answer(1, 1, "no new line")]
        );

        let (_, early) = heard("@@begin 0\n@@end 0 0\n@@begin 1\nthe last\n", "", false);
        assert!(
            early
                .unwrap_err()
                .to_string()
                .ends_with("too early: the last")
        );
        let (_, early) = heard("@@begin 0\n@@end 0 0\n", "", true);
        early.unwrap_err();
        heard(&format!("{said}@@save\n"), "", true).1.unwrap();

        let (answers, wrong) = heard("@@begin 0\n@@end 0 137\n@@begin 1\n@@end 1 0\n", "", false);
        assert_eq!(
            (answers.len(), wrong.unwrap_err().to_string().as_str()),
            (1, "137")
        );
        let (_, lost) = heard("", "[ 1.0] Watchdog: x\n", false);
        assert!(
            lost.unwrap_err()
                .to_string()
                .starts_with("Android has given up")
        );
    }
}
