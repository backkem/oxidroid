//! An app's package, and the way from it to an APK.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use oxidroid_apk::{Entry, Key, Resources, sign, write};
use oxidroid_dex::forwarders::{self, Forwarder};
use oxidroid_link::built::Built;
use serde_json::Value;

use crate::check::{Checked, check};
use crate::error::Error;
use crate::library::{self, Alias, Build, TARGET, cargo, told};
use crate::notices::{self, Named};

/// The least Android an app is built for here: from this one on its libc has the unwinder that Rust's own library
/// calls, which came with the NDK before.
const LEAST: u32 = 30;

/// An app's Cargo package and what it depends on, as cargo tells of them.
#[derive(Clone, Debug)]
pub struct App {
    /// The package's name.
    pub name: String,
    manifest_path: PathBuf,
    dir: PathBuf,
    library: String,
    target: PathBuf,
    manifest: PathBuf,
    resources: Option<PathBuf>,
    /// The lists of forwarders of the packages it depends on.
    forwarders: Vec<PathBuf>,
    /// What they and it name to go along with it.
    notices: Vec<Named>,
    aliases: Vec<Alias>,
}

/// How to build it.
#[derive(Clone, Debug, Default)]
pub struct Settings {
    /// With cargo's profile for development, not the one for release.
    pub debug: bool,
    /// More for `cargo build`: `--features`, `--locked`.
    pub cargo: Vec<String>,
}

/// An APK that was built, signed and checked.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Made {
    /// The APK.
    pub apk: Vec<u8>,
    /// The app's name on a phone: `package` in its manifest.
    pub package: String,
    /// The app's library with all its names, which the one in the APK is without: what reads the trace of a crash. The
    /// two have one build id.
    pub library: Vec<u8>,
    /// What the APK was found to hold.
    pub checked: Checked,
}

impl App {
    /// The app whose package has the `Cargo.toml` at `manifest_path`, or, if that is a workspace's, the package
    /// of it named `package`. `more` is what cargo is to be told besides (`--offline`).
    ///
    /// # Errors
    /// Cargo does not find it, or it has no library.
    pub fn find(manifest_path: &Path, package: Option<&str>, more: &[&str]) -> Result<App, Error> {
        let mut cargo = cargo();
        cargo.args(["metadata", "--format-version", "1"]);
        cargo.args(["--filter-platform", TARGET]);
        cargo.arg("--manifest-path").arg(manifest_path).args(more);
        let said = cargo.output();
        let said = said.map_err(|e| Error::new(format!("cargo does not start: {e}")))?;
        if !said.status.success() {
            let why = String::from_utf8_lossy(&said.stderr);
            return Err(Error::new(why.trim().to_owned()));
        }
        let said: Value = serde_json::from_slice(&said.stdout)
            .map_err(|e| Error::new(format!("what cargo says of the package: {e}")))?;
        App::of(&said, manifest_path, package).ok_or_else(|| {
            let which = package.map_or("a package".into(), |p| format!("the package {p}"));
            let at = manifest_path.display();
            Error::new(format!("{at}: not of {which} with a library"))
        })
    }

    fn of(said: &Value, manifest_path: &Path, package: Option<&str>) -> Option<App> {
        let path = |of: &Value, name: &str| Some(PathBuf::from(of.get(name)?.as_str()?));
        let packages = said.get("packages")?.as_array()?;
        let wanted = fs::canonicalize(manifest_path).ok()?;
        let app = packages.iter().find(|p| match package {
            Some(name) => {
                p.get("name").and_then(Value::as_str) == Some(name)
                    && p.get("source").is_none_or(Value::is_null)
            }
            None => path(p, "manifest_path")
                .and_then(|p| fs::canonicalize(p).ok())
                .is_some_and(|p| p == wanted),
        })?;
        let manifest_path = path(app, "manifest_path")?;
        let dir = manifest_path.parent()?.to_owned();
        let own = app.pointer("/metadata/oxidroid");
        let says = |name: &str| own?.get(name)?.as_str();
        let targets = app.get("targets")?.as_array()?;
        let library = targets.iter().find(|t| {
            let kinds = t.get("kind").and_then(Value::as_array);
            kinds.is_some_and(|k| k.iter().any(|k| k == "cdylib"))
        })?;
        let library = library.get("name")?.as_str()?.replace('-', "_");

        // Where it is built from: the workspace and what is outside it; the packages cargo fetched; the
        // directory it is built in. rustc takes the last that fits, so the widest are first.
        let target = path(said, "target_directory")?;
        let workspace = path(said, "workspace_root")?;
        let mut aliases = vec![(workspace.clone(), "/app".to_owned())];
        let (mut forwarders, mut notices) = (Vec::new(), Vec::new());
        let used = used(said, app.get("id")?.as_str()?)?;
        for package in packages {
            let at = path(package, "manifest_path")?;
            let at = at.parent()?;
            let local = package.get("source").is_none_or(Value::is_null);
            if local && !at.starts_with(&workspace) {
                let name = package.get("name")?.as_str()?;
                aliases.push((at.to_owned(), format!("/{name}")));
            }
            if used.contains(package.get("id")?.as_str()?) {
                let list = package.pointer("/metadata/oxidroid/forwarders");
                forwarders.extend(list.and_then(Value::as_str).map(|list| at.join(list)));
                if let Some(files) = package.pointer("/metadata/oxidroid/notices") {
                    notices.push(Named {
                        package: package.get("name")?.as_str()?.to_owned(),
                        dir: at.to_owned(),
                        files: files.clone(),
                    });
                }
            }
        }
        aliases.sort_by_key(|(path, _)| path.components().count());
        let home = std::env::var_os("CARGO_HOME").map(PathBuf::from);
        let home = home.or_else(|| Some(std::env::home_dir()?.join(".cargo")))?;
        aliases.push((home, "/cargo".to_owned()));
        aliases.push((target.clone(), "/target".to_owned()));

        let resources = match says("resources") {
            Some(resources) => Some(dir.join(resources)),
            None => Some(dir.join("res")).filter(|res| res.is_dir()),
        };
        Some(App {
            name: app.get("name")?.as_str()?.to_owned(),
            manifest: dir.join(says("manifest").unwrap_or("AndroidManifest.xml")),
            manifest_path,
            dir,
            library,
            target,
            resources,
            forwarders,
            notices,
            aliases,
        })
    }

    /// Where its APK goes, if nothing else is asked for: in cargo's target directory.
    pub fn apk_path(&self) -> PathBuf {
        let file = format!("{}.apk", self.name);
        self.target.join("oxidroid").join(file)
    }

    /// Builds the app, signs it with `key`, and checks what came out.
    ///
    /// # Errors
    /// Whatever is wrong with the app, in words.
    pub fn build(&self, settings: &Settings, key: &Key) -> Result<Made, Error> {
        let manifest = fs::read_to_string(&self.manifest).map_err(Error::with(&self.manifest))?;
        let packed = self.resources()?.pack(&manifest)?;
        let about = &packed.about;
        if about.min_sdk < LEAST {
            let why = format!(
                "the app's least Android is API {}, and Rust's own library needs one of {LEAST} or later: say \
                 `android:minSdkVersion=\"{LEAST}\"`",
                about.min_sdk
            );
            return Err(Error::new(why));
        }
        if about.library.as_deref() != Some(&self.library) {
            let why = format!(
                "the manifest's android.app.lib_name is {:?}, and the library is {:?}",
                about.library.as_deref().unwrap_or_default(),
                self.library
            );
            return Err(Error::new(why));
        }
        let notices = notices::files(&self.notices)?;
        let (classes, natives) = self.classes(&about.components, about.has_code)?;

        let stubs = library::stubs(&self.target, about.min_sdk)?;
        let library = Build {
            manifest: &self.manifest_path,
            package: &self.name,
            library: &self.library,
            level: about.min_sdk,
            stubs: &stubs,
            aliases: &self.aliases,
            debug: settings.debug,
            more: &settings.cargo,
        };
        let library = library.run()?;
        let whole = fs::read(&library).map_err(Error::with(&library))?;
        let bytes = library::stripped(&library)?;
        let Built {
            exported, build_id, ..
        } = Built::read(&whole).map_err(|e| Error::at(&library, e))?;
        if let Some(name) = about
            .entry
            .iter()
            .chain(&natives)
            .find(|n| !exported.contains(*n))
        {
            return Err(Error::at(
                &library,
                format!("exports no {name}, which Android calls"),
            ));
        }
        let mut aliases = self.aliases.clone();
        aliases.extend(std::env::home_dir().map(|home| (home, String::new())));
        aliases.push((self.dir.clone(), String::new()));
        if let Some(path) = told(&whole, &aliases) {
            let why = format!(
                "the library names a directory of this machine, {}",
                path.display()
            );
            return Err(Error::new(why));
        }

        let mut files: BTreeMap<String, &[u8]> = BTreeMap::new();
        files.insert("AndroidManifest.xml".into(), &packed.manifest);
        files.insert("resources.arsc".into(), &packed.table);
        files.insert(format!("lib/arm64-v8a/lib{}.so", self.library), &bytes);
        if let Some(classes) = &classes {
            files.insert("classes.dex".into(), classes);
        }
        let named = packed.files.iter().map(|(name, bytes)| (name, bytes));
        for (name, bytes) in named.chain(&notices) {
            files.insert(name.clone(), bytes);
        }
        let entries: Vec<Entry> = files
            .iter()
            .map(|(name, data)| Entry { name, data })
            .collect();
        let apk = sign(&write(&entries)?, key)?;
        let checked = check(&apk)?;
        if checked.fingerprint != key.fingerprint() {
            return Err(Error::new("signed with another key than was given"));
        }
        if checked.build_id.is_none() {
            return Err(Error::new("the library has no build id"));
        }
        if checked.build_id != build_id {
            let why = "changed while it was packed: is it being built a second time?";
            return Err(Error::at(&library, why));
        }
        Ok(Made {
            apk,
            package: about.package.clone(),
            library: whole,
            checked,
        })
    }

    fn resources(&self) -> Result<Resources, Error> {
        let mut all = Resources::new();
        let Some(dir) = &self.resources else {
            return Ok(all);
        };
        for kind in listed(dir)? {
            for file in listed(&kind)? {
                let bytes = fs::read(&file).map_err(Error::with(&file))?;
                let name = file.strip_prefix(dir).unwrap_or(&file);
                let name: Vec<_> = name.iter().map(|part| part.to_string_lossy()).collect();
                all.add(&name.join("/"), bytes)?;
            }
        }
        Ok(all)
    }

    /// The classes that hand Android's calls to Rust, as a DEX, and the functions of the library they call. One more for each component the manifest
    /// gives a name of its own, and none if the app is to have none. `components` are the classes the manifest names.
    fn classes(
        &self,
        components: &[String],
        wanted: bool,
    ) -> Result<(Option<Vec<u8>>, Vec<String>), Error> {
        let mut all: Vec<Forwarder> = Vec::new();
        if wanted {
            for path in &self.forwarders {
                let text = fs::read_to_string(path).map_err(Error::with(path))?;
                all.extend(forwarders::parse(&text).map_err(Error::with(path))?);
            }
            if all.is_empty() {
                let why =
                    "there are no classes, so the manifest must say `android:hasCode=\"false\"`";
                return Err(Error::new(why));
            }
        }
        let ours = components.iter().filter(|c| !c.starts_with("android."));
        let ours: BTreeSet<&str> = ours.map(String::as_str).collect();
        let classes = forwarders::classes(&all, &ours, &self.library).map_err(Error::new)?;
        if !wanted {
            return Ok((None, Vec::new()));
        }
        if let Some(why) = forwarders::only_forwards(&classes, &self.library).first() {
            return Err(Error::new(format!(
                "a class that does more than it should: {why}"
            )));
        }
        let dex = oxidroid_dex::write_version(&classes, oxidroid_dex::Version::V037)
            .map_err(|e| Error::new(format!("the classes cannot be written: {e:?}")))?;
        Ok((Some(dex), forwarders::natives(&classes)))
    }
}

/// The packages that end in the app of the package `app`, by cargo's ids.
fn used<'a>(said: &'a Value, app: &'a str) -> Option<BTreeSet<&'a str>> {
    let nodes = said.pointer("/resolve/nodes")?.as_array()?;
    let mut used = BTreeSet::new();
    let mut open = vec![app];
    while let Some(id) = open.pop() {
        if !used.insert(id) {
            continue;
        }
        let node = nodes
            .iter()
            .find(|n| n.get("id").and_then(Value::as_str) == Some(id))?;
        for dep in node.get("deps")?.as_array()? {
            // `null` is a kind too: an ordinary one, neither for tests nor for a build script.
            let kinds = dep.get("dep_kinds")?.as_array()?;
            if kinds
                .iter()
                .any(|k| k.get("kind").is_some_and(Value::is_null))
            {
                open.push(dep.get("pkg")?.as_str()?);
            }
        }
    }
    Some(used)
}

/// What is in a directory, by name, without what a system hides there.
fn listed(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut all = Vec::new();
    for entry in fs::read_dir(dir).map_err(Error::with(dir))? {
        let entry = entry.map_err(Error::with(dir))?;
        if !entry.file_name().to_string_lossy().starts_with('.') {
            all.push(entry.path());
        }
    }
    all.sort();
    Ok(all)
}
