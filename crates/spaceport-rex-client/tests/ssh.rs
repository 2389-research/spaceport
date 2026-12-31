// ABOUTME: Verify passive Rex access to an explicitly authorized Linux test host.
// ABOUTME: Open two real channels, observe once and close without exporting terminal data.
#![cfg(any(target_os = "macos", target_os = "linux"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use spaceport_rex_client::{control, ssh};
use std::sync::{Arc, mpsc};
use std::time::Duration;

/// Run one bounded command on the authorized Linux test host over the same
/// strict SSH settings the client uses. Used only to cut the transport under a
/// live observation (`pkill -x socat` ends the two forwarded channels).
fn remote(host: &str, command: &str) -> Result<(), Box<dyn std::error::Error>> {
    let status = spaceport_client::new_command("/usr/bin/ssh")
        .args([
            "-T",
            "-o",
            "BatchMode=yes",
            "-o",
            "StrictHostKeyChecking=yes",
            "-o",
            "UpdateHostKeys=no",
            "-o",
            "ForwardAgent=no",
            "-o",
            "ForwardX11=no",
            "-o",
            "ControlMaster=no",
            "-o",
            "ControlPath=none",
            "-o",
            "ClearAllForwardings=yes",
            "-o",
            "ConnectTimeout=8",
        ])
        .args(["--", host, command])
        .status()?;
    assert!(status.success(), "remote command failed: {command}");
    Ok(())
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_HOST with an already running Linux Rex"]
fn passive_ssh() -> Result<(), Box<dyn std::error::Error>> {
    let host = std::env::var("SPACEPORT_REX_TEST_HOST")?;
    let pending = Arc::new(());
    let connection = ssh::connect_pending(&host, Arc::downgrade(&pending))?;
    let pin = control::Pin::decode(&connection.pin)?;
    let _screens = control::Screens::open(connection.screens, &connection.pin)?;
    let mut observed = false;
    control::observe(connection.observer, &connection.pin, |frame| {
        let control::Observed::Settled(roster) = frame else {
            return Ok(true);
        };
        assert!(roster.instance_id == pin.instance_id && roster.host_id == pin.host_id);
        connection.guard.activate()?;
        observed = true;
        Ok(false)
    })?;
    assert!(observed);
    Ok(())
}

/// Cutting the transport is `pkill -x socat` on the login, so this test needs the
/// ignored target run with `--test-threads=1` when another SSH test is in flight.
#[test]
#[ignore = "requires SPACEPORT_REX_TEST_HOST with an already running Linux Rex"]
fn an_interrupted_ssh_ends_the_observation_without_a_reconnect()
-> Result<(), Box<dyn std::error::Error>> {
    let host = std::env::var("SPACEPORT_REX_TEST_HOST")?;
    let pending = Arc::new(());
    let connection = ssh::connect_pending(&host, Arc::downgrade(&pending))?;
    let ssh::Connection {
        guard,
        observer,
        pin: pin_bytes,
        screens,
    } = connection;
    let pin = control::Pin::decode(&pin_bytes)?;
    let _screens = control::Screens::open(screens, &pin_bytes)?;

    // Hold one live observation open in its thread; the caller thread waits for
    // its settled frame, cuts the transport from the host side, then waits for
    // the outcome with a bound so a transport that never ends fails visibly.
    let (settled_tx, settled_rx) = mpsc::channel();
    let (result_tx, result_rx) = mpsc::channel();
    let observation = std::thread::spawn(move || {
        let mut frames = 0usize;
        let mut announced = false;
        let outcome = control::observe(observer, &pin_bytes, |frame| {
            if let control::Observed::Settled(roster) = frame {
                assert!(roster.instance_id == pin.instance_id && roster.host_id == pin.host_id);
                frames += 1;
                if !announced {
                    guard.activate()?;
                    announced = true;
                    let _ = settled_tx.send(());
                }
            }
            Ok(true)
        });
        let _ = result_tx.send((outcome.is_err(), frames));
    });
    settled_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the SSH observation published no settled frame");
    remote(&host, "pkill -x socat")?;
    let (ended, frames) = result_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the interrupted SSH transport must end the observation instead of hanging");
    observation.join().unwrap();
    assert!(
        ended,
        "an interrupted SSH transport must end the observation with an error"
    );
    assert!(
        frames >= 1,
        "one settled frame was published before the cut"
    );
    Ok(())
}
