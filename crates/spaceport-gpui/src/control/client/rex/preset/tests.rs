// ABOUTME: Check the preview a person reads before an explicit launch.
// ABOUTME: Never quote argument text, and name every unsupported step.
use super::*;
use crate::rex::presets::{PlanStep, Problem};

fn preview() -> Preview {
    Preview {
        agent: Some("claude".into()),
        arguments: 2,
        device: Some("Lab".into()),
        directory: Some("/home/alex/My Project".into()),
        environment: vec!["SPACEPORT_ENV".into()],
        layout: Layout::Split {
            direction: presets::Direction::Columns,
            panes: 2,
        },
        name: "spaceport".into(),
        problems: vec![
            Problem::UnsupportedDirectory,
            Problem::UnsupportedAgent,
            Problem::UnsupportedArguments,
            Problem::UnsupportedEnvironment,
            Problem::UnsupportedLayout,
        ],
        steps: vec![
            PlanStep {
                name: "workspace",
                supported: true,
            },
            PlanStep {
                name: "arguments",
                supported: false,
            },
        ],
    }
}

#[test]
fn a_preview_names_the_destination_and_every_unsupported_step() {
    let text = text(&preview());
    assert!(text.starts_with("spaceport -> Lab"), "{text}");
    assert!(text.contains("directory  /home/alex/My Project"), "{text}");
    assert!(text.contains("agent  claude"), "{text}");
    assert!(text.contains("arguments  2"), "{text}");
    assert!(text.contains("layout  columns, 2 panes"), "{text}");
    assert!(text.contains("workspace (supported)"), "{text}");
    assert!(text.contains("arguments (unsupported)"), "{text}");
    assert!(text.contains("problem  "), "{text}");
    assert!(!text.contains("--model"), "argument text stays out");
}

#[test]
fn a_supported_preview_says_so_and_a_stale_one_names_the_binding() {
    let mut ready = preview();
    ready.problems.clear();
    ready.steps.truncate(1);
    ready.agent = None;
    ready.arguments = 0;
    ready.directory = None;
    ready.environment.clear();
    ready.layout = Layout::Single;
    assert!(text(&ready).contains("Every requested step is supported"));

    let mut stale = ready;
    stale.device = None;
    stale.problems.push(Problem::StaleDevice {
        device: "Gone".into(),
    });
    let text = text(&stale);
    assert!(text.contains("spaceport -> no saved device"), "{text}");
    assert!(
        text.contains("No saved Rex device answers to Gone"),
        "{text}"
    );
}

#[test]
fn a_preview_names_every_reason_the_machine_adds() {
    let mut refused = preview();
    refused.problems = vec![
        Problem::DirectoryMissing {
            directory: "/srv/spaceport".into(),
        },
        Problem::AgentMissing {
            agent: "claude".into(),
        },
    ];
    let text = text(&refused);
    assert!(
        text.contains(
            "problem  The project directory /srv/spaceport does not exist on this machine"
        ),
        "{text}"
    );
    assert!(
        text.contains("problem  No agent claude is on PATH or at the path given on this machine"),
        "{text}"
    );
}

#[test]
fn layout_words_read_the_same_as_the_json() {
    assert_eq!(layout_word(Layout::Single), "single");
    assert_eq!(
        layout_word(Layout::Split {
            direction: presets::Direction::Rows,
            panes: 3,
        }),
        "rows, 3 panes"
    );
}
