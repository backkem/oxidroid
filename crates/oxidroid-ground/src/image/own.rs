//! The files of the phone that are ours and not the image's: what its hardware is, where Android has a maker say so.

/// A file of ours: its place on the phone, and what it says.
pub(crate) const FILES: [(&str, &str); 5] = [
    ("vendor/etc/cgroups.json", GROUPS),
    ("odm/etc/fstab.cutf_cvm", MOUNTS),
    ("odm/etc/permissions/oxidroid_hardware.xml", ABSENT),
    ("vendor_dlkm/etc/build.prop", GRAPHICS),
    ("system_dlkm/etc/build.prop", FIRST_START),
];

/// What Android mounts at its start, which it looks for by the name of the hardware.
const MOUNTS: &str = "\
# The one file system to mount: /data, in memory, and empty at every first start. There is no disk to keep it on, so none is
# encrypted either.
#<what>  <where>  <kind>  <how>                              <more>
tmpfs    /data    tmpfs   nosuid,nodev,noatime,mode=0771     defaults
";

/// What the virtual phone of the image has and this one has not. Its own comes from programs on its host.
const ABSENT: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<permissions>
    <unavailable-feature name="android.hardware.bluetooth" />
    <unavailable-feature name="android.hardware.bluetooth_le" />
    <unavailable-feature name="android.hardware.bluetooth_le.channel_sounding" />
    <unavailable-feature name="android.hardware.wifi" />
    <unavailable-feature name="android.hardware.wifi.direct" />
    <unavailable-feature name="android.hardware.wifi.passpoint" />
    <unavailable-feature name="android.hardware.uwb" />
</permissions>
"#;

/// There is no GPU: what is behind a window that lets it through is not blurred, which a processor would do for each picture.
const GRAPHICS: &str = "ro.surface_flinger.supports_background_blur=0\n";

/// At its first start Android makes machine code of all its apps and of its own modules, for the starts to come. Here that takes
/// longer than all else, and most starts are first ones. It checks the code as it loads it instead.
const FIRST_START: &str = "\
pm.dexopt.first-boot=skip
dalvik.vm.disable-odrefresh=true
";

/// The kernel has the one tree of process groups that is Linux's today, and not the older ones, each for one thing, that Android also
/// asks for. It goes on without those that are optional, and there is one processor and no disk to share out by them.
const GROUPS: &str = r#"{
  "Cgroups": [
    { "Controller": "blkio", "Path": "/dev/blkio", "Mode": "0775", "UID": "system", "GID": "system", "Optional": true },
    { "Controller": "cpu", "Path": "/dev/cpuctl", "Mode": "0755", "UID": "system", "GID": "system", "Optional": true },
    { "Controller": "cpuset", "Path": "/dev/cpuset", "Mode": "0755", "UID": "system", "GID": "system", "Optional": true }
  ]
}
"#;
