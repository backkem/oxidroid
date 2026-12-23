# oxidroid-framework

Typed Rust bindings to the classes of Android's framework that `bind.list` names; what they offer and
what they rule out is in `src/lib.rs`.

**Generated from files of the Android Open Source Project, changed**: every file of `src/` but
`lib.rs` is written by `oxidroid-bindgen` from the names, types, annotations and constants' values of
these API lists, turned from Java's signatures into Rust. The lists are under the Apache License,
Version 2.0 (`LICENSE-APACHE`); `NOTICE` is `frameworks/base`'s, as it stands there. (Connectivity's
state it in the build file beside them, `framework/Android.bp`.)

| Level | List, from `https://android.googlesource.com` |
|---|---|
| 34 | `platform/frameworks/base/+/299fe6f5d6fc6f1af7c3411dcf4e5efdf7217368/core/api/current.txt` |
| 35 | `platform/frameworks/base/+/4e43ad12e1b211f15152e9c5b16b0fe88e6b93f3/core/api/current.txt` |
| 36 | `platform/frameworks/base/+/99b01a65cc4c104933788b3143285ab6bae65827/core/api/current.txt` |
| 36.1 | `platform/frameworks/base/+/45034f0663f960d9ee5fb0a101a4732b71f6e2f4/core/api/current.txt` |
| 37 | `platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/core/api/current.txt` |
| 37.2 | `platform/frameworks/base/+/008444ab4b0b846a884dcbe6de97d8d5cd4e7451/core/api/current.txt` |
| 37 | `platform/packages/modules/Telephony/+/d83f23a96fbe6d68942d8d7245dbd3db91e9c711/telecom/framework/api/current.txt` |
| 37.2 | `platform/packages/modules/Telephony/+/6cd5c73a2abaa1d246a23e3ed1fcab4c3707b051/telecom/framework/api/current.txt` |
| 34 | `platform/packages/modules/Connectivity/+/bd692130a596b4e9bc1ea6778db72c423bb8ab6f/framework/api/current.txt` |
| 35 | `platform/packages/modules/Connectivity/+/355670c19612b43b73d496fee4b4fc7d4c13bf01/framework/api/current.txt` |
| 36 | `platform/packages/modules/Connectivity/+/627eb3c63e7c7cb3cb9f8ea319e4bb1676079c3a/framework/api/current.txt` |
| 36.1 | `platform/packages/modules/Connectivity/+/f930245ec39a510f37a9a7dfaded96d287491a61/framework/api/current.txt` |
| 37 | `platform/packages/modules/Connectivity/+/347fbd34b368d19f0d87e908ea101eed3601a731/framework/api/current.txt` |
| 37.2 | `platform/packages/modules/Connectivity/+/0aadd7d299818ab59e0b8e231dd280e5bf214e2e/framework/api/current.txt` |

The few items of `java.*` are written by hand, from no file of Android's. This crate is no part of
Android and has no endorsement of its makers.
