// ABOUTME: Verifies a file too large to read is still copied whole beside it.
// ABOUTME: Reads the copy back, so a file kept in pieces is kept exactly.
use super::*;

#[test]
fn keeps_a_copy_of_a_file_too_large_to_hold() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.json");
    let oversized = vec![b'o'; 3 * 1024 * 1024];
    fs::write(&path, &oversized).unwrap();
    // Too large for the bounds its caller reads it with.
    assert!(matches!(
        read(&path, 1024),
        Err(Error::Size { limit: 1024, .. })
    ));

    let copy = preserve_rejected_file(&path, oversized.len() as u64).unwrap();
    assert_eq!(copy.parent(), Some(directory.path()));
    assert!(
        copy.file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("state.json.rejected-")
    );
    assert_eq!(fs::read(&copy).unwrap(), oversized);
    // The source is where the caller left it.
    assert_eq!(fs::read(&path).unwrap(), oversized);
}

#[test]
fn a_file_over_the_copy_limit_leaves_no_partial_backup() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.json");
    fs::write(&path, b"12345").unwrap();
    assert!(matches!(
        preserve_rejected_file(&path, 4),
        Err(Error::Size { path: rejected, limit: 4 }) if rejected == path
    ));
    assert_eq!(fs::read(&path).unwrap(), b"12345");
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn reports_the_typed_cause_when_the_copy_cannot_be_made() {
    use std::{error::Error as _, os::unix::fs::PermissionsExt};

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.json");
    fs::write(&path, b"{}").unwrap();
    fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o500)).unwrap();
    let error = preserve_rejected_file(&path, 2);
    fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let error = error.unwrap_err();
    assert!(matches!(&error, Error::Io(_)));
    let source = error.source().unwrap().downcast_ref::<io::Error>().unwrap();
    assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
}
