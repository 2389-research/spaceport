#![allow(clippy::unwrap_used)]

use super::*;
use std::os::unix::fs::PermissionsExt as _;

fn mode(path: &std::path::Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn an_exported_log_is_readable_by_this_user_alone() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("spaceport.jsonl");
    write_export(&path, "line\n").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "line\n");
    assert_eq!(mode(&path), 0o600);
}

#[test]
fn replacing_a_wider_file_narrows_it_before_the_log_lands() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("spaceport.jsonl");
    std::fs::write(&path, "an older and longer file\n").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    write_export(&path, "line\n").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "line\n");
    assert_eq!(mode(&path), 0o600);
}
