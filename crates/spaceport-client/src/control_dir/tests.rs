// ABOUTME: Pins that a killed SSH master's leftover control directory is passed over and kept.
// ABOUTME: Covers the crash-leftover retry and a directory that cannot be made at all.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

#[test]
fn a_directory_an_ended_process_left_is_passed_over_and_kept() {
    let temp = tempfile::tempdir().unwrap();
    let first = ControlDir::create_in(temp.path(), "mux").unwrap();
    let name = first.path().file_name().unwrap().to_str().unwrap();
    let (stem, number) = name.rsplit_once('-').unwrap();
    let number: u64 = number.parse().unwrap();
    // What a killed process that had this process's ID would leave.
    let left: Vec<PathBuf> = (number + 1..number + 9)
        .map(|number| temp.path().join(format!("{stem}-{number}")))
        .collect();
    for path in &left {
        std::fs::create_dir(path).unwrap();
    }

    let dir = ControlDir::create_in(temp.path(), "mux").unwrap();
    assert!(!left.iter().any(|path| path == dir.path()));
    drop(dir);
    assert!(left.iter().all(|path| path.is_dir()));
}

#[test]
fn a_directory_that_cannot_be_made_is_an_error() {
    let temp = tempfile::tempdir().unwrap();
    let missing = temp.path().join("missing");
    let error = ControlDir::create_in(&missing, "mux").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
}
