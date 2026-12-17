use super::*;

// The offer and the result speak for the skill this app writes. English is
// the fallback every locale inherits message by message, and the only
// supported locale, so it is what these checks read.

/// Everything a person reads about this skill: the offer, where it went, the
/// Settings section and row, and the command that installs it.
const SKILL_MESSAGES: [&str; 8] = [
    "commands-install-browser-skill",
    "settings-general-browser-skill",
    "settings-general-browser-skill-description",
    "settings-general-section-browser-skill",
    "window-notices-skill-installed-at",
    "window-notices-skill-offer-body",
    "window-notices-skill-offer-detail",
    "window-notices-skill-offer-title",
];

/// What this app no longer has, so nothing about the skill may promise it.
/// The browser command family is gone and a page opens in the system browser.
const REMOVED: [&str; 6] = [
    "browser skill",
    "browser tab",
    "embedded browser",
    "html draft",
    "pin",
    "webview",
];

/// Each thing the offer body says an agent can do, and the command line in
/// the skill that does it.
const PROMISES: [(&str, &str); 8] = [
    ("a note on a worktree", "spaceport notes set"),
    ("host load", "spaceport host load"),
    ("idle age", "spaceport ui agent-idle"),
    ("start a chat", "spaceport chat new"),
    ("windows", "spaceport window"),
    ("tabs", "spaceport tab"),
    ("settings", "spaceport config get"),
    (
        "web address or a file",
        "Share a web URL or file path with the user",
    ),
];

/// `id`'s English text. A message the catalog lacks comes back as its id.
fn english(id: &str) -> String {
    let text = crate::i18n::english(id, &[]);
    assert_ne!(text, id, "no English message is named {id}");
    text
}

/// `text` with its lines joined, so a wrapped line still reads as one.
fn unwrapped(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The result of installing the skill at one `path`.
fn installed_at(path: &str) -> String {
    crate::i18n::english(
        "window-notices-skill-installed-at",
        &[("path", crate::i18n::FluentValue::from(path.to_owned()))],
    )
}

/// The result of installing the skill in `count` places.
fn installed_places(count: usize) -> String {
    crate::i18n::english(
        "window-notices-skill-installed-places",
        &[("count", crate::i18n::FluentValue::from(count))],
    )
}

/// The file and the two agent directories the offer names are the ones
/// `install` writes, so moving either keeps the offer true.
#[test]
fn the_offer_says_where_the_skill_goes() {
    let detail = english("window-notices-skill-offer-detail");
    assert!(
        detail.contains(&format!("{NAME}/SKILL.md")),
        "the offer names no {NAME}/SKILL.md: {detail}"
    );
    for root in ROOTS {
        assert!(
            detail.contains(&format!("~/{root}/skills")),
            "the offer names no {root}/skills: {detail}"
        );
    }
}

/// A reader deciding whether to install this must not be told about pages,
/// tabs or pinned notes the app removed.
#[test]
fn nothing_about_the_skill_promises_what_the_app_removed() {
    for message in SKILL_MESSAGES {
        let text = english(message).to_lowercase();
        for removed in REMOVED {
            assert!(
                !text.contains(removed),
                "{message} promises a removed {removed}: {text}"
            );
        }
    }
}

/// Every promise in the offer is a command the installed skill teaches.
#[test]
fn the_offer_promises_only_commands_the_skill_teaches() {
    let body = english("window-notices-skill-offer-body");
    let skill = unwrapped(SKILL);
    for (promise, command) in PROMISES {
        assert!(body.contains(promise), "the offer never mentions {promise}");
        assert!(
            skill.contains(command),
            "the skill does not teach `{command}`, which the offer promises"
        );
    }
}

/// The result says what was installed and where, for one place and several.
#[test]
fn the_result_names_the_agent_skill_and_where_it_landed() {
    let path = "/Users/a b/it's/.claude/skills/spaceport/SKILL.md";
    let at = installed_at(path);
    assert!(at.contains("agent skill"), "{at}");
    assert!(at.contains(path), "{at}");

    // A count of one reads as one place, and of several as places.
    let one = installed_places(1);
    assert!(one.contains("agent skill"), "{one}");
    assert!(one.contains("1 place"), "{one}");
    assert!(!one.contains("places"), "{one}");
    let two = installed_places(2);
    assert!(two.contains("agent skill"), "{two}");
    assert!(two.contains("2 places"), "{two}");
}
