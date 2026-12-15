// ABOUTME: Restores rejected Core pane trees from isolated saved files.
// ABOUTME: Checks tab order, terminal ownership, ID reservations and whole-row limits.
use super::*;
use serde_json::{Value, json};
use spaceport_panes::MAX_PANES;
use std::fs;

fn core(id: u64, panes: Value) -> Value {
    json!({
        "id": id,
        "scope": {"kind": "core", "hub_core_id": "hub", "machine_id": "box", "document_name": "doc"},
        "workspace_id": "00000000-0000-0000-0000-000000000047",
        "location": {"kind": "core_terminal", "panes": panes, "name": "Build"},
        "title": "Compiler",
        "origin": "w:p1",
    })
}

fn split(first: Value, second: Value) -> Value {
    json!({"axis": "column", "share": 350, "first": first, "second": second})
}

fn repeated() -> Value {
    split(json!("z"), split(json!("a"), json!("z")))
}

fn load(path: &Path, file: &Value) -> Store {
    let original = format!(" {file}\n");
    fs::write(path, &original).unwrap();
    let store = Store::load(Some(path.to_owned()));
    assert_eq!(fs::read(path).unwrap(), original.as_bytes());
    let backups: Vec<_> = fs::read_dir(path.parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("browser-tabs.json.rejected-")
        })
        .collect();
    assert_eq!(backups.len(), 1);
    assert_eq!(fs::read(backups[0].path()).unwrap(), original.as_bytes());
    store
}

#[test]
fn duplicate_tree_becomes_ordered_mirrors_after_layout_reservations_and_round_trips() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    fs::write(
        folder.path().join("editor-groups.json"),
        r#"{"layouts":[],"next_tab_id":301}"#,
    )
    .unwrap();
    let mirror = |id, panes| {
        let mut tab = core(id, panes);
        tab["location"]["observe"] = json!(true);
        tab
    };
    let before = core(1, json!("z"));
    let after = core(3, json!("other"));
    let file = json!({"tabs": [before, mirror(2, repeated()), after], "next": 90});
    assert!(Store::restored_for_test(&serde_json::to_vec(&file).unwrap()).is_err());
    let mut store = load(&path, &file);
    assert_eq!(
        serde_json::to_value(&store.tabs).unwrap(),
        json!([
            before,
            mirror(2, json!("z")),
            mirror(301, json!("a")),
            after
        ])
    );
    assert!(!store.has_ending());
    let opened = store.open(Scope::endpoint("local"), "w", Some(Location::Devices), None);
    assert_eq!(opened, Some(TabId(302)));
    store.writer.take().unwrap().finish();
    let mut again = Store::load(Some(path));
    again.writer.take().unwrap().finish();
    assert_eq!(again.tabs, store.tabs);
    assert_eq!(again.next, 303);
}

#[test]
fn only_the_tree_over_the_pane_limit_splits_and_bad_rows_still_reserve_ids() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    let full = (1..MAX_PANES).fold(json!("t0"), |tree, i| split(tree, json!(format!("t{i}"))));
    let over = split(full.clone(), json!("last"));
    let mut retired = core(60, repeated());
    retired["place"] = json!("code");
    retired["origin"] = Value::Null;
    let mut bad_workspace = core(61, repeated());
    bad_workspace["workspace_id"] = json!("invalid");
    let malformed = core(70, split(json!("ok"), json!("")));
    let file =
        json!({"tabs": [core(1, full.clone()), core(2, over), retired, bad_workspace, malformed]});
    let mut store = load(&path, &file);
    store.writer.take().unwrap().finish();
    let mut expected = vec![core(1, full), core(2, json!("t0"))];
    expected.extend((1..MAX_PANES).map(|i| core(70 + i as u64, json!(format!("t{i}")))));
    expected.push(core(70 + MAX_PANES as u64, json!("last")));
    assert_eq!(serde_json::to_value(&store.tabs).unwrap(), json!(expected));
    assert_eq!(store.next, 71 + MAX_PANES as u64);
}

#[test]
fn expansions_share_the_saved_counter_but_not_their_terminal_sets() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    let file = json!({"tabs": [core(1, repeated()), core(2, repeated())], "next": 90});
    let mut store = load(&path, &file);
    store.writer.take().unwrap().finish();
    assert_eq!(
        serde_json::to_value(&store.tabs).unwrap(),
        json!([
            core(1, json!("z")),
            core(90, json!("a")),
            core(2, json!("z")),
            core(91, json!("a"))
        ])
    );
    assert_eq!(store.next, 92);
}

#[test]
fn a_single_unique_terminal_needs_no_fresh_id_even_at_exhaustion() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    let same = split(json!("only"), json!("only"));
    let file = json!({"tabs": [core(1, repeated()), core(2, same)], "next": u64::MAX});
    let mut store = load(&path, &file);
    store.writer.take().unwrap().finish();
    assert_eq!(
        serde_json::to_value(&store.tabs).unwrap(),
        json!([core(2, json!("only"))])
    );
    assert!(matches!(
        store.check_new_tab_id(),
        Err(Error::TabIdsExhausted)
    ));
}

#[test]
fn expansion_never_evicts_later_rows_or_partly_consumes_remaining_ids() {
    let mut crowded = vec![core(0, repeated())];
    crowded.extend((1..MAX_TABS as u64).map(|id| core(id, json!(format!("t{id}")))));
    let three = split(repeated(), json!("third"));
    let mut oversized = core(0, repeated());
    oversized["location"]["name"] = json!("n".repeat(MAX_FILE_BYTES as usize / 2));
    for (tabs, next) in [
        (crowded, MAX_TABS as u64),
        (vec![core(0, three), core(1, json!("good"))], u64::MAX - 1),
        (vec![oversized, core(1, json!("good"))], 2),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("browser-tabs.json");
        let mut store = load(&path, &json!({"tabs": tabs, "next": next}));
        store.writer.take().unwrap().finish();
        assert_eq!(store.tabs.len(), tabs.len() - 1);
        assert_eq!(
            serde_json::to_value(&store.tabs).unwrap(),
            json!(&tabs[1..])
        );
        assert_eq!(store.next, next);
    }
}

#[test]
fn an_original_id_collision_preserves_valid_siblings_and_the_first_accepted_tree() {
    let good = core(1, json!("good"));
    let collision = core(1, repeated());
    for tabs in [json!([collision, good]), json!([good, collision])] {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("browser-tabs.json");
        let mut store = load(&path, &json!({"tabs": tabs, "next": 90}));
        store.writer.take().unwrap().finish();
        assert_eq!(serde_json::to_value(&store.tabs).unwrap(), json!([good]));
        assert_eq!(store.next, 90);
    }

    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    let second = core(1, split(repeated(), json!("other")));
    let mut store = load(&path, &json!({"tabs": [collision, second], "next": 90}));
    store.writer.take().unwrap().finish();
    assert_eq!(
        serde_json::to_value(&store.tabs).unwrap(),
        json!([core(1, json!("z")), core(90, json!("a"))])
    );
    assert_eq!(store.next, 91);
}

#[test]
fn unsafe_layout_blocks_expansion_without_hiding_valid_siblings() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    fs::write(folder.path().join("editor-groups.json"), b"{").unwrap();
    let good = core(2, json!("good"));
    let store = load(&path, &json!({"tabs": [core(1, repeated()), good]}));
    assert_eq!(serde_json::to_value(&store.tabs).unwrap(), json!([good]));
    assert!(matches!(
        store.check_new_tab_id(),
        Err(Error::RestorationBlocked)
    ));
    assert!(store.writer.is_none());
}
