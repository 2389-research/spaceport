// ABOUTME: Pins the command line pi starts with, its picture extension included.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::{ffi::OsString, path::Path};

use super::*;

fn started(load: Option<&str>) -> Vec<String> {
    args(load)
        .unwrap()
        .into_iter()
        .map(|arg: OsString| arg.into_string().unwrap())
        .collect()
}

#[test]
fn pi_runs_its_rpc_mode() {
    assert_eq!(started(None)[..2], ["--mode", "rpc"]);
}

#[test]
fn pi_starts_with_the_extension_that_bounds_a_request() {
    let args = started(None);
    let at = args
        .iter()
        .position(|arg| arg == "--extension")
        .unwrap_or_else(|| panic!("no extension in {args:?}"));
    let path = Path::new(&args[at + 1]);
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        extension::SOURCE,
        "the extension pi loads is this program's own copy"
    );
}

#[test]
fn the_extension_is_written_beside_a_loaded_session_argument() {
    let args = started(Some("s-1"));
    assert_eq!(args[args.len() - 2..], ["--session", "s-1"]);
    assert!(
        args.iter().any(|arg| arg == "--extension"),
        "the extension comes before the session: {args:?}"
    );
}

#[test]
fn the_same_source_writes_one_extension_file() {
    let first = args(None).unwrap();
    let second = args(None).unwrap();
    assert_eq!(first[3], second[3], "the name holds the source's hash");
    assert!(
        Path::new(&first[3]).is_file(),
        "{}",
        Path::new(&first[3]).display()
    );
}
