// ABOUTME: Verify passive Rex access to an explicitly authorized Linux test host.
// ABOUTME: Open two real channels, observe once and close without exporting terminal data.
#![cfg(all(any(target_os = "macos", target_os = "linux"), feature = "terminal"))]

use spaceport_rex_client::{control, ssh};
use std::sync::Arc;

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
