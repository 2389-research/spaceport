use super::*;
use crate::assist::{History, Prompt, completions, next_mode, step};

fn command(name: &str) -> SlashCommand {
    SlashCommand {
        description: String::new(),
        hint: None,
        name: name.to_owned(),
    }
}

fn select(id: &str, category: OptionCategory, choices: &[&str], current: &str) -> ConfigOption {
    ConfigOption {
        category,
        description: None,
        id: id.to_owned(),
        kind: OptionKind::Select {
            choices: choices
                .iter()
                .map(|choice| Choice {
                    description: None,
                    group: None,
                    id: (*choice).to_owned(),
                    name: choice.to_uppercase(),
                })
                .collect(),
            current: current.to_owned(),
        },
        name: id.to_owned(),
    }
}

fn shown(text: &str) -> Option<Prompt> {
    Some(Prompt {
        id: None,
        text: text.to_owned(),
    })
}

fn own(text: &str, id: CommandId) -> Option<Prompt> {
    Some(Prompt {
        id: Some(id),
        text: text.to_owned(),
    })
}

fn gone() -> Option<Prompt> {
    Some(Prompt::default())
}

#[test]
fn slash_commands_complete_a_name_being_typed() {
    let mut transcript = Transcript::new("Claude");
    transcript.commands = vec![command("review"), command("reset"), command("init")];
    let names = |text| {
        completions(&transcript, text)
            .into_iter()
            .map(|command| command.name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(names("/re"), ["review", "reset"]);
    assert_eq!(names("/"), ["review", "reset", "init"]);
    assert!(names("/review").is_empty(), "already complete");
    assert!(names("/review this").is_empty());
    assert!(names("re").is_empty());
}

#[test]
fn history_steps_back_and_forth() {
    let mut transcript = Transcript::new("Claude");
    let mut history = History::default();
    assert_eq!(history.older(&transcript), None);
    transcript.entries = vec![
        user(1, "one"),
        agent(2, "ok"),
        user(3, "two"),
        user(4, "two"),
    ];
    assert_eq!(history.older(&transcript), shown("two"));
    assert_eq!(history.older(&transcript), shown("one"));
    assert_eq!(history.older(&transcript), shown("one"));
    assert_eq!(history.newer(), shown("two"));
    assert_eq!(history.newer(), gone());
    assert!(!history.recalling());
}

fn with_files(id: u64, text: &str, files: usize) -> Entry {
    Entry {
        id: EntryId(id),
        kind: EntryKind::User {
            text: text.to_owned(),
            files,
        },
    }
}

#[test]
fn history_recalls_prompts_from_every_client_and_the_queue() {
    let mut transcript = Transcript::new("Claude");
    transcript.entries = vec![
        user(1, "replayed"),
        with_files(2, "look\n\u{1f4ce} notes.md\n\u{1f4ce} shot.png", 2),
        with_files(3, "\u{1f4ce} only.png", 1),
    ];
    transcript.queued = vec![Queued {
        attachments: Vec::new(),
        id: CommandId::random(),
        text: "waiting".to_owned(),
    }];
    let mut history = History::default();
    assert_eq!(history.older(&transcript), shown("waiting"));
    assert_eq!(
        history.older(&transcript),
        shown("look"),
        "files are not text"
    );
    assert_eq!(history.older(&transcript), shown("replayed"));
}

#[test]
fn history_recalls_a_prompt_a_launch_could_not_deliver() {
    let mut transcript = Transcript::new("Claude");
    let mut history = History::default();
    // A launch that ended before the program answered kept these, and no
    // transcript shows them: nothing else can give their words back.
    let (lost, also) = (CommandId::random(), CommandId::random());
    history.restore("lost", lost);
    history.restore("also lost", also);
    assert_eq!(history.older(&transcript), own("also lost", also));
    assert_eq!(history.older(&transcript), own("lost", lost));
    // What the conversation shows is older than what a launch kept for its
    // person, so stepping on reaches it.
    history.stop();
    transcript.entries = vec![user(1, "shown")];
    assert_eq!(history.older(&transcript), own("also lost", also));
    assert_eq!(history.older(&transcript), own("lost", lost));
    assert_eq!(history.older(&transcript), shown("shown"));
}

#[test]
fn history_keeps_prompts_that_carried_files_alone() {
    let transcript = Transcript::new("Claude");
    let mut history = History::default();
    // A prompt whose words were all in the file it carried is one a person
    // can still want back, files and all, and no transcript shows it.
    let only = CommandId::random();
    history.restore("", only);
    assert_eq!(history.older(&transcript), own("", only));
}

#[test]
fn history_steps_onto_each_prompt_this_view_made_by_its_own_submit() {
    let transcript = Transcript::new("Claude");
    let mut history = History::default();
    // Two prompts with the same words, whose files differ, stay apart: each
    // step names the submit it came from, so recall gives back its own.
    let (first, second) = (CommandId::random(), CommandId::random());
    history.restore("Review this", first);
    history.restore("Review this", second);
    assert_eq!(history.older(&transcript), own("Review this", second));
    assert_eq!(history.older(&transcript), own("Review this", first));
}

#[test]
fn history_keeps_a_restored_prompt_apart_from_a_matching_transcript_entry() {
    let mut transcript = Transcript::new("Claude");
    transcript.entries = vec![user(1, "lost"), user(2, "one")];
    let mut history = History::default();
    let lost = CommandId::random();
    history.restore("lost", lost);
    assert_eq!(history.older(&transcript), own("lost", lost));
    assert_eq!(history.older(&transcript), shown("one"));
    assert_eq!(history.older(&transcript), shown("lost"));
}

#[test]
fn history_keeps_a_file_only_sibling_through_resend_and_echo() {
    let mut transcript = Transcript::new("Claude");
    let mut history = History::default();
    let (first, second) = (CommandId::random(), CommandId::random());
    history.restore("", first);
    history.restore("", second);
    assert_eq!(history.older(&transcript), own("", second));
    let resend = CommandId::random();
    history.push("", Some(resend), &transcript);
    history.discard_restored(second);
    assert_eq!(history.older(&transcript), own("", resend));
    assert_eq!(history.older(&transcript), own("", first));
    history.stop();
    transcript
        .entries
        .push(with_files(1, "\u{1f4ce} second.png", 1));
    assert_eq!(history.older(&transcript), own("", first));
}

#[test]
fn history_keeps_typed_lines_that_look_like_files() {
    let mut transcript = Transcript::new("Claude");
    transcript.entries = vec![
        user(1, "\u{1f4ce} typed"),
        user(2, "summarize\n\u{1f4ce} keep this line"),
        with_files(3, "see\n\u{1f4ce} mine\n\u{1f4ce} shot.png", 1),
    ];
    let mut history = History::default();
    assert_eq!(history.older(&transcript), shown("see\n\u{1f4ce} mine"));
    assert_eq!(
        history.older(&transcript),
        shown("summarize\n\u{1f4ce} keep this line")
    );
    assert_eq!(history.older(&transcript), shown("\u{1f4ce} typed"));
}

#[test]
fn history_recalls_a_sent_prompt_before_the_program_shows_it() {
    let mut transcript = Transcript::new("Claude");
    transcript.entries = vec![user(1, "one")];
    let mut history = History::default();
    history.push("two", None, &transcript);
    assert_eq!(history.older(&transcript), shown("two"));
    assert_eq!(history.older(&transcript), shown("one"));

    // Once shown, it is recalled once, and later prompts come after it.
    history.stop();
    transcript
        .entries
        .extend([user(2, "two"), user(3, "three")]);
    assert_eq!(history.older(&transcript), shown("three"));
    assert_eq!(history.older(&transcript), shown("two"));
    assert_eq!(history.older(&transcript), shown("one"));
}

#[test]
fn history_recalls_a_repeated_prompt_first_before_its_echo() {
    let mut transcript = Transcript::new("Claude");
    transcript.entries = vec![user(1, "one"), user(2, "two")];
    let mut history = History::default();
    history.push("one", None, &transcript);
    assert_eq!(history.older(&transcript), shown("one"));
    assert_eq!(history.older(&transcript), shown("two"));

    history.stop();
    transcript.entries.push(user(3, "one"));
    assert_eq!(history.older(&transcript), shown("one"));
    assert_eq!(history.older(&transcript), shown("two"), "recalled once");
}

#[test]
fn history_knows_a_sent_prompts_echo_after_the_transcript_trims() {
    let mut transcript = Transcript::new("Claude");
    transcript.entries = vec![user(1, "one"), user(2, "two")];
    let mut history = History::default();
    history.push("three", None, &transcript);

    // The oldest prompt is trimmed away before the echo arrives, and
    // another client sends a prompt after it.
    transcript.entries = vec![user(2, "two"), user(3, "three"), user(4, "four")];
    assert_eq!(history.older(&transcript), shown("four"));
    assert_eq!(history.older(&transcript), shown("three"));
    assert_eq!(history.older(&transcript), shown("two"), "recalled once");
}

#[test]
fn history_knows_a_sent_prompt_that_waits_in_the_queue() {
    let waiting = |text: &str| Queued {
        attachments: Vec::new(),
        id: CommandId::random(),
        text: text.to_owned(),
    };
    let mut transcript = Transcript::new("Claude");
    transcript.entries = vec![user(1, "one")];
    transcript.queued = vec![waiting("two")];
    let mut history = History::default();
    history.push("two", None, &transcript);
    transcript.queued.push(waiting("two"));
    transcript.queued.push(waiting("three"));
    assert_eq!(history.older(&transcript), shown("three"));
    assert_eq!(history.older(&transcript), shown("two"));
    assert_eq!(history.older(&transcript), shown("one"), "recalled once");
}

#[test]
fn history_steps_through_what_it_had_when_recall_started() {
    let mut transcript = Transcript::new("Claude");
    transcript.entries = vec![user(1, "one"), user(2, "two")];
    let mut history = History::default();
    assert_eq!(history.older(&transcript), shown("two"));
    transcript.entries.push(user(3, "three"));
    assert_eq!(history.older(&transcript), shown("one"));
    assert_eq!(history.newer(), shown("two"));
}

#[test]
fn settings_step_through_choices_and_wrap() {
    let model = select("model", OptionCategory::Model, &["a", "b", "c"], "c");
    assert_eq!(
        step(&model, 1),
        Some(Command::SetOption {
            id: "model".into(),
            value: OptionValue::Choice { id: "a".into() }
        })
    );
    assert_eq!(
        step(&model, -1),
        Some(Command::SetOption {
            id: "model".into(),
            value: OptionValue::Choice { id: "b".into() }
        })
    );
    let alone = select("model", OptionCategory::Model, &["a"], "a");
    assert_eq!(step(&alone, 1), None);
    let toggle = ConfigOption {
        category: OptionCategory::Other,
        description: None,
        id: "fast".into(),
        kind: OptionKind::Toggle { current: true },
        name: "Fast".into(),
    };
    assert_eq!(
        step(&toggle, 1),
        Some(Command::SetOption {
            id: "fast".into(),
            value: OptionValue::Toggle { value: false }
        })
    );
}

#[test]
fn the_mode_setting_wins_over_the_older_modes() {
    let mut transcript = Transcript::new("Claude");
    transcript.modes = Some(Modes {
        available: vec![
            Mode {
                description: None,
                id: "default".into(),
                name: "Default".into(),
            },
            Mode {
                description: None,
                id: "plan".into(),
                name: "Plan".into(),
            },
        ],
        current: "default".into(),
    });
    assert_eq!(
        next_mode(&transcript),
        Some(Command::SetMode { id: "plan".into() })
    );
    transcript.options = vec![select(
        "mode",
        OptionCategory::Mode,
        &["ask", "auto"],
        "ask",
    )];
    assert_eq!(
        next_mode(&transcript),
        Some(Command::SetOption {
            id: "mode".into(),
            value: OptionValue::Choice { id: "auto".into() }
        })
    );
}
