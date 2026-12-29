//! What a stranger meets first: a small app built whole, and each thing that can be wrong with one, said in
//! words that tell what to do. It builds for Android, so it wants Rust's libraries for it, and nothing else.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use oxidroid_build::{App, Made, Settings, check, key, make_key, sign_again, updates};
use oxidroid_link::built::Built;

const MANIFEST: &str = r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="org.example.small">
    <uses-sdk android:minSdkVersion="30" />
    <application android:label="Small" android:hasCode="false">
        <activity android:name="android.app.NativeActivity" android:exported="true">
            <meta-data android:name="android.app.lib_name" android:value="small" />
        </activity>
    </application>
</manifest>
"#;

const LIBRARY: &str = r#"
#[unsafe(no_mangle)]
pub extern "C" fn ANativeActivity_onCreate() {
    println!("made");
}
"#;

/// A package of its own in an empty directory.
fn package(name: &str, manifest: &str, library: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    let cargo = "[package]\nname = \"small\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
                 [lib]\ncrate-type = [\"cdylib\"]\n\n[workspace]\n";
    fs::write(dir.join("Cargo.toml"), cargo).unwrap();
    fs::write(dir.join("AndroidManifest.xml"), manifest).unwrap();
    fs::write(dir.join("src/lib.rs"), library).unwrap();
    dir
}

/// One at a time: every library here has the same name, and `CARGO_TARGET_DIR` may put them all in one place.
static ONE: Mutex<()> = Mutex::new(());

fn build(dir: &Path) -> Result<Made, String> {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let path = dir.join("key.pem");
    let key = match path.exists() {
        true => key(&path, None),
        false => make_key(&path, "Small"),
    };
    let settings = Settings {
        debug: true,
        ..Settings::default()
    };
    App::find(&dir.join("Cargo.toml"), None, &["--offline"])
        .and_then(|app| app.build(&settings, &key?))
        .map_err(|e| e.to_string())
}

fn refused(name: &str, manifest: &str, library: &str) -> String {
    build(&package(name, manifest, library)).unwrap_err()
}

#[test]
fn a_small_app_is_built_and_the_same_one_again() {
    let dir = package("whole", MANIFEST, LIBRARY);
    let made = build(&dir).unwrap();
    let names: Vec<&str> = made
        .checked
        .entries
        .iter()
        .map(|(n, _)| n.as_str())
        .collect();
    let library = "lib/arm64-v8a/libsmall.so";
    let list = "assets/notices/list.txt";
    assert_eq!(
        names,
        ["AndroidManifest.xml", list, library, "resources.arsc"]
    );
    assert_eq!(build(&dir).unwrap().apk, made.apk);
    // The library beside it has the names the APK's is without, and is known by the same build id.
    let packed = made.checked.entries[2].1;
    assert!(
        made.library.len() > packed,
        "{} {packed}",
        made.library.len()
    );
    let whole = Built::read(&made.library).unwrap();
    assert_eq!(whole.build_id.as_ref().map(String::len), Some(40));
    assert_eq!(whole.build_id, made.checked.build_id);

    let mut other = made.apk.clone();
    let at = other.len() / 2;
    other[at] ^= 1;
    assert!(check(&other).is_err());
}

#[test]
fn the_notices_an_app_and_its_packages_name_go_along() {
    let dir = package("notices", MANIFEST, LIBRARY);
    let more = |to: &str, text: &str| {
        let was = fs::read_to_string(dir.join(to)).unwrap_or_default();
        fs::create_dir_all(dir.join(to).parent().unwrap()).unwrap();
        fs::write(dir.join(to), was + text).unwrap();
    };
    let names = |file: &str| format!("[package.metadata.oxidroid]\nnotices = {file}\n");
    more(
        "bindings/Cargo.toml",
        "[package]\nname = \"bindings\"\nedition = \"2024\"\n",
    );
    more("bindings/Cargo.toml", &names("[\"NOTICE\"]"));
    more("bindings/src/lib.rs", "");
    more("bindings/NOTICE", "theirs");
    more("about/OWN", "the app's own");
    more(
        "Cargo.toml",
        "[dependencies]\nbindings.path = \"bindings\"\n",
    );
    more("Cargo.toml", &names("[\"about/OWN\"]"));

    let made = build(&dir).unwrap();
    let entries = oxidroid_apk::read(&made.apk).unwrap();
    let text = |name: &str| {
        let entry = entries
            .iter()
            .find(|e| e.name == format!("assets/notices/{name}"));
        std::str::from_utf8(entry.unwrap().data).unwrap()
    };
    assert_eq!(text("list.txt"), "bindings/NOTICE\nsmall/OWN\n");
    assert_eq!(text("bindings/NOTICE"), "theirs");
    assert_eq!(text("small/OWN"), "the app's own");

    fs::remove_file(dir.join("bindings/NOTICE")).unwrap();
    assert!(build(&dir).unwrap_err().contains("NOTICE"));
    more("bindings/NOTICE", "theirs");
    let cargo = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        cargo.replace("[\"about/OWN\"]", "1"),
    )
    .unwrap();
    assert!(build(&dir).unwrap_err().contains("is a list of files"));
}

#[test]
fn a_function_newer_than_the_apps_least_android() {
    let newer = r#"
        #[link(name = "android")]
        unsafe extern "C" {
            fn AChoreographer_postVsyncCallback(of: *mut u8, call: *mut u8, data: *mut u8);
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ANativeActivity_onCreate(of: *mut u8) {
            unsafe { AChoreographer_postVsyncCallback(of, of, of) };
        }
    "#;
    let why = refused("newer", MANIFEST, newer);
    assert_eq!(
        why,
        "`AChoreographer_postVsyncCallback` is in libandroid.so since Android's API 33, and the app's least \
         is 30: say `android:minSdkVersion=\"33\"`, or look for it at run time with `dlsym`"
    );
}

#[test]
fn a_manifest_that_is_not_right() {
    let with = |from: &str, to: &str| refused("manifest", &MANIFEST.replace(from, to), LIBRARY);
    let why = with("android:label", "android:lable");
    assert!(
        why.contains("3: lable: no attribute that Android 17 has"),
        "{why}"
    );
    let why = with("value=\"small\"", "value=\"smal\"");
    assert_eq!(
        why,
        "the manifest's android.app.lib_name is \"smal\", and the library is \"small\""
    );
    let why = with("\"30\"", "\"29\"");
    assert!(why.contains("needs one of 30 or later"), "{why}");
    let why = with(" android:hasCode=\"false\"", "");
    assert!(
        why.contains("must say `android:hasCode=\"false\"`"),
        "{why}"
    );
}

#[test]
fn a_library_without_the_entry_android_calls() {
    let why = refused("entry", MANIFEST, "");
    assert!(why.contains("exports no ANativeActivity_onCreate"), "{why}");
}

#[test]
fn a_key_that_does_not_open_or_is_another() {
    let keys = Path::new(env!("CARGO_MANIFEST_DIR")).join("../oxidroid-apk/tests/keys/p256.p12");
    let why = |password| key(&keys, password).unwrap_err().to_string();
    assert!(why(None).contains("OXIDROID_KEY_PASSWORD"));
    assert!(why(Some("wrong")).ends_with("the password does not open the store"));
    assert!(key(&keys, Some("example")).is_ok());

    let dir = package("keys", MANIFEST, LIBRARY);
    let none = key(&dir.join("none.pem"), None).unwrap_err().to_string();
    assert!(
        none.contains("make one with `oxidroid-build key new`"),
        "{none}"
    );
    let made = build(&dir).unwrap();
    assert!(updates(&made.apk, &key(&dir.join("key.pem"), None).unwrap()).is_ok());
    let other = make_key(&dir.join("other.pem"), "Other").unwrap();
    let why = updates(&made.apk, &other).unwrap_err().to_string();
    assert!(why.starts_with("signed by another key"), "{why}");
    assert!(make_key(&dir.join("other.pem"), "Other").is_err());
}

#[test]
fn another_key_signs_what_was_built_without_it() {
    let dir = package("again", MANIFEST, LIBRARY);
    let here = build(&dir).unwrap();
    fs::remove_file(dir.join("key.pem")).unwrap();
    let there = build(&dir).unwrap();
    assert_ne!(here.apk, there.apk);

    let key = key(&dir.join("key.pem"), None).unwrap();
    let (again, checked) = sign_again(&here.apk, &key).unwrap();
    assert_eq!(again, there.apk);
    assert_eq!(checked.fingerprint, key.fingerprint());

    let mut other = here.apk;
    let at = other.len() / 2;
    other[at] ^= 1;
    assert!(sign_again(&other, &key).is_err());
}
