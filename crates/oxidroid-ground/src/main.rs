//! `cargo oxidroid`: all that `oxidroid-build` does, and an app run on an emulated phone.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use oxidroid_ground::{Ground, Script};

const USAGE: &str = "
usage: cargo oxidroid wasmshim DIR
       cargo oxidroid phone [IMAGE.zip] [--save]
       cargo oxidroid run [--script FILE] [WHAT `build` TAKES ...]

An app on an emulated phone, on this machine. README.md says what to fetch for it, and docs/test-ground-licences.md
what may be done with that.

wasmshim  builds what runs the phone from a checkout of wasmshim in DIR.
phone     makes the phone from an image of Android's own open source build. With --save it is started once, in half
          an hour, and saved as it is then: each run after that begins there. Without an image, the phone that was
          made is saved.
run       builds the app, starts it on the phone, does what the script says and writes the pictures it asks for.
          If no phone is saved yet, it saves one first.
          In a script a line is one thing: wait MS, tap X Y, swipe X Y X Y MS, key NAME, picture NAME, start.
          Wait a second before the first picture: an app may draw a little after it has started.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args.as_slice() {
        ["wasmshim", dir] => ground().wasmshim(Path::new(dir)).map_err(|e| e.to_string()),
        ["phone", rest @ ..] => phone(rest),
        ["run", rest @ ..] => run(rest),
        args => oxidroid_build::command(args).map_err(|why| match why == oxidroid_build::USAGE {
            true => format!("{why}\n{USAGE}"),
            false => why,
        }),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// Makes the phone, or saves it, or both.
fn phone(args: &[&str]) -> Result<(), String> {
    let (image, save) = match args {
        [image] if !image.starts_with('-') => (Some(*image), false),
        ["--save"] => (None, true),
        [image, "--save"] | ["--save", image] => (Some(*image), true),
        _ => return Err(USAGE.to_owned()),
    };
    let ground = ground();
    if let Some(image) = image {
        let made = ground.make(Path::new(image), &mut say);
        let made = made.map_err(|e| e.to_string())?;
        for missing in &made.missing {
            say(&format!("{missing}: the image has none"));
        }
        say(&format!("the phone is made: {} files", made.files));
    }
    if save {
        ground.save(&mut say).map_err(|e| e.to_string())?;
        say("the phone is saved");
    }
    Ok(())
}

/// Builds an app and runs it.
fn run(args: &[&str]) -> Result<(), String> {
    // What follows `--` is cargo's.
    let own = args.iter().take_while(|arg| **arg != "--");
    let at = own
        .enumerate()
        .find(|(_, arg)| **arg == "--script")
        .map(|(at, _)| at);
    let (mut args, mut script) = (args.to_vec(), Script::default());
    if let Some(at) = at {
        let file = *args.get(at + 1).ok_or(USAGE)?;
        args.drain(at..at + 2);
        let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        script = Script::read(&text).map_err(|e| format!("{file}: {e}"))?;
    }
    let ground = ground();
    ground.ready().map_err(|e| e.to_string())?;
    let app = oxidroid_build::build(&args)?;
    let ran = ground.run(&app.apk, &app.package, &script, &mut say);
    let ran = ran.map_err(|e| e.to_string())?;
    say(&format!(
        "{}: what the app wrote to Android's log",
        ran.log.display()
    ));
    match ran.crash {
        Some(crash) => Err(format!("{crash}\n{} has crashed", app.package)),
        None => Ok(()),
    }
}

/// The one of this workspace: below its `target` directory, wherever the app is.
fn ground() -> Ground {
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or(own, PathBuf::from);
    let whole = std::path::absolute(&target);
    Ground::new(&whole.unwrap_or(target))
}

fn say(what: &str) {
    println!("{what}");
}
