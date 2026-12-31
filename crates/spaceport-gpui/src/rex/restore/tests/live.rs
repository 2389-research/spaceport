// ABOUTME: Measure the saved Rex layout against one disposable Rex server.
// ABOUTME: A live roster saves a pane a restoring restart reopens; a wiped server opens nothing; an older schema refuses.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use spaceport_rex_client::{
    Roster,
    control::{self, Observed, create_session},
    device, local,
};
use std::sync::Arc;

#[allow(clippy::duplicate_mod)]
#[path = "../../../../../test-support/rex.rs"]
mod fixture;

/// Connect to the fixture, observe once and hand back the verified observation and the pin.
fn observe(fixture: &fixture::RexFixture, pending: &Arc<()>) -> (Observation, Vec<u8>) {
    let connection = device::connect_pending(&fixture.address(), Arc::downgrade(pending)).unwrap();
    let pin = connection.pin.clone();
    let mut settled = None;
    control::observe(connection.observer, &pin, |frame| {
        if let Observed::Settled(roster) = frame {
            settled = Some(serde_json::to_vec(roster).unwrap());
            return Ok(false);
        }
        Ok(true)
    })
    .unwrap();
    let roster =
        Roster::decode(&settled.expect("the fixture published no settled roster")).unwrap();
    (Observation::prepare(&roster).unwrap(), pin)
}

/// The saved layout of one live session's pane: exactly the IDs and labels the roster reported.
fn saved(observation: &Observation, target: &str, session: &str, block: &str) -> Saved {
    let space = observation
        .spaces
        .iter()
        .find(|space| space.id.as_ref() == session)
        .expect("the live observation lists the created session");
    let tab = space
        .tabs
        .iter()
        .find(|tab| tab.panes.iter().any(|pane| pane.key.1.as_ref() == block))
        .expect("the live observation lists the created block in a tab");
    let pane = tab
        .panes
        .iter()
        .find(|pane| pane.key.1.as_ref() == block)
        .unwrap();
    let row = observation
        .rows
        .iter()
        .find(|row| row.key == pane.key)
        .expect("the live observation lists a row for the block");
    Saved {
        pane: pane.key.1.as_ref().to_owned(),
        pane_label: row.label.clone(),
        scroll: 0,
        tab: tab
            .id
            .as_deref()
            .expect("the block sits in a server window")
            .to_owned(),
        target: target.to_owned(),
        workspace: space.id.as_ref().to_owned(),
        workspace_label: space.label.clone(),
    }
}

fn session(fixture: &fixture::RexFixture, pin: &[u8], key: &str) -> control::CreatedSession {
    create_session(
        local::connect(&fixture.socket()).unwrap(),
        pin,
        Some("fixture"),
        Some(key),
        || false,
    )
    .unwrap()
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn a_live_recorded_pane_reopens_after_a_restoring_restart_and_a_wiped_server_opens_nothing()
-> anyhow::Result<()> {
    let pending = Arc::new(());
    let mut fixture = fixture::RexFixture::new();
    fixture.start_restoring();
    eprintln!("{}", fixture.scenario().line());
    eprintln!("private fixture dir={}", fixture.dir.display());

    let (empty, pin) = observe(&fixture, &pending);
    assert!(empty.rows.is_empty(), "a fresh fixture holds no rows");
    let created = session(&fixture, &pin, "saved");

    // The clean-quit record: the live roster's own IDs and labels for the pane.
    let (observation, _) = observe(&fixture, &pending);
    let saved = saved(&observation, "lab", &created.session_id, &created.block_id);
    let record = Record {
        devices: vec![saved],
        saved_at: 7,
        schema: SCHEMA.to_owned(),
    };
    let temp = tempfile::tempdir()?;
    // The record requires a private directory; a permissive umask can leave the temporary one
    // group-writable, so set the mode the app keeps in its own state directory.
    fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o700))?;
    save_in(temp.path(), &record)?;
    assert_eq!(load_from(temp.path())?, Some(record.clone()));
    let row = observation
        .rows
        .iter()
        .find(|row| row.key.1.as_ref() == created.block_id)
        .expect("the created block is a row of the live roster");
    assert_eq!(
        record.resume("lab", &observation),
        Resume::Open {
            key: row.key.clone(),
            scroll: 0
        },
        "the fresh roster answers for the recorded pane"
    );

    // A restoring restart keeps the saved session and block IDs; the same record reopens.
    fixture.stop();
    fixture.start_restoring();
    let (after, _) = observe(&fixture, &pending);
    let reopened = after
        .rows
        .iter()
        .find(|row| row.key.1.as_ref() == created.block_id)
        .expect("the restored block is listed again");
    assert_eq!(
        record.resume("lab", &after),
        Resume::Open {
            key: reopened.key.clone(),
            scroll: 0
        }
    );

    // A server that came back without its state (a crash, `--restore=false`) holds nothing:
    // the previous record is read whole and its workspace is Missing, so nothing opens.
    fixture.stop();
    fixture.restart();
    let (wiped, _) = observe(&fixture, &pending);
    assert!(wiped.rows.is_empty(), "a no-restore server holds no rows");
    assert_eq!(record.resume("lab", &wiped), Resume::Missing);
    assert_eq!(
        load_from(temp.path())?,
        Some(record.clone()),
        "the previous record stayed whole"
    );
    Ok(())
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn an_older_schema_record_is_refused_against_a_live_roster() -> anyhow::Result<()> {
    let pending = Arc::new(());
    let mut fixture = fixture::RexFixture::new();
    fixture.start();
    let (_empty, pin) = observe(&fixture, &pending);
    let created = session(&fixture, &pin, "older");
    let (observation, _) = observe(&fixture, &pending);
    let saved = saved(&observation, "lab", &created.session_id, &created.block_id);

    let temp = tempfile::tempdir()?;
    // The record requires a private directory; a permissive umask can leave the temporary one
    // group-writable, so set the mode the app keeps in its own state directory.
    fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o700))?;
    let mut older = serde_json::to_value(Record {
        devices: vec![saved],
        saved_at: 7,
        schema: SCHEMA.to_owned(),
    })?;
    older["schema"] = json!("rex.restore.v0");
    let path = temp.path().join(FILE);
    fs::write(&path, serde_json::to_vec(&older)?)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    // The live roster has the pane the record names, and the record is still refused:
    // no record reaches `resume`, so nothing is opened from an older schema.
    assert!(!observation.rows.is_empty());
    assert!(matches!(load_from(temp.path()), Err(Error::Unsupported)));

    // A record with no schema at all is a shape this version never wrote.
    older.as_object_mut().unwrap().remove("schema");
    fs::write(&path, serde_json::to_vec(&older)?)?;
    assert!(matches!(load_from(temp.path()), Err(Error::Corrupt)));
    Ok(())
}
