//! An app's manifest and resources together, in the forms they have in an APK.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use roxmltree::Node;

use crate::Resources;
use crate::error::Error;
use crate::platform::Platform;
use crate::value::Names;
use crate::xml::{self, ANDROID};

/// An app's manifest and resources as the APK holds them.
#[derive(Clone, Debug)]
pub struct Packed {
    /// `AndroidManifest.xml`, in its binary form.
    pub manifest: Vec<u8>,
    /// `resources.arsc`, the table of the resources; every APK has one.
    pub table: Vec<u8>,
    /// The resources that are files, by their names in the APK, in the order of the names.
    pub files: Vec<(String, Vec<u8>)>,
    /// What the manifest says that whoever builds the app must know.
    pub about: About,
}

/// What a manifest says of its app.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct About {
    /// The app's name among all apps.
    pub package: String,
    /// The least API level it runs on.
    pub min_sdk: u32,
    /// The API level it was made for.
    pub target_sdk: u32,
    /// Whether there are classes in it (`android:hasCode`, which is true if it is not said).
    pub has_code: bool,
    /// The native library Android's `NativeActivity` loads (`android.app.lib_name`), without `lib` and `.so`;
    /// Android's own word for it is `main`.
    pub library: Option<String>,
    /// The function of it that `NativeActivity` calls first; `None` if the manifest names no such activity.
    pub entry: Option<String>,
    /// The classes its application, activities, services, receivers and providers are, in the order they are
    /// written, with the package's name before one that begins with a dot.
    pub components: Vec<String>,
    /// The permissions it asks for, in the order they are written.
    pub permissions: Vec<String>,
}

impl Resources {
    /// Packs the resources with the manifest that names them.
    ///
    /// # Errors
    /// The manifest or a resource says something Android does not know, or that is not there; or the
    /// manifest leaves out its package, or its least API level.
    pub fn pack(&self, manifest: &str) -> Result<Packed, Error> {
        const FILE: &str = "AndroidManifest.xml";
        let platform = Platform::new();
        let document = xml::parse(manifest).map_err(|e| e.within(FILE))?;
        let about = about(document.root_element()).map_err(|e| e.within(FILE))?;
        let names = Names {
            own: self,
            platform: &platform,
        };
        let manifest = xml::compile(&document, &names, true).map_err(|e| e.within(FILE))?;
        let (table, mut files) = self.table(&about.package, &platform)?;
        files.sort();
        Ok(Packed {
            manifest,
            table,
            files,
            about,
        })
    }
}

fn about(root: Node) -> Result<About, Error> {
    if !root.has_tag_name("manifest") {
        return Err(Error::at(
            xml::line(root),
            "its first element is no `manifest`",
        ));
    }
    let says = |node: Node, name: &str| node.attribute((ANDROID, name)).map(str::to_owned);
    let all = |kind: &'static str| root.descendants().filter(move |n| n.has_tag_name(kind));
    let package = root.attribute("package");
    let package = package.ok_or_else(|| Error::new("`manifest` says no `package`"))?;
    let part = |p: &str| {
        p.starts_with(|c: char| c.is_ascii_alphabetic())
            && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    if !package.contains('.') || !package.split('.').all(part) {
        let why = alloc::format!("`{package}` is no package: words with a dot between them");
        return Err(Error::at(xml::line(root), why));
    }
    let level = |name| {
        let text = all("uses-sdk").find_map(|n| says(n, name));
        text.and_then(|t| t.parse::<u32>().ok())
    };
    let min_sdk = level("minSdkVersion");
    let min_sdk = min_sdk.ok_or_else(|| Error::new("no `uses-sdk` with a minSdkVersion"))?;
    let told = |name: &str| {
        all("meta-data")
            .find(|n| says(*n, "name").as_deref() == Some(name))
            .and_then(|n| says(n, "value"))
    };
    let native = Some("android.app.NativeActivity");
    let native = all("activity").any(|n| says(n, "name").as_deref() == native);
    let entry = || told("android.app.func_name").unwrap_or("ANativeActivity_onCreate".into());
    const COMPONENTS: [&str; 5] = ["application", "activity", "service", "receiver", "provider"];
    let components = root.descendants();
    let components = components.filter(|n| COMPONENTS.contains(&n.tag_name().name()));
    let components = components.filter_map(|n| says(n, "name"));
    let whole = |name: String| match name.starts_with('.') {
        true => alloc::format!("{package}{name}"),
        false => name,
    };
    Ok(About {
        package: package.to_owned(),
        min_sdk,
        target_sdk: level("targetSdkVersion").unwrap_or(min_sdk),
        has_code: !all("application").any(|n| says(n, "hasCode").as_deref() == Some("false")),
        library: told("android.app.lib_name"),
        entry: native.then(entry),
        components: components.map(whole).collect(),
        permissions: all("uses-permission")
            .filter_map(|n| says(n, "name"))
            .collect(),
    })
}
