//! One document edit takes a pane's membership from one group to another.
//! The fence is every record the move names, and either one may refuse it.

use super::*;
use crate::core_terminals::workspace_document::Error as DocumentError;

/// A document whose first group counts `t1` in `core-a`, and an empty second.
fn grouping() -> VersionedDocument {
    let mut document = Document::read(serde_json::Value::Null).unwrap();
    document.create(id(1), "One").unwrap();
    document.create(id(2), "Two").unwrap();
    document.add_member(id(1), "core-a", "t1", None).unwrap();
    VersionedDocument {
        version: 3,
        value: document,
    }
}

/// A move of `t1` from group `from` to group `to`.
fn move_edit(from: u128, to: u128) -> Edit {
    Edit::MoveMember {
        from: id(from),
        to: id(to),
        core_id: "core-a".into(),
        terminal_id: "t1".into(),
        machine_id: None,
    }
}

/// The refusal a write naming a version another writer already moved earns.
fn stale() -> CoreError {
    CoreError::Refused {
        method: Method::DocSet,
        kind: Some("conflict".into()),
        message: "stale version".into(),
        hint: None,
    }
}

/// A Core that answers `doc.set` with the next version, keeping the versions
/// it was asked to write and the values it was sent. Its first `refusals`
/// writes refuse as stale, which sends the edit to `latest` for one rebase.
#[derive(Default)]
struct Peer {
    reads: usize,
    versions: Vec<u64>,
    values: Vec<serde_json::Value>,
}

impl Peer {
    fn apply(
        &mut self,
        base: &VersionedDocument,
        latest: &VersionedDocument,
        refusals: usize,
        edit: &Edit,
    ) -> Result<VersionedDocument> {
        let mut refused = 0;
        apply_with(
            base.clone(),
            edit,
            || {
                self.reads += 1;
                Ok(latest.clone())
            },
            |value, version| {
                self.versions.push(version);
                self.values.push(value.clone());
                if refused < refusals {
                    refused += 1;
                    return Err(stale());
                }
                Ok(version + 1)
            },
        )
    }
}

/// The terminals the document `value` counts in group `group`.
fn members(value: &serde_json::Value, group: Uuid) -> Vec<String> {
    Document::read(value.clone())
        .unwrap()
        .workspaces()
        .iter()
        .filter(|row| row.id == group)
        .flat_map(|row| row.members.iter().map(|member| member.terminal_id.clone()))
        .collect()
}

/// The groups the document `value` carries, in its own order.
fn groups(value: &serde_json::Value) -> Vec<Uuid> {
    Document::read(value.clone())
        .unwrap()
        .workspaces()
        .iter()
        .map(|row| row.id)
        .collect()
}

/// Every edit that names one workspace.
fn single_position_edits() -> [Edit; 6] {
    [
        Edit::AddMember {
            id: id(1),
            core_id: "core-a".into(),
            terminal_id: "t7".into(),
            machine_id: None,
        },
        Edit::Archive {
            id: id(1),
            archived: true,
        },
        Edit::Create {
            id: id(9),
            label: "Nine".into(),
        },
        Edit::Delete { id: id(1) },
        Edit::RemoveMember {
            id: id(1),
            core_id: "core-a".into(),
            terminal_id: "t1".into(),
        },
        Edit::Rename {
            id: id(1),
            label: "Renamed".into(),
        },
    ]
}

#[test]
fn a_move_takes_the_member_from_one_group_and_gives_it_to_the_other() {
    let base = grouping();
    let mut peer = Peer::default();
    let moved = peer.apply(&base, &base, 0, &move_edit(1, 2)).unwrap();
    assert_eq!(peer.versions, [base.version], "one write");
    assert_eq!(peer.reads, 0, "a move that meets no conflict never rereads");
    assert_eq!(members(&peer.values[0], id(1)), Vec::<String>::new());
    assert_eq!(members(&peer.values[0], id(2)), ["t1"]);
    assert_eq!(moved.version, base.version + 1);
}

#[test]
fn a_move_to_the_same_group_never_reads_or_writes() {
    let base = grouping();
    let mut peer = Peer::default();
    let result = peer.apply(&base, &base, 1, &move_edit(1, 1));
    assert!(matches!(result, Err(Error::SameWorkspace)));
    assert_eq!(
        (peer.reads, peer.versions.len()),
        (0, 0),
        "the answer is known before the document is touched"
    );
}

#[test]
fn a_move_needs_the_member_in_its_source_group() {
    let base = grouping();
    let mut peer = Peer::default();
    // `t1` is in the second group, not in the one this move takes it from.
    let result = peer.apply(&base, &base, 0, &move_edit(2, 1));
    assert!(matches!(
        result,
        Err(Error::Document(DocumentError::MissingTerminalRef))
    ));
    assert!(peer.versions.is_empty(), "nothing was written");
}

#[test]
fn a_move_refuses_a_group_that_already_holds_it() {
    let mut base = grouping();
    base.value.add_member(id(2), "core-a", "t1", None).unwrap();
    let mut peer = Peer::default();
    let result = peer.apply(&base, &base, 0, &move_edit(1, 2));
    assert!(matches!(
        result,
        Err(Error::Document(DocumentError::DuplicateTerminalRef))
    ));
    assert!(peer.versions.is_empty(), "nothing was written");
}

#[test]
fn a_move_refuses_a_group_the_document_does_not_have() {
    let base = grouping();
    let mut peer = Peer::default();
    let missing_source = peer.apply(&base, &base, 0, &move_edit(9, 2));
    assert!(matches!(
        missing_source,
        Err(Error::Document(DocumentError::MissingWorkspace(missing))) if missing == id(9)
    ));
    let missing_destination = peer.apply(&base, &base, 0, &move_edit(1, 9));
    assert!(matches!(
        missing_destination,
        Err(Error::Document(DocumentError::MissingWorkspace(missing))) if missing == id(9)
    ));
    assert!(peer.versions.is_empty(), "nothing was written");
}

#[test]
fn positions_name_a_move_source_first() {
    let mut named = Vec::new();
    for edit in single_position_edits() {
        let ids = edit.positions().ids().collect::<Vec<_>>();
        assert_eq!(ids.len(), 1, "{edit:?} is fenced at one record");
        named.push(ids[0]);
    }
    assert_eq!(
        named,
        [id(1), id(1), id(9), id(1), id(1), id(1)],
        "each of the six edits names the one workspace it changes"
    );
    assert_eq!(
        move_edit(1, 2).positions().ids().collect::<Vec<_>>(),
        [id(1), id(2)],
        "the source is named before the destination"
    );
    assert_eq!(
        Positions::Two {
            from: id(3),
            to: id(4)
        }
        .ids()
        .collect::<Vec<_>>(),
        [id(3), id(4)]
    );
}

#[test]
fn a_rename_of_either_group_refuses_the_move() {
    let base = grouping();
    for renamed in [id(1), id(2)] {
        let mut latest = base.clone();
        latest.value.rename(renamed, "Changed elsewhere").unwrap();
        latest.version += 1;
        let mut peer = Peer::default();
        let result = peer.apply(&base, &latest, 1, &move_edit(1, 2));
        assert!(
            matches!(result, Err(Error::Changed(changed)) if changed == renamed),
            "the refusal names the group that changed"
        );
        assert_eq!(peer.versions, [base.version], "a refusal is not retried");
    }
}

#[test]
fn a_third_group_created_rebases_the_move() {
    let base = grouping();
    let mut latest = base.clone();
    latest.value.create(id(3), "Three").unwrap();
    latest.version = 5;
    let mut peer = Peer::default();
    let moved = peer.apply(&base, &latest, 1, &move_edit(1, 2)).unwrap();
    assert_eq!(
        peer.versions,
        [base.version, 5],
        "the rebase writes over the version it read"
    );
    assert_eq!(members(&peer.values[1], id(1)), Vec::<String>::new());
    assert_eq!(members(&peer.values[1], id(2)), ["t1"]);
    assert_eq!(
        groups(&peer.values[1]),
        [id(1), id(2), id(3)],
        "the other writer's group is kept"
    );
    assert_eq!(moved.version, 6);
}

#[test]
fn an_added_terminal_in_either_group_refuses_the_move() {
    let base = grouping();
    for changed in [id(1), id(2)] {
        let mut latest = base.clone();
        latest
            .value
            .add_member(changed, "core-a", "t9", None)
            .unwrap();
        let mut peer = Peer::default();
        let result = peer.apply(&base, &latest, 1, &move_edit(1, 2));
        assert!(
            matches!(result, Err(Error::Changed(named)) if named == changed),
            "a group that gained a pane is one this move may not write"
        );
    }
}

#[test]
fn a_same_terminal_moved_by_another_window_refuses_the_move() {
    let base = grouping();
    let mut latest = base.clone();
    latest.value.create(id(3), "Three").unwrap();
    latest.value.remove_member(id(1), "core-a", "t1").unwrap();
    latest
        .value
        .add_member(id(3), "core-a", "t1", None)
        .unwrap();
    let mut peer = Peer::default();
    let result = peer.apply(&base, &latest, 1, &move_edit(1, 2));
    assert!(matches!(result, Err(Error::Changed(changed)) if changed == id(1)));
}

#[test]
fn an_archived_destination_refuses_the_move() {
    let base = grouping();
    let mut latest = base.clone();
    latest.value.archive(id(2), true).unwrap();
    let mut peer = Peer::default();
    let result = peer.apply(&base, &latest, 1, &move_edit(1, 2));
    assert!(matches!(result, Err(Error::Changed(changed)) if changed == id(2)));
}

#[test]
fn a_second_conflict_after_the_rebase_is_a_conflict() {
    let base = grouping();
    let mut latest = base.clone();
    latest.value.create(id(3), "Three").unwrap();
    latest.version = 5;
    let mut peer = Peer::default();
    let result = peer.apply(&base, &latest, 2, &move_edit(1, 2));
    assert!(matches!(result, Err(Error::Conflict)));
    assert_eq!(peer.versions, [base.version, 5], "there is no third write");
}

#[test]
fn the_six_existing_edits_keep_their_outcome() {
    let base = grouping();
    let mut elsewhere = base.clone();
    elsewhere.value.create(id(3), "Three").unwrap();
    elsewhere.value.rename(id(2), "Renamed").unwrap();
    for edit in single_position_edits() {
        let named = edit.positions().ids().next().unwrap();
        assert_eq!(
            edit.conflict(&base.value, &elsewhere.value),
            None,
            "{edit:?} rebases over a change to another group"
        );
        let mut own = base.value.clone();
        match &edit {
            Edit::Create { .. } => own.create(named, "Taken").unwrap(),
            _ => own.delete(named).unwrap(),
        }
        assert_eq!(
            edit.conflict(&base.value, &own),
            Some(named),
            "{edit:?} refuses its own record's change"
        );
    }
}
