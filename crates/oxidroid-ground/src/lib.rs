//! An emulated phone on this machine, for trying an app without a phone: the Android of a phone, from an image that Android's own
//! project makes, on [wasmshim](https://github.com/backkem/wasmshim), which runs ARM64 Linux programs in a WebAssembly component.
//!
//! [`Ground::wasmshim`] builds what runs it. [`Ground::make`] makes the phone's file system from the image, and [`Ground::save`]
//! starts the phone once and saves it as it is then, which is what makes each later run short. [`Ground::run`] installs an app
//! there, starts it, does what a [`Script`] says and gives back the pictures it asks for.
//!
//! Everything is below the `target` directory of this workspace: nothing of the phone goes anywhere else, and what it is made of
//! is not to be passed on (`docs/test-ground-licences.md`).

mod build;
mod error;
mod image;
mod machine;
mod script;

use std::fs;
use std::path::{Path, PathBuf};

pub use error::Error;
use image::TRIED;
use machine::{Job, SAVED};
pub use script::Script;
use script::Step;

/// Where a phone is made and run.
#[derive(Clone, Debug)]
pub struct Ground {
    /// Everything built for it lies below.
    target: PathBuf,
}

/// A phone that was made.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Phone {
    /// How many files it has.
    pub files: usize,
    /// Whether it is made of the image that was tried here. Another may start or may not.
    pub tried: bool,
    /// What was looked for in the image and is not there. In the image that was tried, nothing.
    pub missing: Vec<String>,
}

/// What came of an app's run.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Ran {
    /// The pictures the script asked for, as PNG files.
    pub pictures: Vec<PathBuf>,
    /// What the app wrote to Android's log, as a file.
    pub log: PathBuf,
    /// How Android says that the app crashed, if it did.
    pub crash: Option<String>,
}

/// What is typed to a phone that has just started, once Android is up: past the screen that is locked, and a screen that stays on.
const UP: [&str; 3] = [
    "timeout -s KILL 120 logcat -b kernel -m 1 -e sys.boot_completed=1",
    "wm dismiss-keyguard",
    "cmd settings put system screen_off_timeout 2147483647",
];
/// And before it is saved: all apps opened and closed again, so that what this loads is there, and time for it to come to rest.
const REST: [&str; 5] = [
    "toybox sleep 2",
    "cmd input swipe 360 1000 360 300 300",
    "toybox sleep 2",
    "cmd input keyevent 3",
    "toybox sleep 12",
];

impl Ground {
    /// One that keeps everything below `target`, the directory of cargo's for this workspace.
    pub fn new(target: &Path) -> Ground {
        Ground {
            target: target.to_owned(),
        }
    }

    /// Makes the phone from the image `zip`. A phone that was saved goes on only if this one is the same, and is deleted if not.
    /// `say` hears what is being done, as it takes a minute or two.
    ///
    /// # Errors
    /// It is no such image, or one that is packed in a way that is not known here; or the phone's first program does not build.
    pub fn make(&self, zip: &Path, say: &mut dyn FnMut(&str)) -> Result<Phone, Error> {
        let dir = self.phone();
        fs::create_dir_all(&dir).map_err(Error::with(&dir))?;
        let first = self.first()?;
        say("looking whether the image is the one that was tried here");
        let (name, size, sum) = TRIED;
        let there = fs::metadata(zip).map_err(Error::with(zip))?.len();
        let tried = there == size && image::sum(zip)? == sum;
        if !tried {
            say(&format!(
                "this image is another than {name}, and nobody has tried it here: the phone may not start"
            ));
        }
        say("taking the phone's files out of it");
        let (set, partial) = (self.set(), dir.join("set.tar.partial"));
        let made = image::make(zip, &first, &dir.join("super.img.partial"), &partial)?;
        let known = dir.join("set.tar.sha256");
        let same = set.is_file() && fs::read_to_string(&known).is_ok_and(|sum| sum == made.sum);
        if same {
            fs::remove_file(&partial).map_err(Error::with(&partial))?;
        } else {
            let saved = dir.join(SAVED);
            if saved.is_file() {
                fs::remove_file(&saved).map_err(Error::with(&saved))?;
                say("the phone that was saved is of other files, and deleted");
            }
            fs::rename(&partial, &set).map_err(Error::with(&set))?;
            fs::write(&known, &made.sum).map_err(Error::with(&known))?;
        }
        Ok(Phone {
            files: made.files,
            tried,
            missing: made.missing,
        })
    }

    /// Starts the phone and saves it once Android is up, for each later run to go on from. It takes half an hour, and three
    /// gigabytes of memory.
    ///
    /// # Errors
    /// There is no phone, wasmshim is not built, or Android does not start.
    pub fn save(&self, say: &mut dyn FnMut(&str)) -> Result<(), Error> {
        let saved = self.phone().join(SAVED);
        if saved.is_file() {
            fs::remove_file(&saved).map_err(Error::with(&saved))?;
        }
        let job = Job {
            save: true,
            lines: UP
                .iter()
                .chain(&REST)
                .map(|&line| line.to_owned())
                .collect(),
            ..Job::default()
        };
        say("Android starts, in about half an hour");
        self.machine(&job, |answer| {
            if answer.line == 0 {
                well(answer, "Android did not come up")?;
                say("Android is up");
            }
            Ok(())
        })
    }

    /// Installs the app `package` from the file `apk`, starts it and does what `script` says. The phone that was saved goes on for it, as if
    /// new: nothing stays of the run before. If none is saved, that is done first: in one that had just started, an app was paused again
    /// for a while, and touches were lost.
    ///
    /// # Errors
    /// There is no phone, it does not start, or the app cannot be installed or started. An app that crashes later is no error:
    /// [`Ran::crash`].
    pub fn run(
        &self,
        apk: &Path,
        package: &str,
        script: &Script,
        say: &mut dyn FnMut(&str),
    ) -> Result<Ran, Error> {
        const FILE: &str = "/data/local/tmp/app.apk";
        let dir = self.target.join("pictures").join(package);
        fs::create_dir_all(&dir).map_err(Error::with(&dir))?;
        let size = fs::metadata(apk).map_err(Error::with(apk))?.len();
        let sum = image::sum(apk)?;
        if !self.phone().join(SAVED).is_file() {
            say("no phone is saved yet, so that comes first, once for all runs");
            self.save(say)?;
            say("the phone is saved");
        }

        let mut asked: Vec<(Asked, String)> = Vec::new();
        // The partition is the APK and zeros after it, and only the superuser may read it.
        let take = format!(
            "su root toybox head -c {size} /dev/block/by-name/inbox > {FILE}; toybox sha256sum {FILE}"
        );
        asked.push((Asked::Taken, take));
        asked.push((
            Asked::Installed,
            format!("timeout -s KILL 300 pm install -r {FILE}"),
        ));
        // Nothing is to lie over the app, such as what Android tells.
        asked.push((Asked::Anything, "cmd statusbar collapse".to_owned()));
        asked.push((Asked::Started, script::start(package)));
        for step in &script.steps {
            asked.push((Asked::Step(step), step.typed(package)));
        }
        // Of the app that runs now. One that has ended has no number, and what it wrote is told by its crash.
        let log = format!("logcat -d --pid=$(toybox pidof {package})");
        asked.push((Asked::Log, log));
        asked.push((Asked::Crash, "logcat -d -b crash".to_owned()));

        say("the phone that was saved goes on");
        let job = Job {
            inbox: Some(apk),
            lines: asked.iter().map(|(_, line)| line.clone()).collect(),
            ..Job::default()
        };
        let mut ran = Ran {
            pictures: Vec::new(),
            log: dir.join("log.txt"),
            crash: None,
        };
        self.machine(&job, |answer| {
            let output = answer.output.trim();
            let Some((asked, line)) = asked.get(answer.line) else {
                return Ok(());
            };
            match asked {
                Asked::Anything => {}
                Asked::Taken if !output.starts_with(&sum) => {
                    return Err(Error::new(format!(
                        "the phone did not get the app: {output}"
                    )));
                }
                Asked::Taken => {}
                Asked::Installed => {
                    if !output.lines().any(|line| line == "Success") {
                        return Err(Error::new(format!("the app is not installed: {output}")));
                    }
                    say("the app is installed");
                }
                Asked::Started => {
                    let started = output.lines().any(|line| line.trim() == "Status: ok");
                    if !started {
                        return Err(Error::new(format!("the app does not start: {output}")));
                    }
                    say("the app has started");
                }
                Asked::Step(Step::Picture(name)) => {
                    well(answer, "there is no picture")?;
                    let picture = base64(output).filter(|png| png.starts_with(b"\x89PNG"));
                    let picture =
                        picture.ok_or_else(|| Error::new(format!("{name}: no picture")))?;
                    let file = dir.join(format!("{name}.png"));
                    fs::write(&file, picture).map_err(Error::with(&file))?;
                    say(&file.display().to_string());
                    ran.pictures.push(file);
                }
                Asked::Step(_) => well(answer, line)?,
                Asked::Log => {
                    fs::write(&ran.log, &answer.output).map_err(Error::with(&ran.log))?;
                }
                Asked::Crash => {
                    // As Android names the process of one, in Java and in anything else.
                    let marks = [format!(">>> {package} <<<"), format!("Process: {package},")];
                    let ours = marks.iter().any(|mark| output.contains(mark.as_str()));
                    ran.crash = ours.then(|| output.to_owned());
                }
            }
            Ok(())
        })?;
        Ok(ran)
    }
}

/// What a line that is typed to the phone is for.
#[derive(Clone, Copy, Debug)]
enum Asked<'a> {
    /// How it ends matters to nobody.
    Anything,
    Taken,
    Installed,
    Started,
    Step(&'a Step),
    Log,
    Crash,
}

/// An answer that says that all went well; `what` is said if not.
fn well(answer: &machine::Answer, what: &str) -> Result<(), Error> {
    match answer.status {
        0 => Ok(()),
        status => {
            let output = answer.output.trim();
            Err(Error::new(format!(
                "{what}: it ended with {status}: {output}"
            )))
        }
    }
}

/// The bytes of a text in base 64, as RFC 4648 has it, in lines or not.
fn base64(text: &str) -> Option<Vec<u8>> {
    let signs = text.bytes().filter(|sign| !sign.is_ascii_whitespace());
    let signs: Vec<u8> = signs.collect();
    let whole = signs.len().is_multiple_of(4);
    let signs = signs
        .strip_suffix(b"==")
        .or(signs.strip_suffix(b"="))
        .unwrap_or(&signs);
    let (mut bytes, mut held, mut bits) = (Vec::with_capacity(signs.len() * 3 / 4), 0u32, 0);
    for sign in signs {
        let six = match sign {
            b'A'..=b'Z' => sign - b'A',
            b'a'..=b'z' => sign - b'a' + 26,
            b'0'..=b'9' => sign - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        held = held << 6 | u32::from(six);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((held >> bits) as u8);
        }
    }
    whole.then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::base64;

    #[test]
    fn base_64_is_read() {
        // RFC 4648's own.
        for (text, bytes) in [
            ("", ""),
            ("Zg==", "f"),
            ("Zm8=", "fo"),
            ("Zm9v", "foo"),
            ("Zm9v\nYmFy\n", "foobar"),
        ] {
            assert_eq!(base64(text).unwrap(), bytes.as_bytes());
        }
        assert_eq!(base64("+/8="), Some(vec![0xfb, 0xff]));
        for text in ["Zg", "Z===", "Zm9v!mFy", "cannot open"] {
            assert_eq!(base64(text), None, "{text}");
        }
    }
}
