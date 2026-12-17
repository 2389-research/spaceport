#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::core_terminals::workspace_document::Document;
use spaceport_core_client::wire::{Machine, MachineView};
use uuid::Uuid;

fn machine(id: &str, name: &str) -> MachineView {
    MachineView {
        machine: Machine {
            host: "fixture.invalid".into(),
            id: id.into(),
            name: name.into(),
            session: None,
            target: "fixture.invalid".into(),
            temporary: false,
            version: "0.1.18".into(),
            via: false,
        },
        since_ms: None,
        state: "connected".into(),
        why: None,
    }
}

/// A member ref as the document stores one, so the schema's own checks run.
fn member(terminal_id: &str, machine_id: Option<&str>) -> TerminalRef {
    let group = Uuid::from_u128(71);
    let mut document = Document::read(serde_json::Value::Null).unwrap();
    document.create(group, "One").unwrap();
    document
        .add_member(group, "core-a", terminal_id, machine_id)
        .unwrap();
    document.workspaces()[0].members[0].clone()
}

#[test]
fn a_machine_addressed_member_stores_the_permanent_id_its_name_belongs_to() {
    let machines = [machine("core-2", "box"), machine("core-3", "lab")];
    assert_eq!(
        permanent_id("box/t7", Some(&machines)),
        Some("core-2".into())
    );
    assert_eq!(
        permanent_id("lab/t7", Some(&machines)),
        Some("core-3".into())
    );
}

#[test]
fn an_address_no_single_machine_answers_to_names_no_permanent_id() {
    let shared = [machine("core-2", "box"), machine("core-9", "box")];
    assert_eq!(permanent_id("box/t7", Some(&shared)), None);
    assert_eq!(permanent_id("gone/t7", Some(&shared)), None);
    // This Core's own terminal address carries no machine.
    assert_eq!(permanent_id("t7", Some(&shared)), None);
    assert_eq!(permanent_id("box/t7", None), None);
}

#[test]
fn a_stored_id_follows_its_machine_through_a_rename() {
    let renamed = [machine("core-2", "work")];
    assert_eq!(
        resolve(&member("box/t7", Some("core-2")), Some(&renamed)),
        MemberAddress::Current("work/t7".into())
    );
}

#[test]
fn a_machine_core_no_longer_reports_fails_closed() {
    // Another machine took the name the ref was stored with: attaching by it
    // would reach that machine instead.
    let reused = [machine("core-9", "box")];
    assert_eq!(
        resolve(&member("box/t7", Some("core-2")), Some(&reused)),
        MemberAddress::MachineGone
    );
    assert_eq!(
        resolve(&member("box/t7", Some("core-2")), None),
        MemberAddress::MachineGone
    );
}

#[test]
fn a_ref_stored_before_machine_ids_keeps_the_address_core_reported() {
    let machines = [machine("core-2", "box")];
    assert_eq!(
        resolve(&member("box/t7", None), Some(&machines)),
        MemberAddress::Current("box/t7".into())
    );
    assert_eq!(
        resolve(&member("t7", None), Some(&machines)),
        MemberAddress::Current("t7".into())
    );
}
