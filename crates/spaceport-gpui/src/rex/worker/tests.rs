// ABOUTME: Keep the last complete frame when a scan is abandoned for a moving layout.
// ABOUTME: Never let a refreshing scan stand in for the roster its streams belong to.
use super::*;
use spaceport_rex_client::Roster;

fn roster() -> Result<Roster> {
    Roster::decode(
        br#"{"account":"guest","api_revision":31,"endpoint":"unix:///demo","host_id":"host",
        "instance_id":"i","rex_version":"1.0.1",
        "principal":{"uid":22,"gid":1,"kind":"peer","transport":"unix"},
        "sessions":[{"session_id":"s","label":"web","member_count":0,"revision":3,
        "blocks":[{"block_id":"a","label":"build","creator_name":"plugin"}]}]}"#,
    )
}

#[test]
fn a_refreshing_scan_publishes_no_roster() -> Result<()> {
    let (publish, feed) = feed();
    assert!(send_observed(control::Observed::Refreshing, &publish)?);
    assert!(feed.latest().is_none());
    let roster = roster()?;
    assert!(send_observed(
        control::Observed::Settled(&roster),
        &publish
    )?);
    let frame = feed.latest().ok_or(Error::Disconnected)?;
    let observation = frame?;
    assert_eq!(observation.spaces.len(), 1);
    assert_eq!(observation.spaces[0].id.as_ref(), "s");
    Ok(())
}
