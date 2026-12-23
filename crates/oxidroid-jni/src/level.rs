//! Android's API levels: what a binding says of the member it calls (the level it was added at),
//! and what the device says of itself, read once. A member newer than the device is refused in
//! words before it is looked up ([`Method::since`](crate::Method::since)), never called.

use core::fmt;
use std::sync::OnceLock;

use crate::class::{Class, ClassCell, Field};
use crate::{Env, Object};

/// An API level, major and minor (`37.2`): what a member was added at, and what
/// `Build.VERSION.SDK_INT_FULL` says a device is. Ordered as Android orders them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Level {
    major: u16,
    minor: u16,
}

impl Level {
    /// The level `major.minor` (`Level::new(34, 0)` is API level 34).
    pub const fn new(major: u16, minor: u16) -> Self {
        Self { major, minor }
    }

    /// The major level: `Build.VERSION.SDK_INT`.
    pub const fn major(self) -> u16 {
        self.major
    }

    /// The minor level: 0 for a level with none.
    pub const fn minor(self) -> u16 {
        self.minor
    }

    /// The level `Build.VERSION.SDK_INT_FULL` says: `major * 100000 + minor`. `None` for a
    /// number of no level.
    pub fn from_full(full: i32) -> Option<Self> {
        let full = u32::try_from(full).ok()?;
        Some(Self {
            major: u16::try_from(full / 100_000).ok()?,
            minor: u16::try_from(full % 100_000).ok()?,
        })
    }
}

impl fmt::Display for Level {
    /// `34` for a level with no minor, `37.2` for one with.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.minor == 0 {
            write!(f, "{}", self.major)
        } else {
            write!(f, "{}.{}", self.major, self.minor)
        }
    }
}

/// What a device at `device` says of a member added at `since`: `None` when it has it, else
/// the refusal's words, naming `what`.
pub(crate) fn refusal(what: &str, since: Level, device: Level) -> Option<String> {
    (device < since).then(|| {
        format!("{what} was added in API level {since}; this device is at API level {device}")
    })
}

/// `android.os.Build$VERSION`, read by the runtime only.
#[repr(transparent)]
struct BuildVersion(Object);

// SAFETY: `#[repr(transparent)]` over `Object`, its superclass; its own cell; never handed to a
// user (no reference of this type is made: only its static fields are read).
unsafe impl Class for BuildVersion {
    const NAME: &'static str = "android/os/Build$VERSION";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(BuildVersion::NAME);
        &CELL
    }
}

/// The device's level, once read: `None` where there is no `android.os.Build` (a bare ART, a
/// host's JVM), where nothing is refused for its level.
static DEVICE: OnceLock<Option<Level>> = OnceLock::new();

/// The level of the device this runs on, read once from `android.os.Build$VERSION`:
/// `SDK_INT_FULL` where it is (36.1 and later), else `SDK_INT` with no minor. `None` where the
/// runtime has no `android.os.Build`.
pub fn device_level(env: &mut Env<'_>) -> Option<Level> {
    if let Some(level) = DEVICE.get() {
        return *level;
    }
    let level = read(env);
    *DEVICE.get_or_init(|| level)
}

fn read(env: &mut Env<'_>) -> Option<Level> {
    static SDK_INT: Field = Field::new("SDK_INT");
    static SDK_INT_FULL: Field = Field::new("SDK_INT_FULL");
    let major: i32 = env.get_static_field::<BuildVersion, i32>(&SDK_INT).ok()?;
    match env.get_static_field::<BuildVersion, i32>(&SDK_INT_FULL) {
        Ok(full) => Level::from_full(full),
        // Before 36.1: no minor levels.
        Err(_) => Some(Level::new(u16::try_from(major).ok()?, 0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_order_as_android_does() {
        assert!(Level::new(36, 0) < Level::new(36, 1));
        assert!(Level::new(36, 1) < Level::new(37, 0));
        assert!(Level::new(37, 0) < Level::new(37, 2));
        assert_eq!(Level::from_full(3_700_002), Some(Level::new(37, 2)));
        assert_eq!(Level::from_full(3_400_000), Some(Level::new(34, 0)));
        assert_eq!(Level::from_full(-1), None);
        assert_eq!(Level::new(34, 0).to_string(), "34");
        assert_eq!(Level::new(37, 2).to_string(), "37.2");
    }

    #[test]
    fn a_member_newer_than_the_device_is_refused_in_words() {
        let what =
            "android.content.Context.shouldShowRequestPermissionRationale(Ljava/lang/String;)Z";
        assert_eq!(
            refusal(what, Level::new(37, 2), Level::new(36, 0)).as_deref(),
            Some(
                "android.content.Context.shouldShowRequestPermissionRationale(Ljava/lang/String;)Z \
                 was added in API level 37.2; this device is at API level 36"
            )
        );
        assert!(refusal(what, Level::new(37, 2), Level::new(37, 0)).is_some());
        assert_eq!(refusal(what, Level::new(37, 2), Level::new(37, 2)), None);
        assert_eq!(refusal(what, Level::new(34, 0), Level::new(37, 2)), None);
    }
}
