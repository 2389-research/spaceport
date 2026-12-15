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
fn a_repeated_saved_id_restores_nothing_and_stays_reserved() {
    // A row whose own tree was refused still makes a second claim on its ID,
    // so neither row restores, whichever order the file lists them in.
    let good = core(1, json!("good"));
    let collision = core(1, repeated());
    for tabs in [json!([collision, good]), json!([good, collision])] {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("browser-tabs.json");
        let mut store = load(&path, &json!({"tabs": tabs, "next": 90}));
        store.writer.take().unwrap().finish();
        assert_eq!(serde_json::to_value(&store.tabs).unwrap(), json!([]));
        assert_eq!(store.next, 90);
    }

    // Two refused trees on one ID leave no tree to expand either.
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    let second = core(1, split(repeated(), json!("other")));
    let mut store = load(&path, &json!({"tabs": [collision, second], "next": 90}));
    store.writer.take().unwrap().finish();
    assert_eq!(serde_json::to_value(&store.tabs).unwrap(), json!([]));
    assert_eq!(store.next, 90);

    // A sibling with an ID of its own keeps it, and the repeated one is never
    // handed to a new tab.
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    let sibling = core(2, json!("kept"));
    let mut store = load(
        &path,
        &json!({"tabs": [collision, good, sibling], "next": 90}),
    );
    assert_eq!(serde_json::to_value(&store.tabs).unwrap(), json!([sibling]));
    assert_eq!(open_devices(&mut store), Some(TabId(90)));
    store.writer.take().unwrap().finish();

    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    let mut store = load(&path, &json!({"tabs": [collision, good]}));
    assert_eq!(open_devices(&mut store), Some(TabId(2)));
    store.writer.take().unwrap().finish();
}

fn open_devices(store: &mut Store) -> Option<TabId> {
    store.open(
        Scope::endpoint("local\"\\"),
        "w",
        Some(Location::Devices),
        None,
    )
}

/// Size the *expanded* snapshot, including the next counter growing from 9 to
/// 10, escaped scope bytes and the writer's newline. The input stays half-size.
fn near_limit(path: &Path, after_open: u64) -> Store {
    let mut probe = Store {
        next: 9,
        ..Store::default()
    };
    open_devices(&mut probe).unwrap();
    let mut good = core(2, json!("good"));
    let projected = json!({
        "tabs": [core(1, json!("z")), core(8, json!("a")), good, probe.tabs[0]],
        "next": 10,
    });
    let padding = after_open as usize - serde_json::to_vec(&projected).unwrap().len() - 1;
    let mut broken = core(1, repeated());
    broken["location"]["name"] = json!(format!("Build{}", "n".repeat(padding / 2)));
    if padding % 2 == 1 {
        good["title"] = json!("Compiler!");
    }
    let store = load(path, &json!({"tabs": [broken, good], "next": 8}));
    assert_eq!(store.next, 9);
    assert_eq!(store.tabs.len(), 3);
    store
}

#[test]
fn an_open_one_byte_over_the_limit_preserves_the_recovered_tabs_and_next_id() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    let mut store = near_limit(&path, MAX_FILE_BYTES + 1);
    let opened = open_devices(&mut store);
    store.writer.take().unwrap().finish();
    assert_eq!(opened, None);
    assert_eq!(store.next, 9);
    assert_eq!(store.tabs.len(), 3);
    let mut again = Store::load(Some(path));
    again.writer.take().unwrap().finish();
    assert_eq!(again.tabs, store.tabs);
    assert_eq!(again.next, 9);
}

#[test]
fn an_oversized_edit_keeps_the_last_readable_snapshot_until_a_shrinking_edit() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    let mut store = near_limit(&path, MAX_FILE_BYTES);
    let id = open_devices(&mut store).unwrap();
    assert_eq!(id, TabId(9));
    assert!(store.visited(id, None, Some("Devices!")));
    store.writer.take().unwrap().finish();
    assert_eq!(store.get(id).unwrap().title, "Devices!");
    let readable = fs::read(&path).unwrap();
    assert_eq!(readable.len() as u64, MAX_FILE_BYTES);
    assert_eq!(readable.last(), Some(&b'\n'));
    let mut again = Store::load(Some(path.clone()));
    assert_eq!(again.get(id).unwrap().title, "Devices");
    assert_eq!(again.next, 10);
    assert!(again.visited(id, None, Some("Another oversized title")));
    assert!(again.visited(id, None, Some("Short")));
    again.writer.take().unwrap().finish();
    let mut shrunk = Store::load(Some(path));
    shrunk.writer.take().unwrap().finish();
    assert_eq!(shrunk.get(id).unwrap().title, "Short");
    assert_eq!(shrunk.tabs.len(), 4);
}

#[test]
fn byte_counts_follow_recovered_tabs_through_reordering_edits_and_removal() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    let mut store = load(
        &path,
        &json!({"tabs": [core(1, repeated()), core(2, json!("good"))]}),
    );
    let devices = open_devices(&mut store).unwrap();
    assert!(store.move_tab(devices, Beside::Before(TabId(1))));
    check_bytes(&store);
    assert!(!store.move_tab(devices, Beside::After(TabId(999))));
    check_bytes(&store);
    assert_eq!(store.named(TabId(1), Some("build \"test\"")), Some(true));
    check_bytes(&store);
    store
        .edit_panes(TabId(1), |panes| {
            let at = panes.first().clone();
            panes
                .split(&at, Axis::Row, TerminalId::new("new").unwrap())
                .unwrap();
        })
        .unwrap();
    check_bytes(&store);
    let removed = store.detach(TabId(1)).unwrap();
    check_bytes(&store);
    assert!(store.forget_workspaces(&removed.scope, &[removed.workspace_id]));
    check_bytes(&store);
    store.writer.take().unwrap().finish();
}

/// Each cached length is what this build writes for that tab, plus its separator.
fn check_bytes(store: &Store) {
    let actual = store
        .tabs()
        .map(|tab| serde_json::to_vec(tab).unwrap().len() as u64 + 1)
        .collect::<Vec<_>>();
    assert_eq!(store.tab_bytes, actual);
}

#[test]
fn byte_counts_follow_a_pane_move_a_split_and_a_close() {
    let mut store = Store::default();
    let scope = Scope::endpoint("local");
    let t1 = TerminalId::new("t1").unwrap();
    let t3 = TerminalId::new("t3").unwrap();
    let from = store
        .open_spawned(scope.clone(), "w", &t1, "hub-a")
        .unwrap();
    let to = store.open_spawned(scope, "w", &t3, "hub-b").unwrap();
    store
        .split_terminal(
            from,
            &t1,
            Axis::Row,
            &TerminalId::new("t2").unwrap(),
            Some("hub-a"),
        )
        .unwrap()
        .unwrap();
    check_bytes(&store);
    // Both trees change, so both counted lengths must follow them.
    assert!(store.move_terminal(from, &t1, to));
    check_bytes(&store);
    assert_eq!(store.terminal_core(to, &t1), Some("hub-a"));
    store
        .split_terminal(
            to,
            &t3,
            Axis::Row,
            &TerminalId::new("t4").unwrap(),
            Some("hub-b"),
        )
        .unwrap()
        .unwrap();
    check_bytes(&store);
    store.close(to).unwrap();
    check_bytes(&store);
    assert_eq!(store.tabs().count(), 1);
}

/// Restores a snapshot this build reads whole, so nothing is backed up.
fn start(path: &Path, file: &Value) -> Store {
    let mut bytes = serde_json::to_vec(file).unwrap();
    bytes.push(b'\n');
    fs::write(path, bytes).unwrap();
    Store::load(Some(path.to_owned()))
}

/// One saved legacy driver with the Core proof that ran its only pane.
fn driver_file() -> Value {
    let mut probe = Store::default();
    probe
        .open_spawned(
            Scope::endpoint("local"),
            "w",
            &TerminalId::new("t1").unwrap(),
            "hub-a",
        )
        .unwrap();
    let mut file = serde_json::to_value(probe.saved()).unwrap();
    file["tabs"][0]["location"]["name"] = json!("Build");
    file
}

fn encoded(value: &Value) -> u64 {
    serde_json::to_vec(value).unwrap().len() as u64
}

/// Grows the driver's saved name by exactly `pad` bytes: plain `n`, unescaped.
fn padded(mut file: Value, pad: u64) -> Value {
    file["tabs"][0]["location"]["name"] = json!(format!("Build{}", "n".repeat(pad as usize)));
    file
}

fn restored_globally(path: &Path, file: Value) -> Store {
    let store = start(path, &file);
    assert_eq!(store.tabs.len(), 1);
    assert_eq!(store.legacy_owners.len(), 1);
    store
}

#[test]
fn the_snapshot_budget_counts_the_restored_ownership_proof() {
    let mut devices_probe = Store::default();
    let opened = open_devices(&mut devices_probe).unwrap();
    let devices = serde_json::to_value(devices_probe.get(opened).unwrap()).unwrap();
    let file = driver_file();
    let owners = file["legacy_owners"].clone();
    let after_open = |file: &Value| {
        json!({
            "tabs": [file["tabs"][0].clone(), devices.clone()],
            "next": 2,
            "legacy_owners": owners.clone(),
        })
    };
    let base = encoded(&after_open(&file));
    for (over, expected) in [(1, None), (0, Some(TabId(1)))] {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("browser-tabs.json");
        let pad = MAX_FILE_BYTES + over - base - 1;
        let mut store = restored_globally(&path, padded(file.clone(), pad));
        let readable = fs::read(&path).unwrap();
        assert_eq!(open_devices(&mut store), expected, "over by {over} bytes");
        store.writer.take().unwrap().finish();
        if over == 0 {
            assert_eq!(store.next, 2);
            assert_eq!(fs::read(&path).unwrap().len() as u64, MAX_FILE_BYTES);
        } else {
            assert_eq!(store.next, 1);
            assert_eq!(fs::read(&path).unwrap(), readable);
        }
    }
}

#[test]
fn an_edit_over_the_limit_keeps_the_last_readable_snapshot_with_its_proof() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("browser-tabs.json");
    let file = driver_file();
    let pad = MAX_FILE_BYTES - encoded(&file) - 1;
    let mut store = restored_globally(&path, padded(file, pad));
    let readable = fs::read(&path).unwrap();
    assert_eq!(readable.len() as u64, MAX_FILE_BYTES);
    let id = store.tabs().next().unwrap().id;
    let title = store.get(id).unwrap().title.clone();
    assert!(store.visited(id, None, Some(&format!("{title}!"))));
    store.writer.take().unwrap().finish();
    assert_eq!(
        fs::read(&path).unwrap(),
        readable,
        "one more byte no longer fits beside the proof"
    );
    let mut again = Store::load(Some(path.clone()));
    assert!(again.visited(id, None, Some("T")));
    again.writer.take().unwrap().finish();
    assert_eq!(fs::read(&path).unwrap().len() as u64 + 7, MAX_FILE_BYTES);
    let mut shrunk = Store::load(Some(path));
    shrunk.writer.take().unwrap().finish();
    assert_eq!(shrunk.get(id).unwrap().title, "T");
    assert_eq!(shrunk.legacy_owners.len(), 1);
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
