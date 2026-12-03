// ABOUTME: Checks that Herdr discovery skips candidates that cannot run.
// ABOUTME: A plain file or a folder named herdr must not hide a real one later on PATH.
use super::*;
use std::os::unix::fs::PermissionsExt;

#[test]
fn a_candidate_without_an_execute_bit_does_not_hide_a_working_one() {
    let root = tempfile::tempdir().unwrap();
    let plain = root.path().join("plain");
    let folder = root.path().join("folder");
    let working = root.path().join("working");
    for dir in [&plain, &folder, &working] {
        std::fs::create_dir(dir).unwrap();
    }
    std::fs::write(plain.join(NAME), "not a program").unwrap();
    std::fs::set_permissions(plain.join(NAME), std::fs::Permissions::from_mode(0o644)).unwrap();
    std::fs::create_dir(folder.join(NAME)).unwrap();
    std::fs::write(working.join(NAME), "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(working.join(NAME), std::fs::Permissions::from_mode(0o755)).unwrap();
    let found = installed_executable([plain.join(NAME), folder.join(NAME), working.join(NAME)]);
    assert_eq!(found.unwrap(), working.join(NAME));
    let missing = installed_executable([plain.join(NAME)]).unwrap_err();
    assert!(is_missing_installation(&missing));
}
