//! The first program of the emulated phone, in the place of the first stage of Android's `init`. It mounts what has to be there
//! before Android can start, makes the few devices that are used before `ueventd` makes the others, and becomes the image's own
//! `/system/bin/init` at its next step, `selinux_setup`. All that comes after is Android's.
//!
//! One thing the first stage of a phone does is not done here: it mounts Android's partitions. Here they are the root already, one
//! file system with all of them.
//!
//! A step that fails is told, and ends the program with 125: a machine without its first program stops.

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    let why = linux::start();
    eprintln!("first-stage: {why}");
    std::process::ExitCode::from(125)
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!(
        "first-stage starts the emulated phone, and is built for ARM64 Linux by `cargo oxidroid phone`"
    );
}

#[cfg(target_os = "linux")]
mod linux {
    use std::ffi::{CStr, c_char, c_int, c_uint, c_ulong, c_void};
    use std::fs::DirBuilder;
    use std::io::Error;
    use std::os::unix::fs::DirBuilderExt as _;
    use std::os::unix::process::CommandExt as _;
    use std::path::Path;
    use std::process::Command;

    // Of the C library that Rust's own links with, as its manual has them.
    unsafe extern "C" {
        fn mount(
            source: *const c_char,
            target: *const c_char,
            kind: *const c_char,
            flags: c_ulong,
            data: *const c_void,
        ) -> c_int;
        fn mknod(path: *const c_char, mode: c_uint, device: u64) -> c_int;
    }

    const NO_SUID: c_ulong = 2;
    const NO_DEVICES: c_ulong = 4;
    const NO_PROGRAMS: c_ulong = 8;
    /// A device that is read and written as it comes.
    const CHARACTERS: c_uint = 0o020_000;

    /// What `init` finds as its environment: where Android's programs are, and nothing else.
    const PATH: &str = "/product/bin:/apex/com.android.runtime/bin:/apex/com.android.art/bin:/system_ext/bin:/system/bin:\
                        /system/xbin:/odm/bin:/vendor/bin:/vendor/xbin";

    /// Starts Android in this program's place, or says why not.
    pub fn start() -> String {
        if let Err(why) = made() {
            return why;
        }
        let mut init = Command::new("/system/bin/init");
        let why = init
            .arg("selinux_setup")
            .env_clear()
            .env("PATH", PATH)
            .exec();
        format!("/system/bin/init: {why}")
    }

    /// Makes what Android expects to be there, in the order of a phone's first stage.
    fn made() -> Result<(), String> {
        mounted(c"/dev", c"tmpfs", NO_SUID, c"mode=0755")?;
        for name in ["/dev/pts", "/dev/socket", "/dev/dm-user"] {
            directory(Path::new(name))?;
        }
        mounted(c"/dev/pts", c"devpts", 0, c"")?;
        mounted(c"/proc", c"proc", 0, c"hidepid=2,gid=3009")?;
        mounted(c"/sys", c"sysfs", 0, c"")?;
        mounted(c"/sys/fs/selinux", c"selinuxfs", 0, c"")?;
        for (name, mode, major, minor) in [
            (c"/dev/kmsg", 0o600, 1, 11),
            (c"/dev/random", 0o666, 1, 8),
            (c"/dev/urandom", 0o666, 1, 9),
            (c"/dev/ptmx", 0o666, 5, 2),
            (c"/dev/null", 0o666, 1, 3),
        ] {
            device(name, mode, major, minor)?;
        }
        let files = NO_SUID | NO_DEVICES;
        let closed = files | NO_PROGRAMS;
        mounted(c"/mnt", c"tmpfs", closed, c"mode=0755,uid=0,gid=1000")?;
        for name in ["vendor", "product"] {
            directory(&Path::new("/mnt").join(name))?;
        }
        for name in [c"/debug_ramdisk", c"/second_stage_resources"] {
            mounted(name, c"tmpfs", closed, c"mode=0755,uid=0,gid=0")?;
        }
        // A partition on a phone. Nothing of this one lasts longer than the machine.
        mounted(c"/metadata", c"tmpfs", files, c"mode=0755")?;
        // It belongs to the system from the start. Android mounts its own over it later, by its table of mounts.
        mounted(c"/data", c"tmpfs", files, c"mode=0771,uid=1000,gid=1000")
    }

    fn mounted(target: &CStr, kind: &CStr, flags: c_ulong, options: &CStr) -> Result<(), String> {
        let done = {
            // SAFETY: four texts that end with a zero, and live through the call.
            unsafe {
                mount(
                    kind.as_ptr(),
                    target.as_ptr(),
                    kind.as_ptr(),
                    flags,
                    options.as_ptr().cast(),
                )
            }
        };
        told(done, target)
    }

    fn device(name: &CStr, mode: c_uint, major: u64, minor: u64) -> Result<(), String> {
        // The two numbers as Linux has them in one, of a byte each here.
        // SAFETY: a text that ends with a zero, and lives through the call.
        let done = unsafe { mknod(name.as_ptr(), CHARACTERS | mode, major << 8 | minor) };
        told(done, name)
    }

    fn told(done: c_int, name: &CStr) -> Result<(), String> {
        match done {
            0 => Ok(()),
            _ => Err(format!(
                "{}: {}",
                name.to_string_lossy(),
                Error::last_os_error()
            )),
        }
    }

    fn directory(name: &Path) -> Result<(), String> {
        let made = DirBuilder::new().mode(0o755).create(name);
        made.map_err(|why| format!("{}: {why}", name.display()))
    }
}
