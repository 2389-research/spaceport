// ABOUTME: Verify passive Rex access to an explicitly authorized Linux test host.
// ABOUTME: Open two real channels, observe once and close without exporting terminal data.
#![cfg(any(target_os = "macos", target_os = "linux"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use spaceport_rex_client::{control, ssh};
use std::sync::{Arc, mpsc};
use std::time::Duration;

/// One strict OpenSSH invocation: bounded, no forwarding and no shared master.
fn strict_ssh(host: &str, command: &str) -> std::process::Command {
    let mut ssh = spaceport_client::new_command("/usr/bin/ssh");
    ssh.args([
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
        "ServerAliveInterval=5",
        "-o",
        "ServerAliveCountMax=2",
        "-o",
        "ConnectTimeout=8",
    ])
    .args(["--", host, command]);
    ssh
}

/// Run one bounded command on the authorized Linux test host over the same
/// strict SSH settings the client uses. Used only to cut the transport under a
/// live observation (`pkill -x socat` ends the two forwarded channels) or to
/// switch the network path.
fn remote(host: &str, command: &str) -> Result<(), Box<dyn std::error::Error>> {
    let status = strict_ssh(host, command).status()?;
    assert!(status.success(), "remote command failed: {command}");
    Ok(())
}

fn remote_stdout(host: &str, command: &str) -> Result<String, Box<dyn std::error::Error>> {
    let output = strict_ssh(host, command).output()?;
    assert!(
        output.status.success(),
        "remote command failed: {command}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

fn reachable(host: &str) -> bool {
    strict_ssh(host, "true")
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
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

/// Removes the guest-side switch rule on drop so a failed assertion cannot leave
/// the primary SSH path refused.
struct SwitchRule<'a> {
    alt: &'a str,
    spec: String,
    active: bool,
}

impl SwitchRule<'_> {
    fn restore(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.active {
            remote(
                self.alt,
                &format!("sudo -n iptables -D INPUT {}", self.spec),
            )?;
            self.active = false;
        }
        Ok(())
    }
}

impl Drop for SwitchRule<'_> {
    fn drop(&mut self) {
        // Never assert while another assertion may be unwinding: a failed delete
        // leaves the rule for the operator rather than aborting the test process.
        if self.active {
            let _ = strict_ssh(
                self.alt,
                &format!("sudo -n iptables -D INPUT {}", self.spec),
            )
            .status();
        }
    }
}

/// Switches this Mac off the primary SSH path mid-observation by refusing SSH
/// packets on the guest's primary interface, then proves a fresh connection on
/// the alternate path recovers. Needs `SPACEPORT_REX_TEST_HOST_ALT` naming a
/// second network path to the same guest (a different interface). Run with
/// `--test-threads=1` like the other ignored SSH tests: the rule refuses every
/// SSH login from this Mac on the primary interface while it is installed.
#[test]
#[ignore = "requires SPACEPORT_REX_TEST_HOST and SPACEPORT_REX_TEST_HOST_ALT with an already running Linux Rex"]
fn a_network_switch_ends_the_observation_and_a_fresh_path_recovers()
-> Result<(), Box<dyn std::error::Error>> {
    let host = std::env::var("SPACEPORT_REX_TEST_HOST")?;
    let alt = std::env::var("SPACEPORT_REX_TEST_HOST_ALT")
        .map_err(|_| "SPACEPORT_REX_TEST_HOST_ALT must name a second SSH path to the same guest")?;
    remote(&alt, "true")?;
    let client = remote_stdout(&host, r#"printf '%s' "$SSH_CONNECTION" | awk '{print $1}'"#)?;
    let dev = remote_stdout(&host, "ip -o -4 route show default | awk '{print $5}'")?;
    assert!(!client.is_empty() && !dev.is_empty());
    let mut rule = SwitchRule {
        alt: &alt,
        spec: format!("-i {dev} -p tcp --dport 22 -s {client} -j REJECT --reject-with tcp-reset"),
        active: false,
    };

    let pending = Arc::new(());
    let connection = ssh::connect_pending(&host, Arc::downgrade(&pending))?;
    let ssh::Connection {
        guard,
        observer,
        pin: pin_bytes,
        screens,
    } = connection;
    let pin = control::Pin::decode(&pin_bytes)?;
    let (pin_instance, pin_host) = (pin.instance_id.clone(), pin.host_id.clone());
    let _screens = control::Screens::open(screens, &pin_bytes)?;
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

    // Switch the network: the primary interface now resets this Mac's SSH
    // packets while the alternate path keeps answering.
    remote(&alt, &format!("sudo -n iptables -I INPUT 1 {}", rule.spec))?;
    rule.active = true;
    assert!(
        !reachable(&host),
        "the switched primary path must no longer answer"
    );
    remote(&alt, "true")?;
    // The client's own SSH keepalives end the reset transport within ~10 s, so
    // 30 s bounds a stuck run; restore the path before joining so a stuck
    // observation fails here with the rule already gone.
    let outcome = result_rx.recv_timeout(Duration::from_secs(30));
    rule.restore()?;
    let (ended, frames) =
        outcome.expect("the switched network must end the observation instead of hanging");
    observation.join().unwrap();
    assert!(
        ended,
        "switching away from the path must end the observation with an error"
    );
    assert!(
        frames >= 1,
        "one settled frame was published before the switch"
    );

    // Recovery on the alternate path: a fresh verified connection and a fresh
    // epoch for the same server, carrying coherent state and no replayed commands.
    let pending = Arc::new(());
    let connection = ssh::connect_pending(&alt, Arc::downgrade(&pending))?;
    let ssh::Connection {
        guard,
        observer,
        pin: alt_pin_bytes,
        screens,
    } = connection;
    let alt_pin = control::Pin::decode(&alt_pin_bytes)?;
    let _alt_screens = control::Screens::open(screens, &alt_pin_bytes)?;
    let mut recovered = false;
    control::observe(observer, &alt_pin_bytes, |frame| {
        let control::Observed::Settled(roster) = frame else {
            return Ok(true);
        };
        assert!(roster.instance_id == alt_pin.instance_id && roster.host_id == alt_pin.host_id);
        assert_eq!(
            alt_pin.instance_id, pin_instance,
            "recovery must reach the same server"
        );
        assert_eq!(alt_pin.host_id, pin_host);
        guard.activate()?;
        recovered = true;
        Ok(false)
    })?;
    assert!(
        recovered,
        "the alternate path must publish a settled roster"
    );
    remote(&host, "true")?;
    Ok(())
}
