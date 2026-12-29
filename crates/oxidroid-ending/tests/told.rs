//! What a user is told, and that each ending is told once.

use std::path::{Path, PathBuf};
use std::process::Command;

use oxidroid_ending::{Build, End, Reason, keep, says, stood_still, tell, tombstone, went_on};

const BUILD: Build = Build {
    name: "Look",
    version: "0.2.0",
    commit: "abc",
};

fn number(field: u64, value: u64) -> Vec<u8> {
    let mut out = varint(field << 3);
    out.extend(varint(value));
    out
}

fn bytes(field: u64, value: &[u8]) -> Vec<u8> {
    let mut out = varint(field << 3 | 2);
    out.extend(varint(value.len() as u64));
    out.extend(value);
    out
}

fn varint(mut v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    while v >= 0x80 {
        out.push(v as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
    out
}

/// A tombstone of a thread `raster` that aborted, beside another thread.
fn a_tombstone(said: &str) -> Vec<u8> {
    let frame = [
        number(1, 0x1f40),
        bytes(4, b"abort"),
        number(5, 160),
        bytes(6, b"libc.so"),
        bytes(8, b"c0de"),
    ]
    .concat();
    let thread = |id: u64, name: &[u8]| {
        let thread = [number(1, id), bytes(2, name), bytes(4, &frame)].concat();
        bytes(16, &[number(1, id), bytes(2, &thread)].concat())
    };
    [
        number(1, 1),
        bytes(2, b"a/phone"),
        number(5, 100),
        number(6, 102),
        bytes(
            10,
            &[
                number(1, 6),
                bytes(2, b"SIGABRT"),
                number(3, (-1_i64) as u64),
                bytes(4, b"SI_QUEUE"),
            ]
            .concat(),
        ),
        bytes(14, said.as_bytes()),
        thread(100, b"main"),
        thread(102, b"raster"),
        number(20, 34),
    ]
    .concat()
}

fn end(reason: i32, at_ms: u64) -> End {
    End {
        reason: reason.into(),
        status: 6,
        importance: 100,
        at_ms,
        pid: 100,
        description: "crash".into(),
        trace: Vec::new(),
    }
}

/// A directory of the test's own, empty.
fn dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a directory");
    dir
}

#[test]
fn a_tombstone_is_told_with_its_thread() {
    let text = tombstone(&a_tombstone("index out of bounds")).expect("a tombstone");
    assert_eq!(
        text,
        "signal 6 (SIGABRT), code -1 (SI_QUEUE), 34 s after its start\non a/phone\n\
         it said: index out of bounds\nthread 102 \"raster\":\n  \
         #00 pc 0000000000001f40  libc.so (abort+160) (BuildId: c0de)\n"
    );
}

#[test]
fn any_bytes_are_read_without_a_panic() {
    let whole = a_tombstone("said");
    for cut in 0..whole.len() {
        let _ = tombstone(&whole[..cut]);
        for byte in [0, 0x7f, 0x80, 0xff] {
            let mut changed = whole.clone();
            changed[cut] = byte;
            let _ = tombstone(&changed);
        }
    }
    assert_eq!(tombstone(&[]), None);
    assert_eq!(tombstone(b"not a tombstone"), None);
}

#[test]
fn an_ending_is_told_once() {
    let dir = dir("once");
    let fault = End {
        trace: a_tombstone("index out of bounds\nmore"),
        ..end(5, 2_000)
    };
    let closed = End {
        reason: Reason::Other(10),
        ..end(10, 3_000)
    };
    let ends = [closed.clone(), fault.clone()];
    let last = tell(&dir, BUILD, &["A phone".into()], &ends).expect("told");
    assert_eq!(last.line, "Look stopped by itself: index out of bounds.");
    for part in [
        "Look 0.2.0 (abc)",
        "A phone",
        "closed by its user",
        "\"raster\"",
    ] {
        assert!(last.text.contains(part), "{part} in {}", last.text);
    }
    assert_eq!(tell(&dir, BUILD, &[], &ends), None, "told twice");

    let mut later = vec![end(6, 5_000), end(4, 4_000)];
    later.extend(ends);
    let last = tell(&dir, BUILD, &[], &later).expect("told");
    assert_eq!(
        last.line,
        "Look stopped by itself 2 times, last: it did not answer."
    );
    assert!(!last.text.contains("raster"), "an old one again");
}

#[test]
fn nothing_is_told_of_what_the_owner_did() {
    let dir = dir("user");
    assert_eq!(tell(&dir, BUILD, &[], &[]), None);
    assert_eq!(tell(&dir, BUILD, &[], &[end(10, 9)]), None);
}

#[test]
fn of_a_process_that_did_not_answer_the_threads_that_say_something() {
    let trace = "----- pid 7 -----\nCmd line: look\n\n\"main\" sysTid=7\n  at wait\n\n\
                 \"Binder\" sysTid=9\n  #00 libbinder.so\n\n\"app\" sysTid=11\n  \
                 #00 /data/app/x/base.apk!liblookapp.so\n";
    let end = End {
        trace: trace.into(),
        ..end(6, 1)
    };
    let last = tell(&dir("answer"), BUILD, &[], &[end]).expect("told");
    assert!(last.text.contains("\"main\"") && last.text.contains("\"app\""));
    assert!(!last.text.contains("Binder"));
}

#[test]
fn long_stacks_are_cut_between_letters() {
    let end = End {
        trace: "\u{e9}".repeat(40_000).into(),
        ..end(6, 1)
    };
    let last = tell(&dir("long"), BUILD, &[], &[end]).expect("told");
    assert!(last.text.len() < 20_000 && last.text.contains("more was left out"));
}

/// Not a test of its own: the process [`a_panic_is_kept_for_the_next_start`] starts.
#[test]
fn a_run_that_panics() {
    let Some(dir) = std::env::var_os("ENDING_DIR") else {
        return;
    };
    keep(Path::new(&dir), BUILD);
    if let Ok(words) = std::env::var("ENDING_SAYS") {
        says("which way is not known yet");
        says(&words);
    }
    for i in 0..std::env::var("ENDING_STOOD").map_or(0, |n| n.parse().unwrap_or(0)) {
        stood_still(&format!("for the {i}th time"));
        if i == 0 {
            went_on("after a while");
        }
    }
    let words = std::env::var("ENDING_WORDS").unwrap_or_default();
    if !words.is_empty() {
        let thread = std::thread::Builder::new().name("raster".into());
        let _ = thread.spawn(move || panic!("{words}")).map(|t| t.join());
    }
}

#[test]
fn a_panic_is_kept_for_the_next_start() {
    let dir = dir("panic");
    let run = |words: &str| {
        let exe = std::env::current_exe().expect("this test");
        let ran = Command::new(exe)
            .args(["--exact", "a_run_that_panics"])
            .env("ENDING_DIR", &dir)
            .env("ENDING_WORDS", words)
            .env("ENDING_SAYS", format!("by the way of {words:?}"))
            .output();
        assert!(ran.expect("a process").status.success());
    };
    run("out of the ordinary");
    // The next start puts it aside, and tells it.
    run("");
    let last = tell(&dir, BUILD, &[], &[]).expect("told");
    assert_eq!(last.line, "Look stopped last time: a panic.");
    for part in [
        "thread raster",
        "tests/told.rs",
        "out of the ordinary",
        "The run before said: by the way of \"out",
    ] {
        let text = last.text.replace('\\', "/");
        assert!(text.contains(part), "{part} in {text}");
    }
    assert!(!last.text.contains("not known yet"), "{}", last.text);
    run("");
    assert_eq!(tell(&dir, BUILD, &[], &[]), None);
}

#[test]
fn standing_still_is_told_at_the_next_start() {
    let dir = dir("stood");
    let run = |times: &str| {
        let exe = std::env::current_exe().expect("this test");
        let ran = Command::new(exe)
            .args(["--exact", "a_run_that_panics"])
            .env("ENDING_DIR", &dir)
            .env("ENDING_STOOD", times)
            .output();
        assert!(ran.expect("a process").status.success());
    };
    run("1");
    run("30");
    let last = tell(&dir, BUILD, &[], &[]).expect("told");
    assert_eq!(last.line, "Look stood still last time.");
    for part in ["for the 0th time", "after a while"] {
        assert!(last.text.contains(part), "{part} in {}", last.text);
    }
    run("0");
    let last = tell(&dir, BUILD, &[], &[]).expect("told");
    assert_eq!(last.line, "Look stood still 19 times last time.");
    assert_eq!(tell(&dir, BUILD, &[], &[]), None, "once");
}
