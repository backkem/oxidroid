//! A native fault's tombstone, as `getTraceInputStream` gives it: AOSP's `Tombstone` message
//! (`debuggerd/proto/tombstone.proto`; `LINEAGE.md`, at the
//! repository's root), of which this reads what says why.

use std::fmt::Write as _;

use crate::proto::Fields;

// `Tombstone`'s fields.
const FINGERPRINT: u64 = 2;
const TID: u64 = 6;
const SIGNAL: u64 = 10;
const ABORT: u64 = 14;
const CAUSES: u64 = 15;
const THREADS: u64 = 16;
const UPTIME: u64 = 20;

/// The tombstone as text: the signal, what the app said when it aborted, the causes Android sees,
/// and the stack of the thread it happened on. None when the bytes are no tombstone.
pub fn tombstone(bytes: &[u8]) -> Option<String> {
    let all = Fields(bytes);
    let signal = all.message(SIGNAL);
    if signal.text(2).is_empty() {
        return None;
    }
    let mut out = String::new();
    let _ = write!(
        out,
        "signal {} ({}), code {} ({})",
        signal.number(1),
        signal.text(2),
        // An int32: a negative one is written in 64 bits.
        signal.number(3) as i32,
        signal.text(4)
    );
    if signal.number(8) != 0 {
        let _ = write!(out, ", at address {:#x}", signal.number(9));
    }
    let _ = writeln!(out, ", {} s after its start", all.number(UPTIME));
    let _ = writeln!(out, "on {}", all.text(FINGERPRINT));
    let abort = all.text(ABORT);
    if !abort.is_empty() {
        let _ = writeln!(out, "it said: {}", abort.trim_end());
    }
    for cause in all.all(CAUSES) {
        let _ = writeln!(out, "cause: {}", Fields(cause).text(1));
    }
    let tid = all.number(TID);
    for entry in all.all(THREADS) {
        let entry = Fields(entry);
        if entry.number(1) != tid {
            continue;
        }
        let thread = entry.message(2);
        let _ = writeln!(out, "thread {tid} \"{}\":", thread.text(2));
        for (i, frame) in thread.all(4).enumerate() {
            let frame = Fields(frame);
            let _ = write!(
                out,
                "  #{i:02} pc {:016x}  {}",
                frame.number(1),
                frame.text(6)
            );
            let function = frame.text(4);
            if !function.is_empty() {
                let _ = write!(out, " ({function}+{})", frame.number(5));
            }
            let build = frame.text(8);
            if !build.is_empty() {
                let _ = write!(out, " (BuildId: {build})");
            }
            out.push('\n');
        }
    }
    Some(out)
}

/// What a fault says of itself in a few words: the app's own last words, or the signal.
pub(crate) fn said(bytes: &[u8]) -> Option<String> {
    let all = Fields(bytes);
    let signal = all.message(SIGNAL).text(2);
    if signal.is_empty() {
        return None;
    }
    let abort = all.text(ABORT);
    let first = abort.lines().next().unwrap_or_default().trim();
    if first.is_empty() {
        return Some(format!("a native fault ({signal})"));
    }
    let mut short: String = first.chars().take(80).collect();
    if short.len() < first.len() {
        short.push_str("...");
    }
    Some(short)
}
