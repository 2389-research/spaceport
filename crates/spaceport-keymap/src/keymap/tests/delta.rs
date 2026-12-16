// ABOUTME: Tests `[keybindings]` entries that add to and remove from a command's inherited keys.
// ABOUTME: Keeps a later Herdr `[keys]` change reaching a command the user edited.
use super::*;

fn herdr(text: &str) -> DaemonKeys {
    let table: toml::Table = text.parse().unwrap();
    DaemonKeys::from_table(table.get("keys").and_then(toml::Value::as_table))
}

fn delta(add: &[&str], remove: &[&str]) -> Binding {
    Binding::Delta {
        add: add.iter().map(|key| (*key).to_owned()).collect(),
        remove: remove.iter().map(|key| (*key).to_owned()).collect(),
    }
}

#[test]
fn a_delta_keeps_the_keys_the_command_inherits_and_names_only_the_change() {
    let keys = herdr(
        r#"
        [keys]
        close_tab = "ctrl+shift+w"
        "#,
    );
    let keymap = Keymap::with_overrides(
        &overrides(&[("close_tab", delta(&["alt-w"], &[]))]),
        &PaneKeys::new(),
        &keys,
    )
    .unwrap();
    // The added key leads, and the catalog's and Herdr's keys are still there.
    assert_eq!(
        list(&keymap, Command::CloseTab),
        ["alt-w", default("cmd-shift-w"), "ctrl-shift-w"]
    );
    assert_eq!(
        keymap.inherited(Command::CloseTab).collect::<Vec<_>>(),
        ["ctrl-shift-w"]
    );

    let keymap = Keymap::with_overrides(
        &overrides(&[("close_tab", delta(&[], &["ctrl-shift-w"]))]),
        &PaneKeys::new(),
        &keys,
    )
    .unwrap();
    assert_eq!(list(&keymap, Command::CloseTab), [default("cmd-shift-w")]);
    assert_eq!(keymap.inherited(Command::CloseTab).count(), 0);
}

/// The point of the delta: Herdr's own later change still reaches the command.
#[test]
fn a_later_herdr_key_change_reaches_a_command_a_delta_edited() {
    let edited = overrides(&[("close_tab", delta(&["alt-w"], &[]))]);
    let before = herdr(
        r#"
        [keys]
        close_tab = "ctrl+shift+w"
        "#,
    );
    let after = herdr(
        r#"
        [keys]
        close_tab = "ctrl+alt+w"
        "#,
    );
    let resolve = |keys: &DaemonKeys| {
        let keymap = Keymap::with_overrides(&edited, &PaneKeys::new(), keys).unwrap();
        list(&keymap, Command::CloseTab)
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        resolve(&before),
        ["alt-w", default("cmd-shift-w"), "ctrl-shift-w"]
    );
    assert_eq!(
        resolve(&after),
        ["alt-w", default("cmd-shift-w"), "ctrl-alt-w"]
    );
}

#[test]
fn a_delta_removing_a_catalog_default_drops_only_that_key() {
    let keymap = with(&[("find", delta(&[], &[default("cmd-f")]))]).unwrap();
    assert_eq!(list(&keymap, Command::Find), Vec::<&str>::new());
    // Its whole-replacement sibling still names exactly what it lists.
    let replaced = with(&[("find", one("alt-f"))]).unwrap();
    assert_eq!(list(&replaced, Command::Find), ["alt-f"]);
}

#[test]
fn an_empty_delta_changes_nothing_and_a_bad_one_is_refused() {
    let plain = with(&[]).unwrap();
    assert_eq!(with(&[("find", delta(&[], &[]))]).unwrap(), plain);
    // A removal must name a keystroke the keymap could bind.
    assert!(matches!(
        with(&[("find", delta(&[], &["a"]))]),
        Err(Error::KeystrokeWithoutModifier { .. })
    ));
    // Two commands adding the same key is still a duplicate.
    assert!(matches!(
        with(&[
            ("find", delta(&["alt-j"], &[])),
            ("find_next", delta(&["alt-j"], &[]))
        ]),
        Err(Error::DuplicateKeystroke { .. })
    ));
    // The added keys are the config's, so a pane key cannot take one.
    assert!(matches!(
        Keymap::with_overrides(
            &overrides(&[("find", delta(&["alt-j"], &[]))]),
            &[("alt-j".to_owned(), "text:j".to_owned())]
                .into_iter()
                .collect(),
            &no_keys(),
        ),
        Err(Error::PaneKeyBound { .. })
    ));
}
