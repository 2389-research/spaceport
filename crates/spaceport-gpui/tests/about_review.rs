//! Explicit native opt-in: measures the About box's stage in a real platform
//! window for issue #1408. Release mode only, in a private sandbox, never part
//! of the default gate. The fixture bounds its own waits; this test waits on
//! the process's own exit and nothing else.
#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
#![allow(clippy::disallowed_methods)]
use anyhow::{Context as _, Result, bail};
#[path = "../../test-support/sandbox.rs"]
#[expect(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "shared test sandbox asserts preconditions and supplies daemon-only helpers"
)]
mod sandbox;

use sandbox::{Sandbox, stop_children};
use std::{fs, process::Child};

struct Fixture {
    sandbox: Sandbox,
    child: Option<Child>,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        stop_children([&mut self.child]);
    }
}

/// The About review measurements: first art over thirty opens, 60 s of motion
/// per scene and treatment at the reference and the large stage, memory over a
/// visible session and its switches and cycles, and the inactive states.
#[test]
#[ignore = "requires release mode and a native desktop; measures the real About box"]
fn about_review_measurements() -> Result<()> {
    if cfg!(debug_assertions) {
        bail!("run the About review measurements with --release");
    }
    let mut fixture = Fixture {
        sandbox: Sandbox::new(),
        child: None,
    };
    let mut command = fixture
        .sandbox
        .command(env!("CARGO_BIN_EXE_spaceport"), "gui.log");
    command.env("HERDR_TEST_ABOUT_MEASURE", "1");
    for key in [
        "HERDR_ABOUT_MEASURE_SECONDS",
        "HERDR_ABOUT_MEASURE_VIEWPORTS",
        "HERDR_ABOUT_MEASURE_SCENES",
    ] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    fixture.child = Some(
        command
            .arg("--sidebar-test")
            .spawn()
            .context("spawning the About review fixture")?,
    );
    let child = fixture.child.as_mut().context("missing fixture child")?;
    eprintln!(
        "ABOUT MEASURE fixture pid={} sandbox={}",
        child.id(),
        fixture.sandbox.dir.display()
    );
    let status = child
        .wait()
        .context("waiting for the About review fixture")?;
    let log = fs::read_to_string(fixture.sandbox.dir.join("gui.log"))
        .context("reading the native measurement log")?;
    println!("{log}");
    assert!(
        status.success(),
        "the About review fixture failed: {status}\n{log}"
    );
    assert!(log.contains("ABOUT MEASURE native PASS:"), "{log}");
    for section in ["first_art", "motion", "memory", "inactive"] {
        assert!(
            log.contains(&format!("ABOUT MEASURE {section} ")),
            "the run recorded no {section} line\n{log}"
        );
    }
    let dir = fixture.sandbox.dir.clone();
    drop(fixture);
    assert!(
        !dir.exists(),
        "fixture sandbox was not removed: {}",
        dir.display()
    );
    Ok(())
}
