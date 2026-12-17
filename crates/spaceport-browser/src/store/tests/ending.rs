// ABOUTME: Exercises Core ownership and retries for explicitly closed tabs.
// ABOUTME: Uses an injected clock and one completion signal per attempt.
use super::*;
use std::time::{Duration, Instant};

fn group(core: &str) -> CoreGroupKey {
    CoreGroupKey::new(core, None, "spaceport", Uuid::from_u128(71)).unwrap()
}

fn machine_group(core: &str, machine: &str) -> CoreGroupKey {
    CoreGroupKey::new(core, Some(machine), "spaceport", Uuid::from_u128(71)).unwrap()
}

#[test]
fn unproven_ownership_never_authorizes_an_ending() {
    let mut store = Store::default();
    let legacy = store
        .open(Scope::endpoint("hub-a"), "w", terminal("t2"), None)
        .unwrap();
    let mut restored =
        Store::restored_for_test(&serde_json::to_vec(&store.saved()).unwrap()).unwrap();
    restored.close(legacy).unwrap();
    assert!(!restored.has_ending());
}

#[test]
fn a_machine_scoped_group_ends_its_own_terminal_under_the_machines_name() {
    let mut store = Store::default();
    let now = Instant::now();
    let local = TerminalId::new("t7").unwrap();
    let qualified = TerminalId::new("box/t7").unwrap();
    // The same local ID in a group on this Core is this Core's own terminal.
    let here = store.open_core(&group("hub-a"), terminal("t7")).unwrap();
    let there = store
        .open_core(&machine_group("hub-a", "box"), terminal("t7"))
        .unwrap();
    assert_eq!(store.terminal_core(there, &local), Some("hub-a"));
    assert_eq!(
        store.terminal_end(there, &local),
        Some(("hub-a", qualified.clone()))
    );
    store.close(there).unwrap();
    let (ended, done) = store.claim_ending("hub-a", now).unwrap();
    assert_eq!(ended, qualified);
    done.confirm();
    store.poll_endings(now);
    assert!(!store.has_ending());
    assert!(store.get(here).is_some());
    store.close(here).unwrap();
    let (ended, _) = store.claim_ending("hub-a", now).unwrap();
    assert_eq!(ended, local);
}

#[test]
fn a_machine_scoped_group_ends_one_member_however_the_tab_spells_it() {
    let mut store = Store::default();
    let now = Instant::now();
    let qualified = TerminalId::new("box/t7").unwrap();
    let local = TerminalId::new("t7").unwrap();
    let spelled = store
        .open_core(&machine_group("hub-a", "box"), terminal("t7"))
        .unwrap();
    let named = store
        .open_core(&machine_group("hub-a", "box"), terminal("box/t7"))
        .unwrap();
    // Both tabs drive the one terminal Core lists as `box/t7`.
    assert!(!store.will_queue_end(store.get(spelled).unwrap(), &local));
    store.close(named).unwrap();
    assert!(!store.has_ending());
    assert!(store.will_queue_end(store.get(spelled).unwrap(), &local));
    store.close(spelled).unwrap();
    let (ended, _) = store.claim_ending("hub-a", now).unwrap();
    assert_eq!(ended, qualified);
}

#[test]
fn a_machine_scoped_group_ends_nothing_it_cannot_spell() {
    for (machine, pane) in [
        // A pane Core spells with another machine is not this group's terminal.
        ("box", "lab/t7"),
        // Shapes Core could not resolve as one machine's terminal.
        ("box", "/t7"),
        ("box", "t7/"),
        ("bo/x", "t7"),
    ] {
        let mut store = Store::default();
        let at = TerminalId::new(pane).unwrap();
        let tab = store
            .open_core(&machine_group("hub-a", machine), terminal(pane))
            .unwrap();
        assert_eq!(store.terminal_core(tab, &at), None, "{machine} {pane}");
        assert_eq!(store.terminal_end(tab, &at), None, "{machine} {pane}");
        store.close(tab).unwrap();
        assert!(!store.has_ending(), "{machine} {pane}");
    }
}

#[test]
fn a_reopened_machine_scoped_driver_withdraws_its_own_lookup() {
    let mut store = Store::default();
    let now = Instant::now();
    let tab = store
        .open_core(&machine_group("hub-a", "box"), terminal("t7"))
        .unwrap();
    store.close(tab).unwrap();
    let (_, attempt) = store.claim_ending("hub-a", now).unwrap();
    store
        .open_core(&machine_group("hub-a", "box"), terminal("t7"))
        .unwrap();
    assert!(!attempt.dispatch());
    drop(attempt);
    store.poll_endings(now);
    assert!(!store.has_ending());
}

#[test]
fn a_machine_qualified_member_ends_on_the_core_that_lists_it() {
    let mut store = Store::default();
    let now = Instant::now();
    let local = TerminalId::new("t7").unwrap();
    let qualified = TerminalId::new("box/t7").unwrap();
    let local_tab = store.open_core(&group("hub-a"), terminal("t7")).unwrap();
    let remote = store
        .open_core(&group("hub-a"), terminal("box/t7"))
        .unwrap();
    assert_eq!(store.terminal_core(remote, &qualified), Some("hub-a"));
    assert_eq!(store.terminal_core(local_tab, &local), Some("hub-a"));
    store.close(remote).unwrap();
    let (ended, done) = store.claim_ending("hub-a", now).unwrap();
    // The address the Core listed, not the local ID the other tab holds.
    assert_eq!(ended, qualified);
    done.confirm();
    store.poll_endings(now);
    assert!(!store.has_ending());
    assert!(store.get(local_tab).is_some());
    store.close(local_tab).unwrap();
    let (ended, _) = store.claim_ending("hub-a", now).unwrap();
    assert_eq!(ended, local);
}

#[test]
fn a_machine_qualified_member_keeps_running_while_another_tab_drives_it() {
    let mut store = Store::default();
    let first = store
        .open_core(&group("hub-a"), terminal("box/t7"))
        .unwrap();
    let second = store
        .open_core(&group("hub-a"), terminal("box/t7"))
        .unwrap();
    let qualified = TerminalId::new("box/t7").unwrap();
    assert!(!store.will_queue_end(store.get(first).unwrap(), &qualified));
    store.close(second).unwrap();
    assert!(!store.has_ending());
    // The tab that still drives it owns the one end left to queue.
    assert!(store.will_queue_end(store.get(first).unwrap(), &qualified));
    store.close(first).unwrap();
    let (ended, _) = store.claim_ending("hub-a", Instant::now()).unwrap();
    assert_eq!(ended, qualified);
}

#[test]
fn a_herdr_one_tab_never_claims_a_machine_qualified_address() {
    let mut store = Store::default();
    let qualified = TerminalId::new("box/t7").unwrap();
    let tab = store
        .open_spawned(Scope::endpoint("local"), "w", &qualified, "hub-a")
        .unwrap();
    assert_eq!(store.terminal_core(tab, &qualified), None);
    store.close(tab).unwrap();
    assert!(!store.has_ending());
}

#[test]
fn a_move_out_of_a_machine_scoped_group_is_refused() {
    let mut store = Store::default();
    let local = TerminalId::new("t7").unwrap();
    let mut panes = Panes::single(local.clone());
    panes
        .split(&local, Axis::Row, TerminalId::new("t8").unwrap())
        .unwrap();
    let from = store
        .open_core(
            &machine_group("hub-a", "box"),
            Some(Location::CoreTerminal {
                panes,
                observe: false,
                name: None,
            }),
        )
        .unwrap();
    let to = store.open_core(&group("hub-a"), terminal("t9")).unwrap();
    let before = serde_json::to_vec(&store.saved()).unwrap();
    // The target group would spell the pane as its own `t7`.
    assert!(!store.move_terminal(from, &local, to));
    assert_eq!(serde_json::to_vec(&store.saved()).unwrap(), before);
}

fn close(store: &mut Store, core: &str, name: &str) {
    let tab = store.open_core(&group(core), terminal(name)).unwrap();
    store.close(tab).unwrap();
}

#[test]
fn ownership_and_acknowledgments_do_not_cross_core_boundaries() {
    let mut store = Store::default();
    let now = Instant::now();
    let b = store.open_core(&group("hub-b"), terminal("t1")).unwrap();
    close(&mut store, "hub-a", "t1");
    assert!(store.claim_ending("hub-b", now).is_none());
    let (a_id, a_done) = store.claim_ending("hub-a", now).unwrap();
    store.close(b).unwrap();
    let (b_id, b_done) = store.claim_ending("hub-b", now).unwrap();
    assert_eq!(a_id, b_id);
    close(&mut store, "hub-a", "t1");
    assert!(store.claim_ending("hub-a", now).is_none());
    b_done.confirm();
    drop(a_done);
    store.poll_endings(now);
    let later = now + Duration::from_secs(60);
    assert!(store.claim_ending("hub-b", later).is_none());
    assert!(store.claim_ending("hub-a", later).is_some());
}

#[test]
fn a_driver_reopened_before_retry_protects_its_terminal() {
    let mut store = Store::default();
    let now = Instant::now();
    close(&mut store, "hub-a", "t1");
    drop(store.claim_ending("hub-a", now).unwrap());
    store.poll_endings(now);
    store.open_core(&group("hub-a"), terminal("t1")).unwrap();
    assert!(
        store
            .claim_ending("hub-a", now + Duration::from_secs(60))
            .is_none()
    );
    assert!(!store.has_ending());
}

#[test]
fn worker_loss_backs_off_to_a_cap_without_expiring_the_close() {
    let mut store = Store::default();
    let mut now = Instant::now();
    close(&mut store, "hub-a", "t1");
    for seconds in [1, 2, 4, 8, 16, 30, 30, 30] {
        drop(store.claim_ending("hub-a", now).unwrap());
        store.poll_endings(now);
        now += Duration::from_secs(seconds);
        assert!(
            store
                .claim_ending("hub-a", now - Duration::from_millis(1))
                .is_none()
        );
    }
    let (_, done) = store.claim_ending("hub-a", now).unwrap();
    done.confirm();
    store.poll_endings(now);
    assert!(!store.has_ending());
}

#[test]
fn all_windows_share_a_bounded_number_of_attempts() {
    let mut store = Store::default();
    let now = Instant::now();
    let mut attempts = Vec::new();
    for i in 1..=crate::store::ending::MAX_IN_FLIGHT {
        close(&mut store, "hub-a", &format!("t{i}"));
        attempts.push(store.claim_ending("hub-a", now).unwrap());
    }
    close(&mut store, "hub-b", "t1");
    assert!(store.claim_ending("hub-b", now).is_none());
    attempts.pop().unwrap().1.confirm();
    store.poll_endings(now);
    assert!(store.claim_ending("hub-b", now).is_some());
}

#[test]
fn legacy_proof_is_specific_to_a_saved_tab_and_pane_and_expires_on_removal() {
    let mut store = Store::default();
    let mut open = |core: &str| {
        store
            .open_spawned(
                Scope::endpoint("local"),
                "w",
                &TerminalId::new("t1").unwrap(),
                core,
            )
            .unwrap()
    };
    let a = open("hub-a");
    let b = open("hub-b");
    let bytes = serde_json::to_vec(&store.saved()).unwrap();
    let mut restored = Store::restored_for_test(&bytes).unwrap();
    restored.close(a).unwrap();
    assert!(restored.claim_ending("hub-a", Instant::now()).is_some());
    let t1 = TerminalId::new("t1").unwrap();
    restored
        .edit_panes(b, |panes| {
            panes
                .split(&t1, Axis::Row, TerminalId::new("t2").unwrap())
                .unwrap();
            assert!(panes.remove(&t1));
        })
        .unwrap();
    restored
        .edit_panes(b, |panes| {
            panes.split(&TerminalId::new("t2").unwrap(), Axis::Row, t1)
        })
        .unwrap()
        .unwrap();
    restored.close(b).unwrap();
    assert!(restored.claim_ending("hub-b", Instant::now()).is_none());
}

#[test]
fn detaching_a_reopened_driver_withdraws_an_older_close_but_not_another_cores() {
    for running in [false, true] {
        let mut store = Store::default();
        let now = Instant::now();
        close(&mut store, "hub-a", "t1");
        close(&mut store, "hub-b", "t1");
        let attempt = running.then(|| store.claim_ending("hub-a", now).unwrap());
        let reopened = store.open_core(&group("hub-a"), terminal("t1")).unwrap();
        store.detach(reopened).unwrap();
        drop(attempt);
        store.poll_endings(now);
        let later = now + Duration::from_secs(60);
        assert!(store.claim_ending("hub-a", later).is_none());
        assert!(store.claim_ending("hub-b", later).is_some());
    }
}

#[test]
fn ambiguous_or_stale_saved_proof_preserves_the_tab_without_end_permission() {
    let mut store = Store::default();
    let tab = store
        .open(Scope::endpoint("local"), "w", terminal("t1"), None)
        .unwrap();
    let mut saved = serde_json::to_value(store.saved()).unwrap();
    for records in [
        serde_json::json!([{"tab":tab,"terminal":"t1","core":"hub-a"}, {"tab":tab,"terminal":"t1","core":"hub-b"}]),
        serde_json::json!([{"tab":tab,"terminal":"t2","core":"hub-a"}]),
        serde_json::json!([{"tab":tab,"terminal":"t1","core":""}]),
    ] {
        saved["legacy_owners"] = records;
        let mut restored = Store::restored_for_test(&serde_json::to_vec(&saved).unwrap()).unwrap();
        assert_eq!(restored.get(tab), store.get(tab));
        restored.close(tab).unwrap();
        assert!(!restored.has_ending());
    }
}

#[test]
fn names_and_noncanonical_selectors_never_enter_the_queue() {
    for selector in [
        "build",
        "t",
        "t0",
        "t01",
        "t+1",
        "t1 ",
        "t１",
        "t18446744073709551616",
        // A machine's name needs a terminal of its own on the right.
        "/t1",
        "box/",
        "box/t0",
        "box/t+1",
        "box/t1/",
        "box/lab/t1",
        "box/t18446744073709551616",
    ] {
        let mut store = Store::default();
        close(&mut store, "hub-a", selector);
        let tab = store
            .open_spawned(
                Scope::endpoint("local"),
                "w",
                &TerminalId::new(selector).unwrap(),
                "hub-a",
            )
            .unwrap();
        store.close(tab).unwrap();
        assert!(!store.has_ending(), "{selector}");
    }
}

#[test]
fn only_an_end_the_queue_takes_is_admitted_by_will_queue_end() {
    let mut store = Store::default();
    let named = store
        .open_core(&group("hub-a"), terminal("pane-a"))
        .unwrap();
    let shared = store.open_core(&group("hub-a"), terminal("t1")).unwrap();
    let mirror = store
        .open_core(
            &group("hub-a"),
            Some(Location::CoreTerminal {
                panes: Panes::single(TerminalId::new("t2").unwrap()),
                observe: true,
                name: None,
            }),
        )
        .unwrap();
    // A second tab of the group drives the same terminal: ending it would end
    // what that tab shows too.
    store.open_core(&group("hub-a"), terminal("t1")).unwrap();
    let check = |store: &Store, tab: TabId, name: &str, expected: bool| {
        let terminal = TerminalId::new(name).unwrap();
        assert_eq!(
            store.will_queue_end(store.get(tab).unwrap(), &terminal),
            expected,
            "{name}"
        );
    };
    check(&store, named, "pane-a", false);
    check(&store, shared, "t1", false);
    check(&store, mirror, "t2", false);
    let alone = store.open_core(&group("hub-b"), terminal("t1")).unwrap();
    check(&store, alone, "t1", true);
}

#[test]
fn duplicate_saved_ids_restore_neither_target_even_when_one_row_is_rejected() {
    let mut store = Store::default();
    let first = store.open_core(&group("hub-a"), terminal("t1")).unwrap();
    let second = store.open_core(&group("hub-b"), terminal("t1")).unwrap();
    let good = store.open_core(&group("hub-c"), terminal("t1")).unwrap();
    let mut duplicate = store.get(second).unwrap().clone();
    duplicate.id = first;
    let original = serde_json::to_string(store.get(first).unwrap()).unwrap();
    let kept = serde_json::to_string(store.get(good).unwrap()).unwrap();
    for row in [
        serde_json::to_string(&duplicate).unwrap(),
        r#"{"id":0,"location":{"kind":"future"}}"#.into(),
        r#"[0,"bad"]"#.into(),
        r#"{"id":0,"id":92}"#.into(),
    ] {
        let bytes = format!(r#"{{"tabs":[{original},{row},{kept}]}}"#);
        assert!(Store::restored_for_test(bytes.as_bytes()).is_err());
        let (recovered, expansions) = saved::recover(bytes.as_bytes());
        assert!(expansions.is_empty());
        assert_eq!(recovered.tabs, [store.get(good).unwrap().clone()], "{row}");
    }
}

#[test]
fn pane_edits_and_visits_revoke_only_uncommitted_dispatches() {
    for visited in [false, true] {
        let mut store = Store::default();
        let now = Instant::now();
        let tab = store.open_core(&group("hub-a"), terminal("t2")).unwrap();
        close(&mut store, "hub-a", "t1");
        let (_, attempt) = store.claim_ending("hub-a", now).unwrap();
        if visited {
            store.visited(tab, terminal("t1"), None);
        } else {
            store
                .edit_panes(tab, |panes| {
                    panes.split(
                        &TerminalId::new("t2").unwrap(),
                        Axis::Row,
                        TerminalId::new("t1").unwrap(),
                    )
                })
                .unwrap()
                .unwrap();
        }
        assert!(!attempt.dispatch());
        drop(attempt);
        store.poll_endings(now);
        assert!(!store.has_ending());
    }
}

#[test]
fn a_dispatched_request_cannot_be_recalled_but_its_retry_can() {
    let mut store = Store::default();
    let now = Instant::now();
    close(&mut store, "hub-a", "t1");
    let (_, attempt) = store.claim_ending("hub-a", now).unwrap();
    assert!(attempt.dispatch());
    assert!(!attempt.dispatch());
    store.open_core(&group("hub-a"), terminal("t1")).unwrap();
    drop(attempt);
    store.poll_endings(now);
    assert!(!store.has_ending());
}

#[test]
fn inserting_a_known_legacy_driver_cancels_only_the_matching_cores_lookup() {
    for split in [false, true] {
        let mut store = Store::default();
        let now = Instant::now();
        for core in ["hub-a", "hub-b"] {
            close(&mut store, core, "t1");
        }
        let (_, a) = store.claim_ending("hub-a", now).unwrap();
        let (_, b) = store.claim_ending("hub-b", now).unwrap();
        let id = TerminalId::new("t1").unwrap();
        if split {
            let tab = store
                .open(Scope::endpoint("local"), "w", terminal("t2"), None)
                .unwrap();
            store
                .split_terminal(
                    tab,
                    &TerminalId::new("t2").unwrap(),
                    Axis::Row,
                    &id,
                    Some("hub-a"),
                )
                .unwrap()
                .unwrap();
        } else {
            store
                .open_spawned(Scope::endpoint("local"), "w", &id, "hub-a")
                .unwrap();
        }
        assert!(!a.dispatch());
        assert!(b.dispatch());
        b.confirm();
        drop(a);
        store.poll_endings(now);
        assert!(!store.has_ending());
    }
}

#[test]
fn stale_and_ambiguous_proof_do_not_hide_an_unrelated_legacy_owner() {
    let mut store = Store::default();
    let id = TerminalId::new("t1").unwrap();
    let good = store
        .open_spawned(Scope::endpoint("local"), "w", &id, "hub-a")
        .unwrap();
    let bad = store
        .open_spawned(Scope::endpoint("local"), "w", &id, "hub-b")
        .unwrap();
    let mut file = serde_json::to_value(store.saved()).unwrap();
    let owners = file["legacy_owners"].as_array_mut().unwrap();
    owners.push(serde_json::json!({"tab":bad,"terminal":"t1","core":"hub-c"}));
    owners.push(serde_json::json!({"tab":good,"terminal":"t9","core":"hub-d"}));
    let bytes = serde_json::to_vec(&file).unwrap();
    let restored = Store::restored_for_test(&bytes).unwrap();
    assert_eq!(restored.terminal_core(good, &id), Some("hub-a"));
    assert_eq!(restored.terminal_core(bad, &id), None);
    assert_eq!(restored.legacy_owners.len(), 1);
}

#[test]
fn partial_restore_keeps_only_unambiguous_proof_for_surviving_tabs() {
    let mut store = Store::default();
    let id = TerminalId::new("t1").unwrap();
    let good = store
        .open_spawned(Scope::endpoint("local"), "w", &id, "hub-a")
        .unwrap();
    let bad = store
        .open_spawned(Scope::endpoint("local"), "w", &id, "hub-b")
        .unwrap();
    let mut file = serde_json::to_value(store.saved()).unwrap();
    file["tabs"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"id":bad,"location":{"kind":"future"}}));
    file["legacy_owners"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"tab":good,"terminal":"t9","core":"hub-d"}));
    let bytes = serde_json::to_vec(&file).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("browser-tabs.json");
    std::fs::write(&path, bytes).unwrap();
    let mut restored = Store::default();
    restored.restore_tabs(&path).unwrap();
    assert_eq!(restored.terminal_core(good, &id), Some("hub-a"));
    assert!(restored.get(bad).is_none());
    assert_eq!(restored.legacy_owners.len(), 1);
    restored.close(good).unwrap();
    assert!(restored.claim_ending("hub-a", Instant::now()).is_some());
}

#[test]
fn a_rejected_tree_never_borrows_a_readable_siblings_ownership() {
    let mut store = Store::default();
    let id = TerminalId::new("t1").unwrap();
    let good = store
        .open_spawned(Scope::endpoint("local"), "w", &id, "hub-a")
        .unwrap();
    let mut file = serde_json::to_value(store.saved()).unwrap();
    let mut repeated = file["tabs"][0].clone();
    repeated["id"] = serde_json::json!(7);
    repeated["location"]["observe"] = serde_json::json!(true);
    repeated["location"]["panes"] = serde_json::json!({
        "axis": "column",
        "share": 350,
        "first": "z",
        "second": {"axis": "row", "share": 500, "first": "a", "second": "z"},
    });
    file["tabs"].as_array_mut().unwrap().push(repeated);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("browser-tabs.json");
    std::fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
    let mut restored = Store::default();
    restored.restore_tabs(&path).unwrap();
    assert_eq!(
        restored.tabs().count(),
        3,
        "the readable row and two mirrors"
    );
    // The proof still names the pane the readable row holds, and only that row.
    assert_eq!(restored.terminal_core(good, &id), Some("hub-a"));
    assert_eq!(restored.legacy_owners.len(), 1);
    let z = TerminalId::new("z").unwrap();
    assert_eq!(restored.terminal_core(TabId(7), &z), None);
    restored.close(good).unwrap();
    assert!(restored.claim_ending("hub-a", Instant::now()).is_some());
}

#[test]
fn a_malformed_positional_proof_makes_its_pane_ambiguous_and_keeps_an_unrelated_one() {
    let mut store = Store::default();
    let t1 = TerminalId::new("t1").unwrap();
    let t2 = TerminalId::new("t2").unwrap();
    let ambiguous = store
        .open_spawned(Scope::endpoint("local"), "w", &t1, "hub-a")
        .unwrap();
    let unrelated = store
        .open_spawned(Scope::endpoint("local"), "w", &t2, "hub-b")
        .unwrap();
    // Saved proof reads positionally too, and a null core is still a claim on
    // the same pane, whichever order the file lists the two records in.
    for records in [
        serde_json::json!([[0, "t1", "hub-a"], [0, "t1", null], [1, "t2", "hub-b"]]),
        serde_json::json!([[0, "t1", null], [0, "t1", "hub-a"], [1, "t2", "hub-b"]]),
    ] {
        let mut file = serde_json::to_value(store.saved()).unwrap();
        file["legacy_owners"] = records.clone();
        let mut restored = Store::restored_for_test(&serde_json::to_vec(&file).unwrap()).unwrap();
        assert_eq!(restored.terminal_core(ambiguous, &t1), None, "{records}");
        assert_eq!(
            restored.terminal_core(unrelated, &t2),
            Some("hub-b"),
            "{records}"
        );
        assert_eq!(restored.legacy_owners.len(), 1, "{records}");
        restored.close(ambiguous).unwrap();
        assert!(!restored.has_ending(), "{records}");
        restored.close(unrelated).unwrap();
        assert!(
            restored.claim_ending("hub-b", Instant::now()).is_some(),
            "{records}"
        );
    }
}

// Keep the proof bytes intact: a JSON object built through Value drops duplicate keys.
fn check_named_claim(fields: &str, ambiguous: &[u64]) {
    let tabs = r#"[
        {"id":0,"scope":"local","workspace_id":"w","title":"A","location":{"kind":"core_terminal","panes":"t1"}},
        {"id":1,"scope":"local","workspace_id":"w","title":"B","location":{"kind":"core_terminal","panes":"t2"}},
        {"id":2,"scope":"local","workspace_id":"w","title":"C","location":{"kind":"core_terminal","panes":"t3"}}
    ]"#;
    let proofs = r#"{"tab":0,"terminal":"t1","core":"hub-a"},
        {"tab":1,"terminal":"t2","core":"hub-a"},
        {"tab":2,"terminal":"t3","core":"hub-a"}"#;
    let bad = format!(r#"{{{fields},"core":"hub-b"}}"#);
    for records in [format!("{proofs},{bad}"), format!("{bad},{proofs}")] {
        let file = format!(r#"{{"tabs":{tabs},"legacy_owners":[{records}]}}"#);
        let mut store = Store::restored_for_test(file.as_bytes()).unwrap();
        let (recovered, _) = saved::recover(file.as_bytes());
        assert_eq!(
            serde_json::to_vec(&recovered.legacy_owners).unwrap(),
            serde_json::to_vec(&store.legacy_owners).unwrap()
        );
        for (tab, terminal) in [(0, "t1"), (1, "t2"), (2, "t3")] {
            let expected = (!ambiguous.contains(&tab)).then_some("hub-a");
            let id = TerminalId::new(terminal).unwrap();
            assert_eq!(store.terminal_core(TabId(tab), &id), expected, "{records}");
            store.close(TabId(tab)).unwrap();
            let claimed = store.claim_ending("hub-a", Instant::now());
            assert_eq!(claimed.map(|(id, _)| id), expected.map(|_| id), "{records}");
        }
    }
}

#[test]
fn a_malformed_duplicate_cannot_erase_a_readable_pane_claim() {
    for fields in [
        r#""tab":0,"terminal":"t1","tab":null"#,
        r#""tab":null,"terminal":"t1","tab":0"#,
        r#""terminal":"t1","tab":0,"terminal":null"#,
        r#""terminal":null,"tab":0,"terminal":"t1""#,
    ] {
        check_named_claim(fields, &[0]);
    }
}

#[test]
fn contradictory_keys_disqualify_every_matching_pane_but_no_other() {
    for fields in [
        r#""tab":0,"tab":1,"terminal":"t1""#,
        r#""tab":1,"tab":0,"terminal":"t1""#,
        r#""tab":0,"terminal":"t1","terminal":"t2""#,
        r#""tab":0,"terminal":"t2","terminal":"t1""#,
    ] {
        check_named_claim(fields, &[0]);
    }
    for fields in [
        r#""tab":0,"terminal":"t2","tab":1,"terminal":"t1""#,
        r#""tab":1,"terminal":"t1","tab":0,"terminal":"t2""#,
    ] {
        check_named_claim(fields, &[0, 1]);
    }
}

#[test]
fn a_refused_move_does_not_change_either_tree_or_withdraw_a_lookup() {
    let mut store = Store::default();
    let id = TerminalId::new("t1").unwrap();
    let scope = Scope::endpoint("local");
    let from = store
        .open(scope.clone(), "w", terminal("t2"), None)
        .unwrap();
    let to = store.open(scope, "w", terminal("t3"), None).unwrap();
    close(&mut store, "hub-a", "t1");
    let (_, attempt) = store.claim_ending("hub-a", Instant::now()).unwrap();
    let before = serde_json::to_vec(&store.saved()).unwrap();
    assert!(!store.move_terminal(from, &id, to));
    assert_eq!(serde_json::to_vec(&store.saved()).unwrap(), before);
    assert!(attempt.dispatch());
}

#[test]
fn a_move_saves_the_transferred_proof_only_with_the_new_tree() {
    let mut store = Store::default();
    let id = TerminalId::new("t1").unwrap();
    let scope = Scope::endpoint("local");
    let from = store
        .open_spawned(scope.clone(), "w", &id, "hub-a")
        .unwrap();
    let to = store
        .open_spawned(scope, "w", &TerminalId::new("t3").unwrap(), "hub-b")
        .unwrap();
    store
        .split_terminal(
            from,
            &id,
            Axis::Row,
            &TerminalId::new("t2").unwrap(),
            Some("hub-a"),
        )
        .unwrap()
        .unwrap();
    let other = store.open_core(&group("hub-b"), terminal("t4")).unwrap();
    let before = serde_json::to_vec(&store.saved()).unwrap();
    assert!(!store.move_terminal(from, &id, other));
    assert_eq!(serde_json::to_vec(&store.saved()).unwrap(), before);
    assert!(store.move_terminal(from, &id, to));
    let restored = Store::restored_for_test(&serde_json::to_vec(&store.saved()).unwrap()).unwrap();
    assert_eq!(restored.terminal_core(from, &id), None);
    assert_eq!(restored.terminal_core(to, &id), Some("hub-a"));
    assert_eq!(
        restored.terminal_core(to, &TerminalId::new("t3").unwrap()),
        Some("hub-b")
    );
    assert_eq!(restored.holder(restored.get(to).unwrap(), &id), Some(to));
}
