//! What this machine needs for the phone, built: wasmshim, and the phone's first program.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::Ground;
use crate::error::Error;

/// What the first program is built for: an ARM64 Linux, with no library of the phone's.
const TARGET: &str = "aarch64-unknown-linux-musl";
/// Its package.
const FIRST: &str = "oxidroid-first-stage";

/// What Android asks of a Linux beyond what most programs do, in the names of wasmshim's build and in its order.
const PARTS: [&str; 10] = [
    "binder",
    "selinux",
    "drm",
    "ext4",
    "bpf",
    "netfilter",
    "erofs",
    "ashmem",
    "evdev",
    "checkpoint",
];

/// How the phone's processor works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Node {
    /// Its programs become machine code of this machine. It cannot be saved.
    Fast,
    /// It reads each instruction. It takes less memory and longer, and can be saved.
    Saving,
}

impl Ground {
    /// Builds wasmshim's runner and its two nodes from the checkout `checkout`, in whose `target` a part of it is built. Once,
    /// before the first run; and again after a change of it.
    ///
    /// # Errors
    /// It does not build; cargo has said why.
    pub fn wasmshim(&self, checkout: &Path) -> Result<(), Error> {
        let build = |args: &[&str]| {
            let mut cargo = Command::new("cargo");
            // The checkout has a toolchain of its own.
            unset(&mut cargo);
            cargo.env_remove("RUSTUP_TOOLCHAIN");
            let status = cargo
                .args(args)
                .current_dir(checkout)
                .env("CARGO_TARGET_DIR", self.shim())
                .status();
            match status {
                Ok(status) if status.success() => Ok(()),
                Ok(status) => Err(Error::new(format!("wasmshim's build: {status}"))),
                Err(e) => Err(Error::new(format!("cargo: {e}"))),
            }
        };
        build(&["build", "--release", "--locked", "-p", "wasmshim-run"])?;
        for (node, more) in [(Node::Saving, None), (Node::Fast, Some("engine-link"))] {
            let parts: Vec<&str> = more.into_iter().chain(PARTS).collect();
            let flags: Vec<String> = parts.iter().map(|part| format!("--{part}")).collect();
            let mut args = vec!["xtask", "build"];
            args.extend(flags.iter().map(String::as_str));
            build(&args)?;
            let built = checkout.join("target").join(parts.join("-"));
            let built = built.join("wasmshim_linux_node.wasm");
            std::fs::copy(&built, self.node(node)).map_err(Error::with(&built))?;
        }
        Ok(())
    }

    /// Where its build goes.
    pub(crate) fn shim(&self) -> PathBuf {
        self.target.join("wasmshim")
    }

    pub(crate) fn runner(&self) -> PathBuf {
        let name = format!("wasmshim-run{}", std::env::consts::EXE_SUFFIX);
        self.shim().join("release").join(name)
    }

    pub(crate) fn node(&self, node: Node) -> PathBuf {
        self.shim().join(match node {
            Node::Fast => "phone-fast.wasm",
            Node::Saving => "phone-saving.wasm",
        })
    }

    /// Builds the phone's first program, and gives its bytes.
    pub(crate) fn first(&self) -> Result<Vec<u8>, Error> {
        let mut cargo = Command::new("cargo");
        unset(&mut cargo);
        cargo
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")))
            .env("CARGO_TARGET_DIR", &self.target)
            // The linker that Rust brings along.
            .env("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER", "rust-lld")
            .args(["build", "--quiet", "--release", "--locked"])
            .args(["--target", TARGET, "-p", FIRST]);
        let out = cargo.output();
        let out = out.map_err(|e| Error::new(format!("cargo: {e}")))?;
        if !out.status.success() {
            let said = String::from_utf8_lossy(&out.stderr);
            let hint = format!(
                "The phone's first program does not build. It needs `rustup target add {TARGET}`."
            );
            return Err(Error::new(format!("{said}{hint}")));
        }
        let built = self.target.join(TARGET).join("release/first-stage");
        std::fs::read(&built).map_err(Error::with(&built))
    }
}

/// This process is one of cargo's, whose toolchain and flags are not meant for another.
fn unset(command: &mut Command) {
    for name in [
        "CARGO",
        "RUSTC",
        "RUSTDOC",
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
    ] {
        command.env_remove(name);
    }
}
