// ABOUTME: Exercises real OSC 7501 reports across arbitrary terminal read boundaries.
// ABOUTME: Checks lifecycle, privacy, capability queries and protocol limits.
use super::*;
use spaceport_backend::program::{Kind, State};

#[test]
fn codex_records_survive_fragmentation_and_replace_their_fields() {
    let bytes = b"\x1b]7501;state=working:app=codex:progress=13\x1b\\\x1b]7501;state=blocked:kind=permission:id=q\x07";
    for cut in 0..=bytes.len() {
        let mut term = emulator(10, 2);
        term.feed(&bytes[..cut]);
        term.feed(&bytes[cut..]);
        assert_eq!(
            term.programs().attention().unwrap().kind,
            Some(Kind::Permission)
        );
        assert_eq!(term.programs().app("q"), Some("codex"));
        term.feed(b"\x1b]7501;state=clear:id=q\x07");
        assert_eq!(term.programs().attention().unwrap().progress, Some(13));
        term.feed(b"\x1b]7501;state=idle:state=done:future=x\x07\x1b]133;A\x07");
        let status = term.programs().attention().unwrap();
        assert_eq!(status.state, State::Done);
        assert_eq!(status.progress, None);
        assert_eq!(term.programs().app(""), None);
        term.feed(b"\x1bc");
        assert_eq!(term.programs().attention(), None);
    }
}

#[test]
fn invalid_reports_never_replace_the_last_valid_one() {
    let mut term = emulator(10, 2);
    term.feed(b"\x1b]7501;state=working:msg=SGk\x07");
    for bad_id in [b"bad id".as_slice(), b"\xff", b"\x00"] {
        term.feed(b"\x1b]7501;state=clear:id=");
        term.feed(bad_id);
        term.feed(b"\x07");
        assert_eq!(term.programs().attention().unwrap().state, State::Working);
    }
    for invalid in [
        "id=",
        "id=a//b",
        "state=future",
        "title=A",
        "msg=Cg==",
        "msg=/w==",
        &format!("title={}", "a".repeat(257)),
        &format!("id={}", "a".repeat(33)),
        &format!("extra={}", "a".repeat(4096)),
    ] {
        term.feed(format!("\x1b]7501;state=done:{invalid}\x07").as_bytes());
        assert_eq!(term.programs().attention().unwrap().state, State::Working);
    }
    term.feed(b"\x1b]7501;state=done\x18\x1b]7501;state=error\x1b[0m");
    assert_eq!(term.programs().attention().unwrap().state, State::Working);
    term.feed(b"\x1b]133;A;foo\x07");
    assert_eq!(term.programs().attention(), None);
}

#[test]
fn clear_removes_only_the_named_subtree_and_overflow_evicts_oldest() {
    let mut term = emulator(10, 2);
    for id in ["a", "a/b", "aa"] {
        term.feed(format!("\x1b]7501;id={id}:state=working:app=codex\x07").as_bytes());
    }
    term.feed(b"\x1b]7501;id=a:state=clear\x07");
    assert_eq!(term.programs().app("a/b"), None);
    assert_eq!(term.programs().app("aa"), Some("codex"));
    for n in 0..256 {
        term.feed(format!("\x1b]7501;id={n}:state=idle\x07").as_bytes());
    }
    assert_eq!(term.programs().app("aa"), None);
    assert_eq!(term.programs().attention().unwrap().state, State::Idle);
    term.feed(b"\x1b]7501;state=clear\x07");
    assert_eq!(term.programs().attention(), None);
}
