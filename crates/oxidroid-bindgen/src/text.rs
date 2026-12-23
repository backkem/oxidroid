//! Words as the bindings write them: comments wrapped at 100 columns, Java's names in Rust's case,
//! JNI's mangling, and lists in prose.

/// The width a comment line keeps within.
const WIDTH: usize = 100;

/// `text` as comment lines of `marker` (`///`, `//`, `//!`) at `indent` spaces, each paragraph
/// (`\n`) wrapped greedily at 100 columns, a blank paragraph a bare marker. A space inside `<...>`
/// is not a place to break (`OutcomeReceiver<Void, Throwable>` stays whole).
pub fn comment(indent: usize, marker: &str, text: &str) -> String {
    let pad = " ".repeat(indent);
    let mut out = String::new();
    for para in text.split('\n') {
        if para.is_empty() {
            out.push_str(&format!("{pad}{marker}\n"));
            continue;
        }
        let mut line = String::new();
        for word in words(para) {
            let head = indent + marker.len() + 1;
            if !line.is_empty() && head + line.len() + 1 + word.len() > WIDTH {
                out.push_str(&format!("{pad}{marker} {line}\n"));
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(&word);
        }
        out.push_str(&format!("{pad}{marker} {line}\n"));
    }
    out
}

/// The words of `para`, split at spaces outside `<...>`.
fn words(para: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for c in para.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            _ => {}
        }
        if c == ' ' && depth <= 0 {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// `get_package_name` of `getPackageName`, `get_url` of `getURL`, `quit_safely` of `quitSafely`.
pub fn snake(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_uppercase() && i > 0 {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
            if prev.is_lowercase() || prev.is_ascii_digit() || (prev.is_uppercase() && next_lower) {
                out.push('_');
            }
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// Rule 7: a Rust keyword, or a method every type or reference has, gets a trailing `_`.
pub fn rust_name(name: String) -> String {
    const TAKEN: [&str; 45] = [
        "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn",
        "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
        "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe",
        "use", "where", "while", "async", "await", "dyn", "gen", "clone", "into", "try_into",
        "to_owned", "borrow", "type_id",
    ];
    if TAKEN.contains(&name.as_str()) {
        name + "_"
    } else {
        name
    }
}

/// JNI's mangling of one part of a native's name: `_` as `_1`, `$` as `_00024`, `/` as `_`.
pub fn mangle(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '_' => out.push_str("_1"),
            '$' => out.push_str("_00024"),
            '/' | '.' => out.push('_'),
            c if c.is_ascii_alphanumeric() => out.push(c),
            c => out.push_str(&format!("_0{:04x}", c as u32)),
        }
    }
    out
}

/// `a`, `a and b`, `a, b and c`.
pub fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// `an`, `two`, `three` ... of a count, for "across two ancestors".
pub fn count_words(n: usize) -> (String, bool) {
    let w = match n {
        1 => "an",
        2 => "two",
        3 => "three",
        4 => "four",
        5 => "five",
        _ => return (n.to_string(), true),
    };
    (w.to_string(), n != 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_case_of_java_names() {
        assert_eq!(snake("getPackageName"), "get_package_name");
        assert_eq!(snake("getURL"), "get_url");
        assert_eq!(snake("getURLFor"), "get_url_for");
        assert_eq!(snake("onTrimMemory"), "on_trim_memory");
        assert_eq!(snake("x"), "x");
        assert_eq!(rust_name(snake("clone")), "clone_");
        assert_eq!(rust_name(snake("where")), "where_");
    }

    #[test]
    fn natives_are_mangled_as_jni_says() {
        assert_eq!(
            mangle("rust/android/app/Application$Rust"),
            "rust_android_app_Application_00024Rust"
        );
        assert_eq!(mangle("rust$made"), "rust_00024made");
        assert_eq!(mangle("a_b"), "a_1b");
    }

    #[test]
    fn comments_wrap_at_100_and_keep_generics_whole() {
        let c = comment(
            4,
            "///",
            "`public void requestFullscreenMode(int request, @Nullable android.os.OutcomeReceiver<Void, Throwable> approvalCallback)`, added in API level 34.",
        );
        assert_eq!(
            c,
            "    /// `public void requestFullscreenMode(int request, @Nullable\n    /// android.os.OutcomeReceiver<Void, Throwable> approvalCallback)`, added in API level 34.\n"
        );
        for line in c.lines() {
            assert!(line.len() <= 100);
        }
        assert_eq!(comment(0, "///", "a\n\nb"), "/// a\n///\n/// b\n");
    }

    #[test]
    fn lists_in_prose() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(and_list(&s(&["a"])), "a");
        assert_eq!(and_list(&s(&["a", "b", "c"])), "a, b and c");
    }
}
