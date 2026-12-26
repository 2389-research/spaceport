// ABOUTME: Verify Add Device and reconnect in two separate native app processes.
// ABOUTME: Keep the settings, saved devices and test output in a shared private sandbox.
use super::*;

#[test]
#[ignore = "requires a verified Linux SSH target running Rex with at least one terminal"]
fn native_rex_device() {
    run_device(None, None, None, None);
}

#[test]
#[ignore = "creates one workspace on the second verified Rex target, requires a disposable session on each"]
fn native_rex_hosts() {
    run_device(
        None,
        None,
        Some((
            std::env::var("SPACEPORT_REX_TEST_HOST_TWO").unwrap(),
            std::env::var("SPACEPORT_REX_TEST_SESSION").unwrap(),
        )),
        None,
    );
}

#[test]
#[ignore = "requires exact session and block IDs for two disposable Bash panes on a verified Rex device"]
fn native_rex_input() {
    run_device(
        Some((
            std::env::var("SPACEPORT_REX_TEST_SESSION").unwrap(),
            std::env::var("SPACEPORT_REX_TEST_BLOCK").unwrap(),
            std::env::var("SPACEPORT_REX_TEST_SECOND").unwrap(),
        )),
        None,
        None,
        None,
    );
}

#[test]
#[ignore = "requires a verified split with a right-hand Pixel terminal and a plain sibling"]
fn native_rex_graphics() {
    run_device(
        None,
        Some((
            std::env::var("SPACEPORT_REX_TEST_SESSION").unwrap(),
            std::env::var("SPACEPORT_REX_TEST_GRAPHICS").unwrap(),
        )),
        None,
        None,
    );
}

/// Ends one workspace in each launch. Both must be created for this test.
#[test]
#[ignore = "requires two disposable workspaces on a private Rex server, which it ends"]
fn native_rex_end() {
    run_device(
        None,
        None,
        None,
        Some([
            std::env::var("SPACEPORT_REX_TEST_ENDING").unwrap(),
            std::env::var("SPACEPORT_REX_TEST_ENDING_SECOND").unwrap(),
        ]),
    );
}

fn run_device(
    input: Option<(String, String, String)>,
    graphics: Option<(String, String)>,
    hosts: Option<(String, String)>,
    ending: Option<[String; 2]>,
) {
    let target = std::env::var("SPACEPORT_REX_TEST_HOST").unwrap();
    let mut isolated = Isolated {
        sandbox: Sandbox::new(),
        daemon: None,
        gui: None,
    };
    for step in ["add", "reconnect"] {
        let mut command = gui_command(&isolated.sandbox, |name| std::env::var_os(name));
        if let Some((second, session)) = &hosts {
            if let Some(other) = std::env::var_os("SPACEPORT_REX_TEST_SECOND_SESSION") {
                command.env("SPACEPORT_REX_TEST_SECOND_SESSION", other);
            }
            if std::env::var_os("SPACEPORT_REX_TEST_EXTERNAL_TAB").is_some() {
                command.env("SPACEPORT_REX_TEST_EXTERNAL_TAB", "1");
                // Pass the workspace signal to the fixture. Keep diagnostics in gui.log.
                command.stdout(std::process::Stdio::inherit());
            }
            if step != "add" {
                break;
            }
            command
                .env("SPACEPORT_REX_TEST_HOST_TWO", second)
                .env("SPACEPORT_REX_TEST_SESSION", session);
        }
        if let Some([first, second]) = &ending {
            let session = if step == "add" { first } else { second };
            command.env("SPACEPORT_REX_TEST_ENDING", session);
        }
        if let Some((session, block, second)) = &input {
            command
                .env("SPACEPORT_REX_TEST_SESSION", session)
                .env("SPACEPORT_REX_TEST_BLOCK", block)
                .env("SPACEPORT_REX_TEST_SECOND", second);
        }
        if let Some((session, block)) = &graphics {
            command
                .env("SPACEPORT_REX_TEST_SESSION", session)
                .env("SPACEPORT_REX_TEST_GRAPHICS", block);
            if std::env::var_os("SPACEPORT_REX_TEST_LINKS").is_some() {
                command.env("SPACEPORT_REX_TEST_LINKS", "1");
            }
            if let Some(other) = std::env::var_os("SPACEPORT_REX_TEST_OTHER_SESSION") {
                command.env("SPACEPORT_REX_TEST_OTHER_SESSION", other);
            }
        }
        fs::write(
            isolated
                .sandbox
                .dir
                .join("config/spaceport/config.local.toml"),
            "rex_enabled = true\n",
        )
        .unwrap();
        command
            .env("SPACEPORT_REX_TEST_HOST", &target)
            .env("SPACEPORT_REX_TEST_STEP", step)
            .env("HERDR_TEST_LOCAL_CONTROLS_ONLY", "1");
        if let Some(agent) = std::env::var_os("SSH_AUTH_SOCK") {
            command.env("SSH_AUTH_SOCK", agent);
        }
        if let Some(root) = std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_CAPTURE") {
            assert!(Path::new(&root).is_absolute());
            command.env("HERDR_TEST_LOCAL_CONTROLS_CAPTURE", root);
        }
        isolated.gui = Some(command.arg("--sidebar-test").spawn().unwrap());
        let deadline = Instant::now() + Duration::from_secs(70);
        let gui = isolated.gui.as_mut().unwrap();
        while gui.try_wait().unwrap().is_none() {
            assert!(
                Instant::now() < deadline,
                "Rex device fixture timed out during {step}"
            );
            thread::park_timeout(Duration::from_millis(50));
        }
        let status = gui.wait().unwrap();
        let log = fs::read_to_string(isolated.sandbox.dir.join("gui.log")).unwrap();
        assert_gui_success(status, &log);
        for line in log.lines().filter(|line| {
            line.starts_with("rex_workspace_reselect_us=")
                || line.starts_with("rex_first_")
                || line.starts_with("rex_recovery_")
                || line.starts_with("rex_created=")
        }) {
            eprintln!("{step} {line}");
        }
        assert!(
            log.contains("Rex device PASS"),
            "{step} skipped the device check"
        );
    }
}
