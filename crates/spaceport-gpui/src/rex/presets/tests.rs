// ABOUTME: Prove preset shape checks, device resolution and the launch preview.
// ABOUTME: Cover paths with spaces, argument boundaries, stale devices and unsupported steps.
use super::*;

fn preset(name: &str) -> Preset {
    Preset {
        agent: None,
        arguments: Vec::new(),
        device: "Lab".into(),
        directory: None,
        environment: Vec::new(),
        layout: Layout::Single,
        name: name.into(),
    }
}

fn devices() -> [DeviceRef<'static>; 2] {
    [
        DeviceRef {
            label: "Lab",
            target: "alex@lab",
        },
        DeviceRef {
            label: "Builder",
            target: "unix:///run/user/1000/rex/server.sock",
        },
    ]
}

#[test]
fn a_preset_round_trips_and_keeps_argument_boundaries() -> anyhow::Result<()> {
    let mut saved = preset("spaceport");
    saved.directory = Some("/Users/alex/My Project".into());
    saved.agent = Some("claude".into());
    saved.arguments = vec!["--model".into(), "opus 4".into(), "".into()];
    saved.environment = vec!["RUST_LOG".into(), "SPACEPORT_ENV".into()];
    saved.layout = Layout::Split {
        direction: Direction::Columns,
        panes: 2,
    };
    let json = serde_json::to_value(&saved)?;
    assert_eq!(
        json["arguments"],
        serde_json::json!(["--model", "opus 4", ""])
    );
    assert_eq!(json["layout"]["mode"], "split");
    assert_eq!(json["layout"]["direction"], "columns");
    assert_eq!(json["layout"]["panes"], 2);
    assert_eq!(serde_json::from_value::<Preset>(json)?, saved);
    Ok(())
}

#[test]
fn a_shell_preset_resolves_to_one_supported_step() {
    let preview = preset("spaceport").preview(&devices());
    assert_eq!(preview.device.as_deref(), Some("Lab"));
    assert!(preview.every_step_supported(), "{:?}", preview.problems);
    assert_eq!(preview.steps.len(), 1);
    assert_eq!(preview.steps[0].name, "workspace");
    assert!(preview.steps[0].supported);
}

#[test]
fn a_target_binding_resolves_without_printing_the_target() {
    let mut saved = preset("spaceport");
    saved.device = "alex@lab".into();
    let preview = saved.preview(&devices());
    assert_eq!(preview.device.as_deref(), Some("Lab"));
    // A launch names the saved target, which no reader prints.
    assert_eq!(preview.target.as_deref(), Some("alex@lab"));
    let Ok(json) = serde_json::to_string(&preview) else {
        panic!("a preview serializes")
    };
    assert!(!json.contains("alex@lab"), "{json}");
    assert!(preview.every_step_supported());
}

#[test]
fn a_stale_or_ambiguous_binding_is_rejected() {
    let mut stale = preset("spaceport");
    stale.device = "Gone".into();
    let preview = stale.preview(&devices());
    assert_eq!(preview.device, None);
    assert_eq!(preview.target, None);
    assert_eq!(
        preview.problems,
        [Problem::StaleDevice {
            device: "Gone".into()
        }]
    );

    let crossed = [
        DeviceRef {
            label: "Lab",
            target: "one",
        },
        DeviceRef {
            label: "Other",
            target: "Lab",
        },
    ];
    let preview = preset("spaceport").preview(&crossed);
    assert_eq!(preview.target, None, "two devices name no single target");
    assert_eq!(
        preview.problems,
        [Problem::AmbiguousDevice {
            device: "Lab".into()
        }]
    );
}

#[test]
fn every_step_rex_cannot_create_now_is_named() {
    let mut saved = preset("spaceport");
    saved.directory = Some("/home/alex/spaceport".into());
    saved.agent = Some("claude".into());
    saved.arguments = vec!["--model".into(), "opus".into()];
    saved.environment = vec!["SPACEPORT_ENV".into()];
    saved.layout = Layout::Split {
        direction: Direction::Rows,
        panes: 3,
    };
    let preview = saved.preview(&devices());
    assert!(!preview.every_step_supported());
    let steps: Vec<&str> = preview.steps.iter().map(|step| step.name).collect();
    assert_eq!(
        steps,
        [
            "workspace",
            "directory",
            "agent",
            "arguments",
            "environment",
            "layout"
        ]
    );
    assert!(preview.steps[0].supported);
    assert!(preview.steps[1..].iter().all(|step| !step.supported));
    assert_eq!(
        preview.problems,
        [
            Problem::UnsupportedDirectory,
            Problem::UnsupportedAgent,
            Problem::UnsupportedArguments,
            Problem::UnsupportedEnvironment,
            Problem::UnsupportedLayout,
        ]
    );
    assert_eq!(preview.arguments, 2, "the preview counts, never quotes");
}

fn refused(cases: Vec<(Preset, Problem)>) {
    for (preset, problem) in cases {
        assert_eq!(preset.validate(), Err(problem), "{preset:?}");
    }
}

#[test]
fn invalid_names_devices_directories_and_agents_are_refused() {
    refused(vec![
        (
            Preset {
                name: " padded".into(),
                ..preset("name")
            },
            Problem::Name,
        ),
        (
            Preset {
                name: String::new(),
                ..preset("name")
            },
            Problem::Name,
        ),
        (
            Preset {
                device: " Lab".into(),
                ..preset("name")
            },
            Problem::Device,
        ),
        (
            Preset {
                directory: Some("relative/path".into()),
                ..preset("name")
            },
            Problem::Directory,
        ),
        (
            Preset {
                directory: Some("/home/../root".into()),
                ..preset("name")
            },
            Problem::Directory,
        ),
        (
            Preset {
                directory: Some("/home//alex".into()),
                ..preset("name")
            },
            Problem::Directory,
        ),
        (
            Preset {
                directory: Some("/home\nalex".into()),
                ..preset("name")
            },
            Problem::Directory,
        ),
        (
            Preset {
                agent: Some("claude\nrm".into()),
                ..preset("name")
            },
            Problem::Agent,
        ),
    ]);
}

#[test]
fn invalid_arguments_environment_and_layouts_are_refused() {
    refused(vec![
        (
            Preset {
                arguments: vec!["--model".into(), "a\0b".into()],
                ..preset("name")
            },
            Problem::Argument { index: 1 },
        ),
        (
            Preset {
                environment: vec!["TOKEN=value".into()],
                ..preset("name")
            },
            Problem::Environment { index: 0 },
        ),
        (
            Preset {
                environment: vec!["PATH".into(), "PATH".into()],
                ..preset("name")
            },
            Problem::Environment { index: 1 },
        ),
        (
            Preset {
                layout: Layout::Split {
                    direction: Direction::Columns,
                    panes: 1,
                },
                ..preset("name")
            },
            Problem::Layout,
        ),
        (
            Preset {
                arguments: vec!["x".into(); 65],
                ..preset("name")
            },
            Problem::Arguments,
        ),
        (
            Preset {
                environment: (0..65).map(|index| format!("NAME_{index}")).collect(),
                ..preset("name")
            },
            Problem::EnvironmentCount,
        ),
    ]);
}

#[test]
fn a_directory_with_spaces_and_argument_dashes_are_valid() {
    let mut saved = preset("spaceport");
    saved.directory = Some("/Users/alex/My Project".into());
    saved.agent = Some("/opt/homebrew/bin/claude".into());
    saved.arguments = vec![
        "--model".into(),
        "opus 4".into(),
        String::new(),
        "a=b".into(),
    ];
    saved.environment = vec!["_PRIVATE".into(), "PATH".into()];
    assert_eq!(saved.validate(), Ok(()));
}
