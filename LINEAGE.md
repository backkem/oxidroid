# What goes into this work and is not a Rust crate

For each: what it is, where it was read, its licence and what states it, what is made of it, and where that
ends up. The Rust crates are in `Cargo.lock`, each with its licence in its own manifest. Files of the Android Open Source
Project (AOSP) are at `https://android.googlesource.com`; a revision is the one its release tag names.

The work itself is under MIT or Apache 2.0, as its user chooses; the bindings and the model they are written from, made from
files of AOSP, are under Apache 2.0 alone, with AOSP's notice (`crates/oxidroid-framework`, `crates/oxidroid-bindgen`).

But for that notice, the licences' texts and the font at the end, nothing that was read is in this repository or in an app. "Facts" are names,
numbers and kinds, written down in a form of our own.

## Symbols of Android's native libraries

Read at the tag `android-17.0.0_r2`; cut by `cargo xtask symbols` into `crates/oxidroid-link/symbols/`,
from which the stub libraries an app is linked against are written. Facts: a symbol's name, its API level,
whether it is data. The lists are in the repository; the stubs are used only to build; an app holds the names of
the functions it calls.

| File | Project, revision | SHA-256 | Licence, and what states it |
|---|---|---|---|
| `libc/libc.map.txt` | `platform/bionic` `1e1721d77f01` | `bd567b22488cd517a99a0beb57c5053dc627454343af5b230fbb964f3d685bfe` | says nothing itself; `libc/Android.bp`, the default of its package: Apache 2.0, BSD, ISC, MIT and notices kept in `libc/NOTICE` |
| `libm/libm.map.txt` | the same | `9110bf16eb2b73d1a3edb0e431c28e04f2c0161f071512d48b72a06365faa59e` | says nothing itself; `libm/Android.bp`, as above: Apache 2.0, BSD, MIT |
| `libdl/libdl.map.txt` | the same | `066e6d3f7ea4a46134f53265fa29b1eaa78a2acdb8163c9d90f790e5544db80f` | Apache 2.0, at its head |
| `liblog/liblog.map.txt` | `platform/system/logging` `c9c510f8657a` | `0f6863b6ac213350f96292402c0834c8fb89fa02042e960a80428304c0355019` | Apache 2.0: `liblog/Android.bp`, `liblog/NOTICE` |
| `native/android/libandroid.map.txt` | `platform/frameworks/base` `008444ab4b0b` | `9196037f9f8fda95eb94092270a6c4b87a17556aec4cd661f61c9744a28dd81b` | Apache 2.0: the project's `NOTICE` |
| `libs/nativewindow/libnativewindow.map.txt` | `platform/frameworks/native` `593e3052380a` | `1f36382a7ffc5cf23e5813518981f10ab5f29ab8126f75756672c4dc250abf55` | Apache 2.0: `libs/nativewindow/Android.bp` |
| `camera/ndk/libcamera2ndk.map.txt` | `platform/frameworks/av` `358ba8a2ab5c` | `fc99e5c9cf5d1aebb5e4b17605c1a7ae54dc01871da0e7c9d1d4485cb44f61d6` | `camera/ndk/Android.bp`: Apache 2.0, MIT and Unicode for its package as a whole |
| `media/ndk/libmediandk.map.txt` | the same | `674280274d89f75dcfc50957d00d93afbfee73c9b9ecaa062070c9c11f586215` | `media/ndk/Android.bp`: the same three |
| `media/libaaudio/src/libaaudio.map.txt` | the same | `8e8a92f65196289d834c8b5b50538f701488343e5d2d402ddb7defb6bde0f53b` | Apache 2.0: `media/libaaudio/src/Android.bp`, of its own directory; see below |

The last file is in a project whose `Android.bp` lists more: Apache 2.0, BSD, MIT, Unicode, and `legacy_by_exception_only`.
That mark is no licence: with it goes the request to ask Google before one's own project depends on the package, whose
code came with more notices than have been sorted. It does not reach what is here: the build file beside the list says that
of these only Apache 2.0 is this directory's, and a stub made of the list has names and levels in it, and none of the
project's code.

## Names and numbers of Android's public resources

Read at the same tag; cut by `cargo xtask platform` into `crates/oxidroid-apk/data/platform.txt`, by which a
manifest and an app's resources are turned into their binary form. Facts: a resource's type, name and number;
what kinds of value an attribute holds, and its named values. The list is in the repository; an app holds
the numbers of what it names.

| File, in `core/res/res/values/` of `platform/frameworks/base` `008444ab4b0b` | SHA-256 | Licence, and what states it |
|---|---|---|
| `attrs.xml` | `b21c69de2461f006f25ad41466eb2305088da455c73437db00e41dca4b21149f` | Apache 2.0, at its head |
| `attrs_manifest.xml` | `36a6710dc0fa6d65ebaa563587f9802f74a701a2d9336dfe5d57a32068b6fc02` | Apache 2.0, at its head |
| `public-final.xml` | `7c1edcba0670b55747628662a0ed26051f0c542cbe34f04eddd0c78cd8afba5c` | says nothing itself; the project's `NOTICE`: Apache 2.0 |

## What Android's framework offers

Read at the release tag of each API level from 34 to 37.2; cut by `cargo run -p oxidroid-bindgen -- model` into
`crates/oxidroid-bindgen/data/model.txt`, from which `crates/oxidroid-framework` is written. Facts: the names, types,
annotations and constants' values of the classes and members that `bind.list` names. The bindings are in the
repository, and what an app uses of them is in the app.

The fourteen files, each with its revision and SHA-256, and the file of the same revision that states its licence, are
`crates/oxidroid-bindgen/data/inputs.txt`; the generator refuses any other.

The files themselves name no licence, so the licence comes from the source files that declare the classes. We looked at
those at 37.2, one by one: `crates/oxidroid-bindgen/data/declared.txt` lists them.

| Files | Project | Licence, and what states it |
|---|---|---|
| `core/api/current.txt`, six | `platform/frameworks/base` | the build file says a mix (below). Apache 2.0: the files that declare the classes. The project's `NOTICE` goes along beside both crates |
| `telecom/framework/api/current.txt`, two | `platform/packages/modules/Telephony` | Apache 2.0: `telecom/framework/Android.bp` |
| `framework/api/current.txt`, six | `platform/packages/modules/Connectivity` | Apache 2.0: `framework/Android.bp`, at its head and as its package's default |
| `java.txt` | written here by hand from the public documentation of Java SE and JNI: the few items of `java.*` the others name | this project's own. Android's own `java.*` (`libcore`) is under the GPL; nothing here is taken from it |

**What the build file says of `frameworks/base`.** `core/api/Android.bp` puts `current.txt` under
`frameworks_base_license`. The `Android.bp` at the project's root defines that as Apache 2.0, BSD, CC-BY, MIT, Unicode
and `legacy_unencumbered` together. It also says where the list comes from: it was "added automatically by a
large-scale-change that took the approach of 'apply every license found to every target'", and "it may not be entirely
correct". So it lists what occurs somewhere in the project. It does not say which of those licences a given class is under.

**What the source files say.** `current.txt` is made by a tool from the declarations in the Java sources. So for each
class we took the file that declares it, at the revision of 37.2, and read the licence in its header:

| Classes | Declared in | What is stated there |
|---|---|---|
| 96 | 79 Java files: 76 of `frameworks/base` (Telecom's ten among them), three of Connectivity | Apache 2.0, in the header of each of the 79, and no other licence |
| `Manifest.permission` | `core/res/AndroidManifest.xml` | Apache 2.0, in its header |
| `R.drawable` | `core/res/res/values/public-final.xml` | nothing in the file itself. `core/res/Android.bp`, the build file of its directory, gives Apache 2.0 alone: its list was made in the same automatic way, and holds nothing else |
| 32 more, added after the first publication | 26 more Java files, all of `frameworks/base` | Apache 2.0, in the header of each of the 26, and no other licence |

The name of every member we bind occurs in the file that declares its class, so we found none that comes from another file.

**Our reading** is that the bindings are made from declarations under Apache 2.0, and so are under Apache 2.0 alone. This
is our own judgement, not a lawyer's, and it is about the classes in `bind.list`, not about all of `current.txt`. The
generator keeps it that way: it refuses a class whose declaring file is not in `declared.txt`, and any file there with
another licence.

## Interfaces declared by hand

Facts: functions' names and types, structures' layouts, constants' values. The declarations are in the
repository; an app holds the names of the functions it calls.

| Read | Project, revision | Licence, by each file's own header | Where |
|---|---|---|---|
| `include/android/{native_activity,native_window_jni,input,looper,choreographer,configuration,asset_manager}.h`, `libs/arect/include/android/rect.h`, `libs/nativewindow/include/android/{native_window,hardware_buffer}.h` | `platform/frameworks/native` `593e3052380a`, at `android-17.0.0_r2` | Apache 2.0 | `oxidroid-activity`; one function of `native_window.h`, `oxidroid-xilem`; one of it and one of `native_window_jni.h`, `oxidroid-layer` |
| `liblog/include/android/log.h` | `platform/system/logging` `c9c510f8657a`, the same tag | Apache 2.0 | `oxidroid-activity` |
| `libc/include/{time,sys/system_properties,bits/timespec}.h`, `libc/kernel/uapi/linux/time.h` | `platform/bionic` `1e1721d77f01`, the same tag | BSD, two clauses; `linux/time.h` is generated from Linux's own and states none: one clock's number was taken | `oxidroid-activity`; the clock, `oxidroid-xilem`, `oxidroid-sound` |
| `camera/ndk/include/camera/NdkCamera{Manager,Device,CaptureSession,Metadata,MetadataTags,Error}.h`, `NdkCaptureRequest.h`, `media/ndk/include/media/Ndk{Image,ImageReader,MediaError}.h` | `platform/frameworks/av` `358ba8a2ab5c`, the same tag | Apache 2.0 | `oxidroid-camera` |
| `media/libaaudio/include/aaudio/AAudio.h` | the same project, revision and tag | Apache 2.0 | `oxidroid-sound` |
| `debuggerd/proto/tombstone.proto` | `platform/system/core`, `android-17.0.0_r2` | says nothing itself; `debuggerd/MODULE_LICENSE_APACHE2`: Apache 2.0 | `oxidroid-ending` |
| The Java Native Interface: its types and the order of its two tables | Oracle's published specification, version 1.6 | a specification: read, nothing of it copied | `oxidroid-jni` |

`android_set_abort_message` (`oxidroid-activity`) is declared as Rust's own library declares it.

How far a finger goes before it drags, and how long it waits before it presses (`oxi-view`), are two numbers of
Android's public `ViewConfiguration`; the rules around them are written here from how Android's own lists behave.

The items of the menu beside a text (`oxidroid-typing`) are eight numbers of "Names and numbers of Android's public resources",
above: the ids and the words of cut, copy, paste and select all.

## A font, for tests

`crates/oxidroid-xilem/tests/fonts/Roboto-Regular.ttf`: Copyright 2011 Google Inc., Apache 2.0, whose text is beside it. It is
the font of Masonry's own tests, from there. No app holds it; `oxi-view`'s tests draw with it too.

## Formats written here

The code is our own, written to a published description; no code was copied, and of Android's own tools
(`aapt2`, `zipalign`, `apksigner`) no source was read. What they make of the same input was compared with what is
made here, and `apksigner` finds the signatures good.

| Format | Where | Described in |
|---|---|---|
| ELF: the stub libraries, and a built library read back | `oxidroid-link` | the System V ABI: its object file format and its AArch64 supplement |
| Android's binary XML, resource table and string pool | `oxidroid-apk` | the structures and comments of `libs/androidfw/include/androidfw/ResourceTypes.h` (`platform/frameworks/base` `008444ab4b0b`, SHA-256 `ef2f3bdcfb0da9a8f95c70bcc0a32f91ae1d476e8166fa194c9d76a5078439ce`), read at the tag above; Apache 2.0, at its head |
| The signature's schemes 2 and 3 | `oxidroid-apk` | `https://source.android.com/docs/security/features/apksigning`, its pages `v2` and `v3`; Apache 2.0: `https://source.android.com/license`. The attribute that guards scheme 2 against having scheme 3 taken out (`0xbeeff00d`) is as `apksigner` writes it |
| Zip | `oxidroid-apk` | PKWARE's `APPNOTE.TXT`; the padding's extra field (`0xd935`) is as `zipalign` writes it |
| Zip and its Zip64, one entry read | `oxidroid-ground` | the same `APPNOTE.TXT` |
| Android's sparse image, read | `oxidroid-ground` | the structures and comments of `libsparse/sparse_format.h` (`platform/system/core`); Apache 2.0, at its head |
| The table of logical partitions, read | `oxidroid-ground` | the structures and comments of `fs_mgr/liblp/include/liblp/metadata_format.h` (the same project); Apache 2.0, at its head |
| Tar, with the records of `pax` | `oxidroid-ground` | POSIX.1-2017, `pax`; the name of the record for an extended attribute (`SCHILY.xattr`) is as GNU tar and `star` write it |
| Base 64, read | `oxidroid-ground` | RFC 4648 |
| PKCS#12, a key's store | `oxidroid-apk` | RFC 7292, and RFC 5652 for the encrypted part |
| DEX, version 035 to 037 | `oxidroid-dex` | "Dalvik executable format" and "Dalvik bytecode" at `https://source.android.com/docs/core/runtime`; Apache 2.0: `https://source.android.com/license`. Its digests: RFC 1950 and FIPS 180-4 |

## For a run on the test ground alone

Neither an app nor what builds one holds any of this. [`docs/test-ground-licences.md`](docs/test-ground-licences.md) says of each part who
fetches it, and under which licence it is given out.

- **wasmshim**, at a commit that `crates/oxidroid-ground/Cargo.toml` names: its reader of EROFS is linked into `oxidroid-ground`, and into no
  app. MIT or Apache 2.0. The phone runs on a wasmshim that its user fetches.
- **An image of Android**, fetched by its user. Nothing of it is here. `crates/oxidroid-ground/data/set.txt` names the files that
  are taken from it: facts, found by booting it and adding what it asked for.
- **What the phone is told of its hardware** (`crates/oxidroid-ground/src/machine.rs`, `src/image/own.rs`): properties by name and value, as the image's
  own settings read them, and the process groups its kernel does without, by name and place, in the form of the image's own
  `system/etc/cgroups.json`. Facts.
- **What the first program mounts, and in which order** (`crates/oxidroid-first-stage`): what the first stage of Android's `init` does before it
  mounts its partitions, `init/first_stage_init.cpp` of `platform/system/core`; Apache 2.0, at its head. Facts: names, options and numbers. The
  code is our own.

## Every other file in the repository

That is, all that are neither Rust, a manifest (`Cargo.toml`, `AndroidManifest.xml`) nor prose (`.md`). `cargo xtask check`
refuses one that is not here, and a line here without its file.

| File | What it is, and where it is from |
|---|---|
| `.cargo/config.toml` | written here |
| `.gitattributes` | written here |
| `.gitignore` | written here |
| `Cargo.lock` | written by cargo |
| `LICENSE-APACHE` | the text of the Apache License 2.0 |
| `LICENSE-MIT` | the text of the MIT licence |
| `crates/oxidroid-apk/data/platform.txt` | cut from "Names and numbers of Android's public resources", above |
| `crates/oxidroid-apk/tests/keys/p256.p12` | made here for the tests, by `keytool -genkeypair -storetype PKCS12`: a key that signs nothing else, its password `example` |
| `crates/oxidroid-apk/tests/keys/rsa.p12` | the same, with an RSA key |
| `crates/oxidroid-bindgen/LICENSE-APACHE` | the text of the Apache License 2.0 |
| `crates/oxidroid-bindgen/NOTICE` | AOSP's, of `platform/frameworks/base` |
| `crates/oxidroid-bindgen/data/declared.txt` | written by `oxidroid-bindgen declared`: names, hashes and licences of the files that "What Android's framework offers", above, speaks of |
| `crates/oxidroid-bindgen/data/inputs.txt` | written here: what "What Android's framework offers", above, was read from |
| `crates/oxidroid-bindgen/data/java.txt` | written here, as said above |
| `crates/oxidroid-bindgen/data/model.txt` | cut from "What Android's framework offers", above |
| `crates/oxidroid-framework/LICENSE-APACHE` | the text of the Apache License 2.0 |
| `crates/oxidroid-framework/NOTICE` | AOSP's, of `platform/frameworks/base` |
| `crates/oxidroid-framework/bind.list` | written here: which classes and members are bound |
| `crates/oxidroid-framework/src/forwarders.txt` | written by `oxidroid-bindgen`, from its model and `bind.list` |
| `crates/oxidroid-link/symbols/libaaudio.txt` | cut from "Symbols of Android's native libraries", above |
| `crates/oxidroid-link/symbols/libandroid.txt` | cut from "Symbols of Android's native libraries", above |
| `crates/oxidroid-link/symbols/libc.txt` | cut from "Symbols of Android's native libraries", above |
| `crates/oxidroid-link/symbols/libcamera2ndk.txt` | cut from "Symbols of Android's native libraries", above |
| `crates/oxidroid-link/symbols/libdl.txt` | cut from "Symbols of Android's native libraries", above |
| `crates/oxidroid-link/symbols/liblog.txt` | cut from "Symbols of Android's native libraries", above |
| `crates/oxidroid-link/symbols/libm.txt` | cut from "Symbols of Android's native libraries", above |
| `crates/oxidroid-link/symbols/libmediandk.txt` | cut from "Symbols of Android's native libraries", above |
| `crates/oxidroid-link/symbols/libnativewindow.txt` | cut from "Symbols of Android's native libraries", above |
| `crates/oxi-view/tests/record/record.txt` | written here, by the test beside it: which rows two small apps drew, when, and sums of their pixels |
| `crates/oxidroid-xilem/tests/fonts/LICENSE.txt` | the font's licence, the Apache License 2.0 |
| `crates/oxidroid-xilem/tests/fonts/Roboto-Regular.ttf` | "A font, for tests", above |
| `crates/oxidroid-ground/data/set.txt` | written here: which files of an Android image the emulated phone is made of |
| `examples/counter/day.txt` | written here: what happens to the example on the emulated phone |
