// ABOUTME: Exercises Core ownership and retries for explicitly closed tabs.
// ABOUTME: Uses an injected clock and one completion signal per attempt.
use super::*;
use std::time::{Duration, Instant};

fn group(core: &str) -> CoreGroupKey {
    CoreGroupKey::new(core, None, "spaceport", Uuid::from_u128(71)).unwrap()
}

#[test]
fn unproven_or_machine_scoped_ownership_never_authorizes_an_ending() {
    let mut store = Store::default();
    let machine =
        CoreGroupKey::new("hub-a", Some("elsewhere"), "spaceport", Uuid::from_u128(71)).unwrap();
    let remote = store.open_core(&machine, terminal("t1")).unwrap();
    let legacy = store
        .open(Scope::endpoint("hub-a"), "w", terminal("t2"), None)
        .unwrap();
    let qualified = store
        .open_core(&group("hub-a"), terminal("host/t3"))
        .unwrap();
    let mut restored =
        Store::restored_for_test(&serde_json::to_vec(&store.saved()).unwrap()).unwrap();
    for tab in [remote, legacy, qualified] {
        restored.close(tab).unwrap();
        assert!(!restored.has_ending());
    }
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
    b_done.send(()).unwrap();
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
    done.send(()).unwrap();
    store.poll_endings(now);
    assert!(!store.has_ending());
}

#[test]
fn all_windows_share_a_bounded_number_of_attempts() {
    let mut store = Store::default();
    let now = Instant::now();
    let mut attempts = Vec::new();
    for i in 0..crate::store::ending::MAX_IN_FLIGHT {
        close(&mut store, "hub-a", &format!("t{i}"));
        attempts.push(store.claim_ending("hub-a", now).unwrap());
    }
    close(&mut store, "hub-b", "t1");
    assert!(store.claim_ending("hub-b", now).is_none());
    attempts.pop().unwrap().1.send(()).unwrap();
    store.poll_endings(now);
    assert!(store.claim_ending("hub-b", now).is_some());
}

#[test]
fn legacy_proof_is_specific_to_a_saved_tab_and_pane_and_expires_on_removal() {
    let mut store = Store::default();
    let mut open = |core: &str| {
        let tab = store
            .open(Scope::endpoint("local"), "w", terminal("t1"), None)
            .unwrap();
        store.record_terminal_core(tab, &TerminalId::new("t1").unwrap(), core);
        tab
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
                .split(
                    &t1,
                    spaceport_panes::Axis::Row,
                    TerminalId::new("t2").unwrap(),
                )
                .unwrap();
            assert!(panes.remove(&t1));
        })
        .unwrap();
    restored
        .edit_panes(b, |panes| {
            panes.split(
                &TerminalId::new("t2").unwrap(),
                spaceport_panes::Axis::Row,
                t1,
            )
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
