// ABOUTME: Verifies Windows verbatim drive prefixes stay local while UNC, device, and /net shares are refused.
// ABOUTME: Checks step-by-step symlink resolution rejects loops and remote targets before opening.
#![allow(clippy::unwrap_used)]
use std::{
    ffi::OsStr,
    path::{Path, Prefix},
};

use super::{Unresolved, is_remote, is_remote_with_prefix, real_path};

#[test]
fn windows_disk_and_verbatim_disk_prefixes_are_local_while_other_prefixes_are_remote() {
    assert!(!is_remote_with_prefix(
        Path::new(r"\\?\C:\Users\demo\shot.png"),
        Some(Prefix::VerbatimDisk(b'C')),
    ));
    assert!(!is_remote_with_prefix(
        Path::new(r"C:\Users\demo\shot.png"),
        Some(Prefix::Disk(b'C')),
    ));
    for (raw, prefix) in [
        (
            r"\\server\share\shot.png",
            Prefix::UNC(OsStr::new("server"), OsStr::new("share")),
        ),
        (
            r"\\?\UNC\server\share\shot.png",
            Prefix::VerbatimUNC(OsStr::new("server"), OsStr::new("share")),
        ),
        (
            r"\\.\UNC\server\share\shot.png",
            Prefix::DeviceNS(OsStr::new("UNC")),
        ),
        (
            r"\\?\GLOBALROOT\Device\Mup\server\share\shot.png",
            Prefix::Verbatim(OsStr::new("GLOBALROOT")),
        ),
    ] {
        assert!(
            is_remote_with_prefix(Path::new(raw), Some(prefix)),
            "{raw} must be treated as remote"
        );
    }
}

#[cfg(windows)]
#[test]
fn windows_verbatim_local_paths_are_not_refused_as_network_shares() {
    assert!(!is_remote(Path::new(r"\\?\C:\Users\demo\shot.png")));
    assert!(!is_remote(Path::new(r"C:\Users\demo\shot.png")));
    for share in [
        r"\\server\share\shot.png",
        "//server/share/shot.png",
        r"\\?\UNC\server\share\shot.png",
        r"\\.\UNC\server\share\shot.png",
        r"\\?\GLOBALROOT\Device\Mup\server\share\shot.png",
    ] {
        assert!(is_remote(Path::new(share)), "{share}");
        assert_eq!(real_path(Path::new(share)), Err(Unresolved::Remote));
    }
}

#[cfg(unix)]
#[test]
fn unix_share_prefixes_autofs_and_symlink_loops_are_refused() {
    for share in [
        "/net/host/share/a.png",
        "//server/share/a.png",
        r"\\server\share\a.png",
    ] {
        assert!(is_remote(Path::new(share)), "{share}");
        assert_eq!(real_path(Path::new(share)), Err(Unresolved::Remote));
    }
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("ok.txt");
    std::fs::write(&file, "ok").unwrap();
    assert!(!is_remote(&file));
    assert!(real_path(&file).is_ok());

    let loop_link = dir.path().join("loop");
    std::os::unix::fs::symlink("loop", &loop_link).unwrap();
    assert_eq!(real_path(&loop_link), Err(Unresolved::Loop));

    let remote_link = dir.path().join("autofs");
    std::os::unix::fs::symlink("/net/elsewhere/share", &remote_link).unwrap();
    assert_eq!(real_path(&remote_link), Err(Unresolved::Remote));
}
