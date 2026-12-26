// ABOUTME: Distinguish reported requests from hints in untrusted screen text.
// ABOUTME: Do not turn routine progress or a recovered failure into a blocker.
use super::*;

#[::std::prelude::v1::test]
fn terminal_phrasing_can_only_suggest_a_check() {
    for text in [
        "Should I test the updater before release?",
        "Ready for review.",
    ] {
        assert_eq!(hint(text), Some(Step::Review));
    }
    for text in [
        "The build is blocked until signing is fixed.",
        "Signing failed.",
        "10 failed.",
        "Signing failed. Smoke checks passed.",
        "Blocked by an expired profile.",
        "Reconnect timed out on the second wake.",
    ] {
        assert_eq!(hint(text), Some(Step::Investigate));
    }
    for text in [
        "18 passed, 0 failed.",
        "No failures. No blockers.",
        "No tests failed.",
        "Build failed. Fixed it and reran successfully.",
        "No longer blocked by signing.",
        "Build failed. Rerun passed.",
        "The build is no longer blocked.",
        "Fixed the tab order.",
        "Updated the failed tests.",
        "Does parsing work? Yes, all tests passed.",
    ] {
        assert_eq!(hint(text), None, "{text}");
    }
}
