// ABOUTME: Prove preset changes are private, atomic and refused before any write.
// ABOUTME: Cover duplicates, a missing preset, a corrupt file and two concurrent adds.
use super::*;
use crate::rex::presets::{Layout, Local, Located, Problem};
use std::os::unix::fs::PermissionsExt;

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

fn state() -> anyhow::Result<tempfile::TempDir> {
    let temp = tempfile::Builder::new().prefix("rex-presets").tempdir()?;
    Ok(temp)
}

/// A machine with no project directory and no agent, so a preview names both.
struct Nowhere;

impl Local for Nowhere {
    fn directory(&self, _directory: &str) -> Located {
        Located::Missing
    }

    fn agent(&self, _agent: &str) -> bool {
        false
    }
}

#[test]
fn add_edit_and_remove_change_only_the_named_preset() -> anyhow::Result<()> {
    let temp = state()?;
    let dir = temp.path().join("state");
    add_in(&dir, preset("spaceport"))?;
    add_in(&dir, preset("docs"))?;
    assert_eq!(
        load_from(&dir)?
            .iter()
            .map(|preset| preset.name.as_str())
            .collect::<Vec<_>>(),
        ["spaceport", "docs"]
    );

    let mut edited = preset("spaceport");
    edited.directory = Some("/home/alex/spaceport".into());
    edited.arguments = vec!["--model".into(), "opus".into()];
    edit_in(&dir, edited.clone())?;
    assert_eq!(load_from(&dir)?, [edited, preset("docs")]);

    remove_in(&dir, "docs")?;
    assert_eq!(
        load_from(&dir)?
            .iter()
            .map(|preset| preset.name.as_str())
            .collect::<Vec<_>>(),
        ["spaceport"]
    );
    Ok(())
}

#[test]
fn a_duplicate_name_is_refused_and_the_file_is_unchanged() -> anyhow::Result<()> {
    let temp = state()?;
    let dir = temp.path().join("state");
    add_in(&dir, preset("spaceport"))?;
    let before = fs::read(dir.join(FILE))?;
    assert!(matches!(
        add_in(&dir, preset("spaceport")),
        Err(Error::Conflict)
    ));
    assert_eq!(fs::read(dir.join(FILE))?, before);
    Ok(())
}

#[test]
fn a_missing_preset_cannot_be_edited_or_removed() -> anyhow::Result<()> {
    let temp = state()?;
    let dir = temp.path().join("state");
    add_in(&dir, preset("spaceport"))?;
    let before = fs::read(dir.join(FILE))?;
    assert!(matches!(edit_in(&dir, preset("docs")), Err(Error::Missing)));
    assert!(matches!(remove_in(&dir, "docs"), Err(Error::Missing)));
    assert_eq!(fs::read(dir.join(FILE))?, before);
    Ok(())
}

#[test]
fn an_invalid_preset_never_reaches_the_file() -> anyhow::Result<()> {
    let temp = state()?;
    let dir = temp.path().join("state");
    let mut invalid = preset("spaceport");
    invalid.directory = Some("relative".into());
    assert!(matches!(
        add_in(&dir, invalid),
        Err(Error::Invalid(Problem::Directory))
    ));
    assert!(!dir.join(FILE).exists());
    Ok(())
}

#[test]
fn the_file_and_its_directory_are_private() -> anyhow::Result<()> {
    let temp = state()?;
    let dir = temp.path().join("state");
    add_in(&dir, preset("spaceport"))?;
    assert_eq!(fs::metadata(&dir)?.mode() & 0o077, 0);
    assert_eq!(fs::metadata(dir.join(FILE))?.mode() & 0o077, 0);
    Ok(())
}

#[test]
fn a_corrupt_or_newer_file_is_refused_whole() -> anyhow::Result<()> {
    let temp = state()?;
    let dir = temp.path().join("state");
    fs::create_dir_all(&dir)?;
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
    let path = dir.join(FILE);

    let cases: [(&[u8], &str); 4] = [
        (
            br#"{"schema":1,"presets":[{"name":"x","device":"Lab","directory":"relative"}]}"#,
            "invalid",
        ),
        (br#"{"schema":2,"presets":[]}"#, "schema"),
        (br#"{"schema":1,"presets":[],"extra":true}"#, "json"),
        (
            br#"{"schema":1,"presets":[{"name":"x","device":"Lab"},{"name":"x","device":"Lab"}]}"#,
            "conflict",
        ),
    ];
    for (bytes, wanted) in cases {
        fs::write(&path, bytes)?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
        let result = load_from(&dir);
        assert!(
            match wanted {
                "invalid" => matches!(result, Err(Error::Invalid(_))),
                "schema" => matches!(result, Err(Error::Schema { found: 2, .. })),
                "json" => matches!(result, Err(Error::Json(_))),
                "conflict" => matches!(result, Err(Error::Conflict)),
                _ => false,
            },
            "{wanted}: {result:?}"
        );
        assert_eq!(fs::read(&path)?, bytes, "a refused file is left whole");
    }
    Ok(())
}

#[test]
fn a_refused_preview_leaves_the_preset_file_as_it_was() -> anyhow::Result<()> {
    let temp = state()?;
    let dir = temp.path().join("state");
    let mut saved = preset("spaceport");
    saved.directory = Some("/srv/spaceport".into());
    saved.agent = Some("claude".into());
    add_in(&dir, saved)?;
    let before = fs::read(dir.join(FILE))?;
    let devices = [DeviceRef {
        label: "Lab",
        target: "alex@lab",
    }];

    let preview = resolve_in(&dir, "spaceport", &devices, &Nowhere)?;
    assert_eq!(
        preview.problems,
        [
            Problem::UnsupportedDirectory,
            Problem::DirectoryMissing {
                directory: "/srv/spaceport".into()
            },
            Problem::UnsupportedAgent,
            Problem::AgentMissing {
                agent: "claude".into()
            },
        ]
    );
    assert!(!preview.every_step_supported());
    assert_eq!(fs::read(dir.join(FILE))?, before, "a preview only reads");

    assert!(matches!(
        resolve_in(&dir, "docs", &devices, &Nowhere),
        Err(Error::Missing)
    ));
    assert_eq!(fs::read(dir.join(FILE))?, before);
    Ok(())
}

#[test]
fn a_full_list_refuses_one_more_and_keeps_the_file() -> anyhow::Result<()> {
    let temp = state()?;
    let dir = temp.path().join("state");
    fs::create_dir_all(&dir)?;
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
    let saved = Saved {
        schema: SCHEMA,
        presets: (0..MAX_PRESETS)
            .map(|index| preset(&format!("preset-{index}")))
            .collect(),
    };
    spaceport_state_file::write(&dir.join(FILE), &saved)?;
    let before = fs::read(dir.join(FILE))?;
    assert!(matches!(
        add_in(&dir, preset("one-more")),
        Err(Error::Limit)
    ));
    assert_eq!(fs::read(dir.join(FILE))?, before);
    Ok(())
}

#[test]
fn two_adds_running_at_once_both_survive() -> anyhow::Result<()> {
    let temp = state()?;
    let dir = temp.path().join("state");
    std::thread::scope(|scope| {
        let first = scope.spawn(|| add_in(&dir, preset("first")));
        let second = scope.spawn(|| add_in(&dir, preset("second")));
        first.join().unwrap().unwrap();
        second.join().unwrap().unwrap();
    });
    let mut names: Vec<String> = load_from(&dir)?
        .into_iter()
        .map(|preset| preset.name)
        .collect();
    names.sort();
    assert_eq!(names, ["first", "second"]);
    Ok(())
}
