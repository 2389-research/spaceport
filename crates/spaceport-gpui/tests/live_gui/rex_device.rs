// ABOUTME: Verify Add Device and reconnect in two separate native app processes.
// ABOUTME: Keep the settings, saved devices and test output in a shared private sandbox.
use super::*;

#[test]
#[ignore = "requires a verified Linux SSH target running Rex with at least one terminal"]
fn native_rex_device() {
    let target = std::env::var("SPACEPORT_REX_TEST_HOST").unwrap();
    let mut isolated = Isolated {
        sandbox: Sandbox::new(),
        daemon: None,
        gui: None,
    };
    for step in ["add", "reconnect"] {
        let mut command = gui_command(&isolated.sandbox, |name| std::env::var_os(name));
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
        assert!(
            log.contains("Rex device PASS"),
            "{step} skipped the device check"
        );
    }
}
