//! What happens to the phone while an app runs, as a file says it: a line for each thing, one after another.

use crate::error::Error;

/// The screen of the phone, in pixels.
pub(crate) const SCREEN: (u32, u32) = (720, 1280);

/// What happens, in its order.
///
/// ```
/// let script = oxidroid_ground::Script::read("
///     wait 2000        # two seconds, by the phone's clock
///     picture begun    # written as begun.png
///     tap 360 640      # a finger, in pixels from the top left corner; the screen has 720 by 1280
///     swipe 360 1000 360 300 200  # from one place to another in 200 milliseconds
///     key back         # or home, power, volume-up, volume-down
///     start            # the app once more, as by its icon
/// ")?;
/// assert!(oxidroid_ground::Script::read("tap 720 0").is_err());
/// # Ok::<(), oxidroid_ground::Error>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Script {
    pub(crate) steps: Vec<Step>,
}

/// One thing that happens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// So many milliseconds go by.
    Wait(u32),
    Tap([u32; 2]),
    /// From, to, and in how many milliseconds.
    Swipe([u32; 2], [u32; 2], u32),
    /// A key, by Android's number for it.
    Key(u32),
    /// The screen is written down under this name.
    Picture(String),
    /// The app is started, or comes to the front.
    Start,
}

impl Script {
    /// Reads a script. What follows a `#` in a line is for people.
    ///
    /// # Errors
    /// A line says nothing that can happen; which line, and what can.
    pub fn read(text: &str) -> Result<Script, Error> {
        let mut steps = Vec::new();
        for (line, text) in (1..).zip(text.lines()) {
            let text = text.split('#').next().unwrap_or_default();
            let words: Vec<&str> = text.split_whitespace().collect();
            if words.is_empty() {
                continue;
            }
            let step = Step::read(&words).ok_or_else(|| {
                let (width, height) = SCREEN;
                Error::new(format!(
                    "line {line} of the script, `{}`: there are `wait MS`, `tap X Y`, `swipe X Y X Y MS`, `key back|home|power|\
                     volume-up|volume-down`, `picture NAME` and `start`; the screen has {width} by {height} pixels",
                    words.join(" ")
                ))
            })?;
            steps.push(step);
        }
        Ok(Script { steps })
    }
}

impl Step {
    fn read(words: &[&str]) -> Option<Step> {
        let at = |x: &str, y: &str| {
            let place = [x.parse().ok()?, y.parse().ok()?];
            (place[0] < SCREEN.0 && place[1] < SCREEN.1).then_some(place)
        };
        Some(match words {
            ["wait", time] => Step::Wait(time.parse().ok()?),
            ["tap", x, y] => Step::Tap(at(x, y)?),
            ["swipe", x, y, to_x, to_y, time] => {
                Step::Swipe(at(x, y)?, at(to_x, to_y)?, time.parse().ok()?)
            }
            ["key", name] => Step::Key(match *name {
                "home" => 3,
                "back" => 4,
                "volume-up" => 24,
                "volume-down" => 25,
                "power" => 26,
                _ => return None,
            }),
            ["picture", name] => {
                let fits = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
                name.chars()
                    .all(fits)
                    .then(|| Step::Picture((*name).to_owned()))?
            }
            ["start"] => Step::Start,
            _ => return None,
        })
    }

    /// What is typed to the phone for it, whose app is `package`.
    pub(crate) fn typed(&self, package: &str) -> String {
        match self {
            Step::Wait(time) => format!("toybox sleep {}.{:03}", time / 1000, time % 1000),
            Step::Tap([x, y]) => format!("cmd input tap {x} {y}"),
            Step::Swipe([x, y], [to_x, to_y], time) => {
                format!("cmd input swipe {x} {y} {to_x} {to_y} {time}")
            }
            Step::Key(key) => format!("cmd input keyevent {key}"),
            Step::Picture(_) => {
                const FILE: &str = "/data/local/tmp/picture.png";
                format!("screencap -p {FILE} && toybox base64 {FILE}")
            }
            Step::Start => start(package),
        }
    }
}

/// Starts an app as its icon does, and waits until Android has its window. What an app draws by itself may be on the screen a little
/// later, so a script waits before its first picture. The time is the phone's, which runs slower than ours. Its first
/// screen is asked for by itself: `am start` alone wants more of a manifest than an icon does.
pub(crate) fn start(package: &str) -> String {
    const ICON: &str = "-a android.intent.action.MAIN -c android.intent.category.LAUNCHER";
    let screen =
        format!("cmd package resolve-activity --brief {ICON} {package} | toybox tail -n 1");
    format!("timeout -s KILL 60 am start -W {ICON} -n $({screen})")
}

#[cfg(test)]
mod tests {
    use super::{Script, Step};

    #[test]
    fn a_script_is_what_happens() {
        let script =
            Script::read("\n# nothing\ntap 1 2 # there\nwait 1500\npicture a-1\nkey back\n");
        let steps = script.unwrap().steps;
        assert_eq!(
            steps,
            [
                Step::Tap([1, 2]),
                Step::Wait(1500),
                Step::Picture("a-1".into()),
                Step::Key(4)
            ]
        );
        assert_eq!(steps[1].typed("a.b"), "toybox sleep 1.500");
        for line in [
            "tap 1",
            "tap 0 1280",
            "key x",
            "picture ../a",
            "wait -1",
            "stop",
        ] {
            let why = Script::read(&format!("wait 1\n{line}")).unwrap_err();
            assert!(why.to_string().starts_with("line 2 "), "{why}");
        }
    }
}
