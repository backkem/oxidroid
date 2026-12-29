# oxidroid

Android development in pure Rust. No Java, no Kotlin, no Gradle, no NDK. Even the DEX is forged in Rust.

```sh
rustup target add aarch64-linux-android
cargo oxidroid build -p counter
```

Run that in this folder, on Windows or Linux, and you get `target/oxidroid/counter.apk`: built, signed, checked and ready
to install.

You need [Rust](https://rustup.rs) 1.100 or later and the linker Rust normally uses (`cc` on Linux, Visual Studio's build
tools on Windows). You don't need anything from Android.

To try the app, copy the APK to your phone and open it, or use `adb install`.

> **This is early.** It has only been tried on one real phone so far. Expect rough edges, missing pieces and
> breaking changes.

## A whole app

This is all of `counter`'s Rust code. The screen is a [Xilem](https://docs.rs/xilem_masonry) view, and `Plain` gives it
Xilem's standard look.

```rust
use oxidroid_xilem::{App, Device, Plain};
use xilem_masonry::WidgetView;
use xilem_masonry::view::{MainAxisAlignment, flex_col, label, text_button};

/// The app: all it knows.
pub struct Counter {
    count: u32,
}

impl App for Counter {
    type Look = Plain;

    fn begin(kept: &[u8], _: &Device) -> Counter {
        Counter {
            count: kept.try_into().map_or(0, u32::from_le_bytes),
        }
    }

    fn view(&mut self) -> impl WidgetView<Counter> + use<> {
        flex_col((
            label(self.count.to_string()).text_size(48.0),
            text_button("One more", |app: &mut Counter| app.count += 1),
        ))
        .main_axis_alignment(MainAxisAlignment::Center)
    }

    /// So that the count is there again when Android has ended the app out of sight.
    fn kept(&self) -> Vec<u8> {
        self.count.to_le_bytes().to_vec()
    }
}

oxidroid_xilem::app!(Counter);
```

The only other files are its `Cargo.toml` and `AndroidManifest.xml`, both in `examples/counter`.

If you'd rather draw everything yourself, `examples/hello` is an app without Xilem: just a window and its pixels.

## Make your own

1. Copy `examples/counter` to a new folder in `examples`.
2. Change the name: `name` in `Cargo.toml`, and `package`, `android:label` and the value of `android.app.lib_name` in the
   manifest.
3. Run `cargo oxidroid build -p <your app>`.

Your app can also live outside this folder: point to it with `--manifest-path`. Copy `[profile.release]` from the
`Cargo.toml` here into yours, or the APK will be about a third larger.

`cargo oxidroid` without arguments lists everything it can do.

### Signing

By default, an APK is signed with a test key that is made for your machine (`.oxidroid/tried.pem` in your home directory).
That's fine for trying things out. For an app you give to others, make your own key and keep it safe: a phone only accepts
an update signed with the same key.

```sh
cargo oxidroid key new mine.pem "My name"
cargo oxidroid build -p counter --key mine.pem --out counter.apk
cargo oxidroid check counter.apk
```

The key doesn't have to be where the app is built, for example on a build server. Build there with the test key, and sign
where your key is. You get the same bytes as if you had built with it:

```sh
cargo oxidroid sign counter.apk --key mine.pem --out counter-signed.apk
```

### What it runs on

Apps run on 64-bit ARM devices with Android 11 (API 30) or later. Apps with a Xilem screen need Android 14 (API 34) or
later.

## Without a phone

You can also try an app on an emulated phone on your PC: the real Android 17, from Android's own open source build, running
on [wasmshim](https://github.com/backkem/wasmshim). No SDK, no virtual machine, no account.

```sh
rustup target add aarch64-unknown-linux-musl
cargo install --locked wasm-tools
git clone https://github.com/backkem/wasmshim ../wasmshim
cargo oxidroid wasmshim ../wasmshim
cargo oxidroid phone aosp_cf_arm64_only_phone-img-17174557.zip --save
cargo oxidroid run -p counter --script examples/counter/day.txt
```

You download the Android image (1.3 GB) yourself, from the page that
[docs/test-ground-licences.md](docs/test-ground-licences.md) links to. Read that page before you do. It also says why you
shouldn't pass on the image, or anything made from it.

`run` builds the app, installs it, starts it and then follows the script, line by line. Let a script `wait` a second before
its first picture, as an app may draw a little after it has started. The pictures go to `target/pictures`, with what the
app wrote to Android's log. It fails if your app crashes. Every run starts from the same saved phone, so nothing is left over
from the last one. If there is none yet, `run` saves one first.

**It is slow.** Everything is computed by your processor, the graphics too. On a PC with 24 threads it took:

| | Time | Memory |
|---|---|---|
| Building wasmshim, once (`wasmshim`) | 6 minutes | 5 GB |
| Making the phone and saving it, once (`phone --save`) | half an hour | 2.5 GB |
| Installing and starting an app, from the saved phone | 3 minutes | 3.5 GB |
| The whole example, with its three pictures | 8 minutes | 3.5 GB |

It takes about 5 GB of disk space in `target`, besides the image. There is no sound, camera or network yet, and no window to
watch: you only see the pictures. For how an app feels, you still need a phone.

## What's inside

| Crate | What it does |
|---|---|
| `oxidroid-build` | Turns a Cargo package into a signed APK with one command |
| `oxidroid-xilem` | Runs a Xilem view as an app: drawing, touch and the back gesture. You choose the look |
| `oxi-view` | The part of `oxidroid-xilem` with no Android in it: a Xilem view as pixels, driven by touches or by a mouse and a keyboard, on any system |
| `oxidroid-activity` | The app's window: its lifecycle, pixels and touches |
| `oxidroid-framework` | Typed Rust bindings to Android's own classes |
| `oxidroid-bindgen` | Generates those bindings, for when you need another class |
| `oxidroid-jni` | Calls between Rust and Android's Java runtime, with types that prevent misuse |
| `oxidroid-layer` | A surface of your own over a part of the window, for a GPU or a video to draw into |
| `oxidroid-camera` | Camera frames in greyscale |
| `oxidroid-sound` | The speaker and the microphone, with the least delay the phone has |
| `oxidroid-typing` | The on-screen keyboard and Android's copy and paste menu, for an app that draws its own text |
| `oxidroid-ending` | Tells your app at its next start whether it crashed or Android stopped it |
| `oxidroid-link` | Creates the Android libraries that Rust links against, from lists of their functions |
| `oxidroid-apk` | Writes the manifest, resources, zip and signature |
| `oxidroid-dex` | Writes the few classes Android insists on, directly as DEX |
| `oxidroid-ground` | Runs an app on an emulated phone on your PC, and is what `cargo oxidroid` starts |
| `oxidroid-first-stage` | The emulated phone's first program, which hands over to Android |

`cargo doc --no-deps --open` has the details of each. Every crate except `oxidroid-xilem` and `oxi-view` also works with
Rust 1.98.

## When your app crashes

Next to the APK you'll find your app's library with all its function names, for example `counter.so`. The copy inside the
APK has them removed to save space. Keep the `.so` for every APK you hand out: you need it to read crash reports.

A crash report, from `adb logcat` or from `oxidroid-ending`, gives each location as a number, like `pc 0000000000001234`,
together with a `BuildId`. LLVM's `llvm-symbolizer` turns that number into a function and a line:

```sh
llvm-symbolizer --obj=counter.so 0x1234
```

Not sure which `.so` belongs to an APK? The build prints its build id, and so does `cargo oxidroid check`.

## Licences in your app

Some of what goes into an app requires a licence or notice to go with it. `oxidroid` adds the ones for its Android bindings
for you, under `assets/notices` in the APK. To add your own, list the files in your `Cargo.toml`:

```toml
[package.metadata.oxidroid]
notices = ["NOTICE"]
```

`cargo oxidroid check` fails if one of the listed notices is missing. It does not collect the licences of the other Rust
crates you use; those are up to you.

## Good to know

- **Builds are repeatable.** The same Rust version on the same system gives exactly the same APK, whatever folder you build
  in. Windows and Linux builds differ slightly, because Cargo orders the functions differently.
- **There is no `compileSdkVersion` in the manifest.** Other tools record which Android SDK an app was compiled against. No
  SDK is used here, so there is nothing to record. Android itself goes by the `minSdkVersion` and `targetSdkVersion` in your
  manifest.

## Contributing

Run these before you send a change:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo clippy --target aarch64-linux-android -- -D warnings
cargo xtask check
```

The last one looks for things that don't belong here, such as scripts or paths from your own machine, and for things that
are missing: a licence, or a line in `LINEAGE.md` about where a data file came from.

## Licence

You can use oxidroid under the MIT licence (`LICENSE-MIT`) or the Apache License 2.0 (`LICENSE-APACHE`), whichever you
prefer.

There is one exception. The bindings in `oxidroid-framework`, and the list of Android classes in `oxidroid-bindgen` they are
generated from, are made from files of the Android Open Source Project. Those are under the Apache License 2.0 only, with
the project's `NOTICE` beside them.

`LINEAGE.md` lists everything this project was made from, and under which licence.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as
defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
Contributions to the bindings, or to the list they are generated from, are under the Apache License 2.0 only.
