//! Report sequence numbers that outlast a restart, a clock that stepped back,
//! and a pane id that could name a file outside the state directory.

use super::*;
use crate::herdr::sequence::{DIRECTORY, pane_file};
use std::{
    cell::Cell,
    path::{Path, PathBuf},
    rc::Rc,
};

/// A clock the test sets itself, so nothing waits on the wall clock.
fn clock(micros: u64) -> (Rc<Cell<u64>>, impl Fn() -> u64 + 'static) {
    let now = Rc::new(Cell::new(micros));
    let read = Rc::clone(&now);
    (now, move || read.get())
}

/// The file `pane` keeps its last number in, inside `state`.
fn file_in(state: &Path, pane: &str) -> PathBuf {
    pane_file(&state.join(DIRECTORY), pane).unwrap()
}

/// The number `file` holds, read back as the reporter's next run reads it.
fn stored(file: &Path) -> u64 {
    std::fs::read_to_string(file)
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

#[test]
fn a_restart_with_a_stepped_back_clock_starts_above_the_last_number() {
    let dir = tempfile::tempdir().unwrap();
    let (_, ahead) = clock(9_000);
    let sent = Sequence::with_clock(Some(dir.path()), "p_1", ahead).next();
    assert_eq!(sent, 9_000);
    // The clock went back between the two runs, as an NTP correction can.
    let (_, behind) = clock(1_000);
    let restarted = Sequence::with_clock(Some(dir.path()), "p_1", behind).next();
    assert_eq!(
        restarted, 9_001,
        "a seq of {restarted} after {sent} is ignored"
    );
}

#[test]
fn the_wall_clock_is_only_a_floor() {
    let dir = tempfile::tempdir().unwrap();
    let (now, steady) = clock(10);
    let mut sequence = Sequence::with_clock(Some(dir.path()), "p_1", steady);
    assert_eq!(sequence.next(), 10);
    // A clock that steps back mid-run never lowers the number either.
    now.set(5);
    assert_eq!(sequence.next(), 11);
    // Minutes later, a restart begins at the clock rather than at 12.
    let (_, later) = clock(5_000);
    let mut restarted = Sequence::with_clock(Some(dir.path()), "p_1", later);
    assert_eq!(restarted.next(), 5_000);
    assert_eq!(restarted.next(), 5_001);
}

#[test]
fn a_number_is_on_disk_by_the_time_next_returns() {
    let dir = tempfile::tempdir().unwrap();
    let (_, steady) = clock(700);
    let mut sequence = Sequence::with_clock(Some(dir.path()), "p_1", steady);
    let number = sequence.next();
    // The reporter sends `number` only after it holds this, so a crash can
    // skip a number but never reuse one.
    assert_eq!(stored(&file_in(dir.path(), "p_1")), number);
}

#[cfg(unix)]
#[test]
fn the_reporter_starts_above_the_number_in_the_panes_file() {
    use std::os::unix::net::UnixListener;

    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("api.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let (sender, requests) = crossbeam_channel::unbounded::<Value>();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut line = String::new();
            BufReader::new(stream.try_clone().unwrap())
                .read_line(&mut line)
                .unwrap();
            let request: Value = serde_json::from_str(&line).unwrap();
            let id = request["id"].clone();
            sender.send(request).unwrap();
            writeln!(stream, "{}", json!({"id": id, "result": {"type": "ok"}})).unwrap();
        }
    });
    let state = dir.path().join("state");
    let file = file_in(&state, "p_1");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    // A number above anything this machine's clock reports, so only the file
    // can lift the next seq that high.
    let saved = u64::MAX / 2;
    std::fs::write(&file, format!("{saved}\n")).unwrap();
    let reporter = Reporter::start(
        Target {
            pane: "p_1".to_owned(),
            socket,
        },
        "Claude".to_owned(),
        None,
        Some(state),
    )
    .unwrap();
    reporter.handle().report(Activity::Idle);
    let report = requests.recv_timeout(Duration::from_secs(10)).unwrap();
    assert_eq!(report["method"], "pane.report_agent");
    let sent = report["params"]["seq"].as_u64().unwrap();
    assert!(sent > saved, "a seq of {sent} below {saved} is ignored");
    assert!(stored(&file) >= sent);
    reporter.close();
}

#[test]
fn each_pane_keeps_its_own_numbers() {
    let dir = tempfile::tempdir().unwrap();
    let (_, steady) = clock(100);
    let mut first = Sequence::with_clock(Some(dir.path()), "p_1", steady);
    let (_, same) = clock(100);
    let mut second = Sequence::with_clock(Some(dir.path()), "p_2", same);
    assert_eq!(first.next(), 100);
    assert_ne!(file_in(dir.path(), "p_1"), file_in(dir.path(), "p_2"));
    // The second pane keeps its own file, so the first pane's numbers are
    // not its floor.
    assert_eq!(second.next(), 100);
    assert_eq!(first.next(), 101);
}

#[test]
fn an_unknown_state_directory_still_gives_increasing_numbers() {
    let (_, steady) = clock(50);
    let mut sequence = Sequence::with_clock(None, "p_1", steady);
    assert_eq!(sequence.next(), 50);
    assert_eq!(sequence.next(), 51);
}

#[test]
fn a_file_that_is_not_a_number_starts_at_the_clock() {
    let dir = tempfile::tempdir().unwrap();
    let file = file_in(dir.path(), "p_1");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "9000 and a half\n").unwrap();
    let (_, steady) = clock(1_234);
    assert_eq!(
        Sequence::with_clock(Some(dir.path()), "p_1", steady).next(),
        1_234
    );
}

#[test]
fn a_saved_number_at_the_top_does_not_overflow() {
    let dir = tempfile::tempdir().unwrap();
    let file = file_in(dir.path(), "p_1");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, format!("{}\n", u64::MAX)).unwrap();
    let mut sequence = Sequence::with_clock(Some(dir.path()), "p_1", || 0);
    assert_eq!(sequence.next(), u64::MAX);
    // The wedge is steady: a maxed file means every later report from this
    // pane carries the same number until the file is removed.
    assert_eq!(sequence.next(), u64::MAX);
}

#[test]
fn a_pane_id_that_names_a_path_stays_in_the_directory() {
    let state = Path::new("state");
    let directory = state.join(DIRECTORY);
    for pane in [
        "..",
        "../p_1",
        "../../p_1",
        "a/b",
        "/etc/passwd",
        "c:\\pane",
        "p 1",
        "p.1",
        "p\u{0}1",
        "p\u{e9}1",
        "%2E%2E",
    ] {
        let file = pane_file(&directory, pane).unwrap();
        assert_eq!(file.parent(), Some(directory.as_path()), "{pane:?}");
        let name = file.file_name().unwrap().to_string_lossy();
        assert!(name.ends_with(".seq"), "{pane:?} named {name}");
        assert!(!name.contains(".."), "{pane:?} named {name}");
    }
    // A pane id is not escaped twice into another pane's file.
    assert_ne!(pane_file(&directory, ".."), pane_file(&directory, "%2E%2E"));
}

#[test]
fn an_empty_pane_id_names_no_file() {
    assert_eq!(pane_file(Path::new("state"), ""), None);
    assert_eq!(
        Sequence::with_clock(Some(Path::new("state")), "", || 3).next(),
        3
    );
}

#[cfg(unix)]
#[test]
fn a_state_directory_it_cannot_write_leaves_the_number_in_memory() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    std::fs::create_dir_all(&state).unwrap();
    std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o500)).unwrap();
    let (_, steady) = clock(80);
    let mut sequence = Sequence::with_clock(Some(&state), "p_1", steady);
    assert_eq!(sequence.next(), 80);
    assert_eq!(sequence.next(), 81);
    std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o700)).unwrap();
}
