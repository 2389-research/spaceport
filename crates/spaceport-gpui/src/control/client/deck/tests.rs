//! `deck`: the starter profile's text, the files install writes and uninstall
//! restores, the refusals that touch nothing, and an edited config kept as it
//! is.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::cli::control::DeckOptions;

/// A Spaceport executable that answers the two reads from canned text, and
/// counts how often it was asked for the windows.
struct Fake {
    ui: Result<(bool, String), std::io::ErrorKind>,
    windows: Result<(bool, String), std::io::ErrorKind>,
    asked: std::cell::Cell<usize>,
}

impl Fake {
    /// An executable that offers the panel command and one active window.
    fn one_window(id: u64) -> Self {
        Self {
            ui: Ok((true, "spaceport ui panel workspaces|overview\n".into())),
            windows: Ok((true, format!("[{{\"id\":{id},\"active\":true}}]"))),
            asked: std::cell::Cell::new(0),
        }
    }
}

impl Ask for Fake {
    fn run(&self, _app: &Path, args: &[&str]) -> std::io::Result<(bool, String)> {
        let answer = match args.first().copied() {
            Some("ui") => self.ui.clone(),
            Some("window") => {
                self.asked.set(self.asked.get() + 1);
                self.windows.clone()
            }
            other => panic!("the installer asked the executable for {other:?}"),
        };
        answer.map_err(std::io::Error::from)
    }
}

/// A temporary directory with a config path inside it and a Spaceport
/// executable standing in for the one the profile would run.
fn place() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    // Joined component by component, so the path reads the same on every
    // platform as the absolute one the installer writes out.
    let config = temp.path().join("decker").join("config.toml");
    let app = temp.path().join("spaceport");
    std::fs::write(&app, "#!/bin/sh\n").unwrap();
    (temp, config, app)
}

/// Install options naming `config` and `app`.
fn options(config: &Path, app: &Path) -> DeckOptions {
    DeckOptions {
        config: Some(config.to_path_buf()),
        app: Some(app.to_path_buf()),
    }
}

/// `text` without the bidi isolates Fluent wraps placeables in, so a matcher
/// reads the words a person reads.
fn visible(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .collect()
}

/// The text of a refused result, which must name what refused it.
fn refusal(result: crate::Result<Output>) -> String {
    match result {
        Err(error) => error.to_string(),
        Ok(output) => panic!("expected a refusal, got: {}", output.text),
    }
}

#[test]
fn the_default_config_is_deckers_own_path_on_each_platform() {
    let home = Path::new("/Users/someone");
    assert_eq!(
        default_in(home, None, true),
        home.join("Library/Application Support/decker/config.toml")
    );
    assert_eq!(
        default_in(home, None, false),
        home.join(".config/decker/config.toml")
    );
    assert_eq!(
        default_in(home, Some(home.join("xdg")), false),
        home.join("xdg/decker/config.toml")
    );
    // macOS keeps Decker's config in its own directory whatever XDG says.
    assert_eq!(
        default_in(home, Some(home.join("xdg")), true),
        home.join("Library/Application Support/decker/config.toml")
    );
}

#[test]
fn the_button_runs_the_absolute_executable_with_explicit_argv() {
    let app = Path::new("/Applications/Spaceport.app/Contents/MacOS/spaceport");
    let text = profile(app, 7);
    assert!(text.contains("[device]"));
    assert!(text.contains("[pages.main]"));
    assert!(text.contains("label = \"Overview\""));
    assert!(
        text.contains(
            "command = \"'/Applications/Spaceport.app/Contents/MacOS/spaceport' window focus 7 && \
             '/Applications/Spaceport.app/Contents/MacOS/spaceport' ui panel overview --window 7\""
        ),
        "{text}"
    );
    // No bare program name and no label interpolated into the command: the
    // executable is quoted at its absolute path and every word is literal.
    assert!(!text.contains("command = \"spaceport"));
    // The profile parses as TOML with the one page and one button Decker reads.
    let parsed: toml::Value = toml::from_str(&text).expect("the profile is valid TOML");
    let button = &parsed["pages"]["main"]["buttons"][0];
    assert_eq!(button["position"].as_integer(), Some(0));
    assert_eq!(button["label"].as_str(), Some("Overview"));
    assert_eq!(button["action"]["type"].as_str(), Some("shell"));
    // A path with an apostrophe, a double quote or a backslash cannot break
    // either the shell word or the TOML string: what Decker reads decodes to
    // exactly the command the shell must run.
    for (path, shell_word) in [
        (
            "/Users/o'connor/spaceport",
            "'/Users/o'\\''connor/spaceport'",
        ),
        (
            "/Users/a\"quoted\"/spaceport",
            "'/Users/a\"quoted\"/spaceport'",
        ),
        (
            "/Users/back\\slash/spaceport",
            "'/Users/back\\slash/spaceport'",
        ),
    ] {
        let odd = Path::new(path);
        assert_eq!(quoted(odd), shell_word);
        let doc = profile(odd, 3);
        let parsed: toml::Value = toml::from_str(&doc).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(
            parsed["pages"]["main"]["buttons"][0]["action"]["command"].as_str(),
            Some(
                format!("{shell_word} window focus 3 && {shell_word} ui panel overview --window 3")
                    .as_str()
            ),
            "{path}"
        );
    }
}

#[test]
fn an_explicit_relative_path_is_made_absolute_before_it_is_written() {
    let cwd = std::env::current_dir().unwrap();
    let made = absolute(Path::new("target/debug/spaceport")).unwrap();
    assert!(made.is_absolute());
    assert_eq!(made, cwd.join("target/debug/spaceport"));
    let rooted = absolute(Path::new("/opt/spaceport")).unwrap();
    assert!(rooted.is_absolute());
    assert!(rooted.ends_with("opt/spaceport"));
}

#[test]
fn a_preview_writes_nothing_and_states_the_files_it_would_write() {
    let (_temp, config, app) = place();
    let fake = Fake::one_window(7);
    let output = preview(&options(&config, &app), None, &fake).unwrap();
    assert_eq!(output.status, 0);
    assert!(output.text.contains(&config.display().to_string()));
    assert!(
        output.text.contains("nothing was written"),
        "{}",
        output.text
    );
    assert!(
        output.text.contains("There is no Decker config there yet"),
        "{}",
        output.text
    );
    assert!(output.text.contains("decker run --config"));
    assert!(output.text.contains("window focus 7"), "{}", output.text);
    assert_eq!(output.json["dry_run"], true);
    assert_eq!(output.json["window"], 7);
    assert!(output.json["backup"].is_null());
    // Nothing on disk: no config, no backup, no record, not even a directory.
    assert!(!config.exists());
    assert!(!sidecar(&config, BACKUP_SUFFIX).exists());
    assert!(!sidecar(&config, RECORD_SUFFIX).exists());
    assert!(!config.parent().unwrap().exists());
}

#[test]
fn an_install_keeps_the_existing_config_byte_for_byte_and_uninstall_restores_it() {
    let (_temp, config, app) = place();
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    let earlier = b"# my own deck\r\n[[pages.main.buttons]]\nposition = 0\nlabel = \"Hi\"\n";
    std::fs::write(&config, earlier).unwrap();
    let fake = Fake::one_window(4);
    let installed = install(&options(&config, &app), None, &fake).unwrap();
    assert_eq!(installed.status, 0);
    assert_eq!(
        installed.json["backup"],
        backup_path(&config).display().to_string()
    );
    assert!(installed.text.contains("kept byte-for-byte"));
    // The backup is the earlier file, byte for byte, and the live config is
    // the starter profile.
    let backup = backup_path(&config);
    assert_eq!(std::fs::read(&backup).unwrap(), earlier);
    let live = std::fs::read(&config).unwrap();
    assert_eq!(live, profile(&app, 4).as_bytes());
    assert!(installed.text.contains(&backup.display().to_string()));
    assert!(installed.text.contains(&config.display().to_string()));
    // The record holds the digest of exactly what was written.
    let record_path = sidecar(&config, RECORD_SUFFIX);
    let record: Record = serde_json::from_slice(&std::fs::read(&record_path).unwrap()).unwrap();
    assert_eq!(record.sha256, digest(&live));
    assert!(record.backup);
    assert_eq!(record.window, 4);
    assert_eq!(record.app, app.display().to_string());
    // Uninstall puts the earlier config back byte for byte and leaves no
    // sidecars behind.
    let removed = uninstall(Some(&config)).unwrap();
    assert_eq!(removed.status, 0);
    assert_eq!(std::fs::read(&config).unwrap(), earlier);
    assert!(!backup.exists());
    assert!(!record_path.exists());
    assert_eq!(removed.json["restored"], true);
}

#[test]
fn an_install_with_no_earlier_config_removes_it_on_uninstall() {
    let (_temp, config, app) = place();
    let fake = Fake::one_window(2);
    let installed = install(&options(&config, &app), None, &fake).unwrap();
    assert!(config.is_file());
    let backup = backup_path(&config);
    assert!(!backup.exists());
    // The answer says what was actually kept: no backup exists, so the JSON
    // carries none and the text does not claim one.
    assert!(installed.json["backup"].is_null(), "{}", installed.json);
    assert!(
        !installed.text.contains("kept byte-for-byte"),
        "{}",
        installed.text
    );
    assert!(
        installed.text.contains("nothing to back up"),
        "{}",
        installed.text
    );
    let record_path = sidecar(&config, RECORD_SUFFIX);
    let record: Record = serde_json::from_slice(&std::fs::read(&record_path).unwrap()).unwrap();
    assert!(!record.backup);
    let removed = uninstall(Some(&config)).unwrap();
    assert_eq!(removed.status, 0);
    assert!(!config.exists());
    assert!(!record_path.exists());
    assert_eq!(removed.json["restored"], false);
    assert!(removed.json["backup"].is_null(), "{}", removed.json);
}

#[test]
fn an_edited_config_is_kept_and_the_conflict_reported() {
    let (_temp, config, app) = place();
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    let earlier = b"earlier config\n";
    std::fs::write(&config, earlier).unwrap();
    let fake = Fake::one_window(1);
    install(&options(&config, &app), None, &fake).unwrap();
    // A person edits the installed profile: their file must survive.
    let edited = b"edited after install\n".to_vec();
    std::fs::write(&config, &edited).unwrap();
    let backup = backup_path(&config);
    let record_path = sidecar(&config, RECORD_SUFFIX);
    let conflict = uninstall(Some(&config)).unwrap();
    assert_eq!(conflict.status, exit::REFUSED);
    assert_eq!(conflict.json["conflict"], true);
    assert_eq!(conflict.json["config"], config.display().to_string());
    assert_eq!(conflict.json["backup"], backup.display().to_string());
    assert!(
        conflict
            .text
            .contains("changed since Spaceport installed it")
    );
    assert!(conflict.text.contains(&backup.display().to_string()));
    // The edited file, the backup and the record all stay as they were.
    assert_eq!(std::fs::read(&config).unwrap(), edited);
    assert_eq!(std::fs::read(&backup).unwrap(), earlier);
    assert!(record_path.is_file());
}

/// The backup path an install keeps beside `config`.
fn backup_path(config: &Path) -> PathBuf {
    sidecar(config, BACKUP_SUFFIX)
}

/// `path`'s unix mode, the way a person reads it.
#[cfg(unix)]
fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[cfg(unix)]
#[test]
fn the_backup_and_the_restored_config_keep_the_original_permissions() {
    let (_temp, config, app) = place();
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(&config, b"token_env = \"HA\"\n").unwrap();
    std::fs::set_permissions(&config, std::fs::Permissions::from_mode(0o600)).unwrap();
    install(&options(&config, &app), None, &Fake::one_window(1)).unwrap();
    assert_eq!(mode(&sidecar(&config, BACKUP_SUFFIX)), 0o600);
    assert_eq!(mode(&config), 0o600, "the profile keeps the config's mode");
    uninstall(Some(&config)).unwrap();
    assert_eq!(mode(&config), 0o600, "the restored config keeps its mode");
}

#[cfg(unix)]
#[test]
fn a_fresh_profile_is_owner_only() {
    let (_temp, config, app) = place();
    install(&options(&config, &app), None, &Fake::one_window(1)).unwrap();
    assert_eq!(mode(&config), 0o600);
}

#[test]
fn a_deleted_config_reports_a_conflict_rather_than_restoring() {
    let (_temp, config, app) = place();
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(&config, b"earlier\n").unwrap();
    install(&options(&config, &app), None, &Fake::one_window(1)).unwrap();
    std::fs::remove_file(&config).unwrap();
    let conflict = uninstall(Some(&config)).unwrap();
    assert_eq!(conflict.status, exit::REFUSED);
    assert_eq!(conflict.json["conflict"], true);
    assert!(!config.exists(), "a conflict restores nothing");
    assert_eq!(
        std::fs::read(sidecar(&config, BACKUP_SUFFIX)).unwrap(),
        b"earlier\n"
    );
}

#[test]
fn an_uninstall_with_no_record_says_nothing_is_installed() {
    let (_temp, config, _app) = place();
    let message = refusal(uninstall(Some(&config)));
    assert!(message.contains("nothing to restore"), "{message}");
    assert!(message.contains(&config.display().to_string()));
}

#[test]
fn a_second_install_refuses_while_a_record_is_there() {
    let (_temp, config, app) = place();
    let fake = Fake::one_window(1);
    install(&options(&config, &app), None, &fake).unwrap();
    for command in [
        preview(&options(&config, &app), None, &fake),
        install(&options(&config, &app), None, &fake),
    ] {
        let message = refusal(command);
        assert!(message.contains("already recorded"), "{message}");
        assert!(message.contains("deck uninstall"), "{message}");
    }
    // The first install's files are untouched by the refused second one.
    assert!(config.is_file());
    assert!(sidecar(&config, RECORD_SUFFIX).is_file());
}

#[test]
fn an_install_refuses_an_orphan_backup_left_by_an_interrupted_install() {
    let (_temp, config, app) = place();
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    let earlier = b"the person's own config\n";
    std::fs::write(&config, b"the starter profile\n").unwrap();
    std::fs::write(sidecar(&config, BACKUP_SUFFIX), earlier).unwrap();
    let message = refusal(install(&options(&config, &app), None, &Fake::one_window(1)));
    assert!(message.contains("without a record"), "{message}");
    assert!(message.contains(&config.display().to_string()), "{message}");
    // Neither file was touched, so the person's config is still recoverable.
    assert_eq!(
        std::fs::read(sidecar(&config, BACKUP_SUFFIX)).unwrap(),
        earlier
    );
    assert_eq!(std::fs::read(&config).unwrap(), b"the starter profile\n");
}

#[test]
fn an_install_refuses_a_missing_executable() {
    let (_temp, config, app) = place();
    let missing = app.with_file_name("no-such-spaceport");
    let message = refusal(install(
        &options(&config, &missing),
        None,
        &Fake::one_window(1),
    ));
    assert!(
        message.contains(&missing.display().to_string()),
        "{message}"
    );
    assert!(message.contains("--app PATH"), "{message}");
    assert!(!config.exists());
}

#[test]
fn an_install_refuses_an_executable_without_the_overview_panel() {
    let (_temp, config, app) = place();
    // An older build whose `ui --help` does not name the panel command.
    let old = Fake {
        ui: Ok((true, "spaceport ui sidebar [on|off|toggle]\n".into())),
        windows: Ok((true, "[]".into())),
        asked: std::cell::Cell::new(0),
    };
    let message = refusal(install(&options(&config, &app), None, &old));
    assert!(message.contains("ui panel overview"), "{message}");
    assert!(message.contains(&app.display().to_string()), "{message}");
    assert!(!config.exists());
    // An executable that cannot be run at all refuses the same way.
    let silent = Fake {
        ui: Err(std::io::ErrorKind::PermissionDenied),
        windows: Ok((true, "[]".into())),
        asked: std::cell::Cell::new(0),
    };
    let message = refusal(preview(&options(&config, &app), None, &silent));
    assert!(message.contains("ui panel overview"), "{message}");
}

#[test]
fn the_window_is_the_active_one_or_the_only_one_and_many_are_refused() {
    let rows = |list: &[u64]| -> Vec<WindowRow> {
        list.iter()
            .map(|id| WindowRow {
                id: *id,
                active: false,
            })
            .collect()
    };
    assert_eq!(pick(&rows(&[3])).unwrap(), 3);
    let mut with_active = rows(&[3, 4]);
    with_active[1].active = true;
    assert_eq!(pick(&with_active).unwrap(), 4);
    let none = pick(&rows(&[])).unwrap_err().to_string();
    assert!(none.contains("No Spaceport window is open"), "{none}");
    for count in [2usize, 3] {
        let many = visible(
            &pick(&rows(&(0..count as u64).collect::<Vec<_>>()))
                .unwrap_err()
                .to_string(),
        );
        assert!(many.contains(&format!("{count} windows")), "{many}");
        assert!(many.contains("--window ID"), "{many}");
    }
}

#[test]
fn an_explicit_window_skips_the_window_read() {
    let (_temp, config, app) = place();
    let fake = Fake {
        ui: Ok((true, "panel overview".into())),
        windows: Err(std::io::ErrorKind::NotConnected),
        asked: std::cell::Cell::new(0),
    };
    let output = preview(&options(&config, &app), Some(9), &fake).unwrap();
    assert_eq!(output.json["window"], 9);
    assert!(output.text.contains("window focus 9"));
    assert_eq!(fake.asked.get(), 0, "the named window was not observed");
}

#[test]
fn a_destination_that_is_not_a_file_refuses_the_install_before_anything_changes() {
    let (_temp, config, app) = place();
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    let earlier = b"earlier\n";
    std::fs::write(&config, earlier).unwrap();
    // A directory where the record would go, as a half-finished earlier run
    // could leave: the config and its backup must both stay untouched.
    let record_path = sidecar(&config, RECORD_SUFFIX);
    std::fs::create_dir_all(&record_path).unwrap();
    let message = refusal(install(&options(&config, &app), None, &Fake::one_window(1)));
    assert!(
        message.contains(&record_path.display().to_string()),
        "{message}"
    );
    assert!(message.contains("in the way"), "{message}");
    assert_eq!(std::fs::read(&config).unwrap(), earlier);
    assert!(!sidecar(&config, BACKUP_SUFFIX).exists());
    // The backup path in the way refuses the same way.
    std::fs::remove_dir(&record_path).unwrap();
    let backup = backup_path(&config);
    std::fs::create_dir_all(&backup).unwrap();
    let message = refusal(install(&options(&config, &app), None, &Fake::one_window(1)));
    assert!(message.contains(&backup.display().to_string()), "{message}");
    assert_eq!(std::fs::read(&config).unwrap(), earlier);
}

#[test]
fn an_unavailable_or_unreadable_window_list_refuses_the_install() {
    let (_temp, config, app) = place();
    let down = Fake {
        ui: Ok((true, "panel overview".into())),
        windows: Ok((false, "Spaceport is not running\n".into())),
        asked: std::cell::Cell::new(0),
    };
    let message = refusal(install(&options(&config, &app), None, &down));
    assert!(
        message.contains("did not answer `window list`"),
        "{message}"
    );
    assert!(message.contains("--window ID"), "{message}");
    let garbled = Fake {
        ui: Ok((true, "panel overview".into())),
        windows: Ok((true, "not a list of windows".into())),
        asked: std::cell::Cell::new(0),
    };
    let message = refusal(install(&options(&config, &app), None, &garbled));
    assert!(message.contains("not a list of windows"), "{message}");
    assert!(!config.exists());
}
