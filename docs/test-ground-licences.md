# The test ground, and whose software it is

`cargo oxidroid run` starts an app on an emulated phone on your PC. This page says which software that takes, who fetches it, and
under which licence each part is given out.

**This is a reading by engineers, not legal advice.** It is of 29 December 2026, with wasmshim at its commit `0cc3de4` and Android's
build 17174557.

In short:

- **This repository holds our own code and lists of names.** It holds no Android, no emulator and no built program.
- **You fetch the rest yourself**, from the projects that make it. The Android is Google's own open source build.
- **Some of that Android is under the GPL and the LGPL.** As we read those, they ask nothing of you while you keep it to yourself.
- **Don't pass on** the image, what is unpacked from it, or a saved phone.

## What is here

| What | Licence |
|---|---|
| The reader that takes the files it needs out of an Android image, and the program that starts them | ours: MIT or Apache 2.0 |
| The list of those files | names, and nothing of what the files hold; written here |
| Four small settings files that say what this phone's hardware is | ours, written here |

[`LINEAGE.md`](../LINEAGE.md) says where every other file of the repository is from.

## What you fetch

| What | From | Licence |
|---|---|---|
| [wasmshim](https://github.com/backkem/wasmshim): an ARM64 processor and a Linux for programs, in WebAssembly | GitHub, by you and by cargo | MIT or Apache 2.0 |
| The crates that wasmshim is built from, Wasmtime among them | crates.io, by cargo | by their own manifests: MIT, Apache 2.0 (some with LLVM's exception), Zlib, Unlicense, BSD-3-Clause, 0BSD and Unicode-3.0, often as a choice; none under the GPL or the LGPL |
| `wasm-tools` | crates.io, by you | Apache 2.0, with or without LLVM's exception, or MIT |
| Rust, with its library for ARM64 Linux: that brings the C library musl, which ends up in the program that starts Android | rust-lang.org, by rustup | MIT or Apache 2.0; musl MIT |
| The Android image | Google's build server, by you | many; the next part is about them |

wasmshim answers the system calls of Android's programs itself, so there is no Linux kernel among these.

## The Android image

It is a build of the Android Open Source Project (AOSP) for a virtual phone, made by Android's own continuous integration:

| | |
|---|---|
| Page | [`https://ci.android.com/builds/submitted/17174557/aosp_cf_arm64_only_phone-userdebug/latest`](https://ci.android.com/builds/submitted/17174557/aosp_cf_arm64_only_phone-userdebug/latest) |
| File | `aosp_cf_arm64_only_phone-img-17174557.zip`, 1,314,229,765 bytes |
| SHA-256 | `2e28335423abb020bba47a8c2f3836e59151e7dd0e56a727b58c4680f0e1c538` |
| Branch and build | `aosp-android-latest-release`, 17174557: Android 17 |

Only one file in the zip is used, `super.img`, which holds Android's own partitions. The boot image and the kernel are not touched.

**Terms for the download.** We found none, on that page or in the guides that lead to it. Finding none is not a permission. Nor
did we find how long a build is kept there.

**What AOSP says of itself.** Its [preferred licence](https://source.android.com/license) is Apache 2.0, with
exceptions case by case.

**What the image says of itself.** It has a list of notices for each of its partitions. By those, some of the files that are used
here have a GPL or LGPL text beside them:

- `iptables` and its other names, and `ip` with its two libraries;
- the small programs for the kernel in `/system/etc/bpf`;
- libraries of e2fsprogs, and `libnl`, `libexif`, `libcap` and `libfec_rs`;
- parts that can be had under another licence as well, or whose notice also covers a tool that isn't in the image: FreeType, zstd,
  ANGLE, a file of ICU's and one of the neural networks library, the hyphenation of four languages, and some apps.

The lists are made by a program, and they name more than is really in each file. They also don't say everything: we have not read the
notices inside the modules (`.apex`), and Java's core library, which is in one of them, is under the GPL with the Classpath exception.
We found no list for the partition of the virtual phone's own hardware.

**Google's apps are not in it.** It is the open source build. The system images that Google offers for testing ask you to accept terms
first. We don't use those, and neither should you here.

## If you pass something on

- **A picture of your app** is made of what your app drew, with Android's fonts and, around it, Android's own bars.
- **A built wasmshim** holds the crates above. Their licences ask you to pass their notices on with them. Nothing here collects those.
- **The image, the files taken out of it (`target/phone/set.tar`), and a saved phone (`target/phone/saved`)** hold Android itself. A
  saved phone holds its memory, with parts of its programs in it, and whatever app was installed. Each of the licences above then asks
  you for something, and the GPL and the LGPL for more than a notice: among other things, the source. **We suggest that you don't pass
  any of these on.** Give the address and the hash instead, so that everybody fetches their own.

## Names

Android is a trademark of Google LLC. We use the name to say what an app is for and what the test ground runs. Oxidroid is not
Google's, nor approved by Google. And the test ground is not the emulator that comes with Android's SDK: it is another program, and it
shares no code with that one.

Google's own [guidelines](https://developer.android.com/distribute/marketing-tools/brand-guidelines) allow "for Android" after a
product's name, and not "Android" as a part of it. Keep that in mind when you name your app.

If you find something here that is wrong, or know more than we do, please open an issue.
