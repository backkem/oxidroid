//! The stacks of a process that did not answer: every thread's, of which few say anything.

/// The head, the main thread, and every thread that is in a library of the app's own.
pub(crate) fn of_the_app(all: &str) -> String {
    let mut out = String::new();
    for (i, part) in all.split("\n\n").enumerate() {
        let part = part.trim_matches('\n');
        if i == 0 || part.starts_with("\"main\"") || part.contains("/data/app/") {
            out.push_str(part);
            out.push_str("\n\n");
        }
    }
    out
}
