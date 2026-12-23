// ABOUTME: Check the preview a person reads before an explicit launch.
// ABOUTME: Refuse an unsupported preset before the app is asked, and name the device it resolved.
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
        target: Some("alex@lab".into()),
    }
}

/// The one shell shape Rex revision 31 creates: one workspace, nothing else.
fn shell() -> Preview {
    Preview {
        agent: None,
        arguments: 0,
        device: Some("Lab".into()),
        directory: None,
        environment: Vec::new(),
        layout: Layout::Single,
        name: "spaceport".into(),
        problems: Vec::new(),
        steps: vec![PlanStep {
            name: "workspace",
            supported: true,
        }],
        target: Some("alex@lab".into()),
    }
}

/// A context whose transport refuses to carry anything: a request that reached
/// it would fail the test, so what this returns was refused before dispatch.
fn offline() -> Context {
    fn nothing_sent(_request: &Request) -> crate::Result<Response> {
        panic!("a refused preset must not be sent to the app")
    }
    Context {
        json: false,
        transport: nothing_sent,
        window: None,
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
    assert!(!text.contains("alex@lab"), "the saved target stays out");
}

#[test]
fn a_supported_preview_says_so_and_a_stale_one_names_the_binding() {
    assert!(text(&shell()).contains("Every requested step is supported"));
    let mut stale = shell();
    stale.device = None;
    stale.target = None;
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
fn an_unsupported_preset_is_refused_before_the_app_is_asked() {
    let refused = launch_preview("spaceport", &preview(), &offline());
    let Err(crate::Error::Control(crate::control::Error::Rejected { code, message })) = refused
    else {
        panic!("an unsupported preset must be refused")
    };
    assert_eq!(code, ErrorCode::Failed);
    assert!(
        message.starts_with("spaceport cannot launch yet:"),
        "{message}"
    );
    // Every reason is listed, and no argument text is quoted.
    assert!(message.contains("project directory"), "{message}");
    assert!(message.contains("split layout"), "{message}");
    assert!(!message.contains("--model"), "{message}");
}

#[test]
fn a_stale_binding_is_refused_even_when_every_step_is_supported() {
    let mut stale = shell();
    stale.device = None;
    stale.target = None;
    stale.problems.push(Problem::StaleDevice {
        device: "Gone".into(),
    });
    assert!(launch_request("spaceport", &stale).is_err());
}

#[test]
fn a_launch_names_the_saved_device_the_binding_resolved_to() {
    // The app holds a device by its saved target, never by the label a reader
    // sees, so the request carries that and the name only for the person.
    assert_eq!(
        launch_request("spaceport", &shell()).ok(),
        Some(RexOp::LaunchPreset {
            device: "alex@lab".into(),
            name: "spaceport".into(),
        })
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
