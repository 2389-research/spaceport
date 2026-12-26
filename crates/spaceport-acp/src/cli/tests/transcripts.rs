use super::*;

const SESSION: &str = "01234567-89ab-4cde-8123-456789abcdef";

#[test]
fn observe_reads_only_codex_and_claude_transcripts() {
    for agent in ["gemini", "pi", "Codex", "--pane"] {
        assert_eq!(
            parse(args(&["observe", agent, SESSION, "123", "456"])),
            Err(Error::TranscriptAgent)
        );
    }
    assert_eq!(parse(args(&["observe"])), Err(Error::TranscriptAgent));
    let Ok(Parsed::Observe(options)) = parse(args(&["observe", "claude", SESSION, "1", "2"]))
    else {
        panic!("observe")
    };
    assert_eq!(options.agent, TranscriptAgent::Claude);
}

#[test]
fn help_is_accepted_anywhere_in_observe() {
    for list in [
        &["observe", "-h"][..],
        &["observe", "codex", "--help"],
        &["observe", "codex", SESSION, "123", "456", "--help"],
    ] {
        assert_eq!(parse(args(list)), Ok(Parsed::Help), "{list:?}");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn process_probe_accepts_only_bounded_positive_pids() {
    assert!(parse(args(&["observe-processes", "123", "456"])).is_ok());
    for invalid in ["0", "-1", "4294967295", "123x"] {
        assert!(parse(args(&["observe-processes", invalid])).is_err());
    }
    assert!(parse(args(&["observe-processes"])).is_err());
    let mut many = vec!["observe-processes"];
    many.extend(std::iter::repeat_n("1", 257));
    assert!(parse(args(&many)).is_err());
}
