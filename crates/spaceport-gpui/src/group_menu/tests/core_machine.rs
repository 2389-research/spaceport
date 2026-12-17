// ABOUTME: Checks a Core group's menu chooses where a new terminal starts.
// ABOUTME: Reads prepared Core machine facts, so no installed runtime is dialed.
use super::*;
use crate::{
    browser::CoreGroupKey, core_terminals::CONNECTED_STATE, i18n::fl,
    sidebar::layout_tests::fixture_core_window,
};
use spaceport_core_client::wire::{Doc, Machine, MachineView};
use uuid::Uuid;

fn machine(name: &str, state: &str) -> MachineView {
    MachineView {
        machine: Machine {
            host: "fixture.invalid".into(),
            id: format!("id-{name}"),
            name: name.into(),
            session: None,
            target: "fixture.invalid".into(),
            temporary: false,
            version: "0.1.18".into(),
            via: false,
        },
        since_ms: None,
        state: state.into(),
        why: None,
    }
}

/// A Core-enabled window whose new tabs are Herdr 2 terminals, on the
/// workspace the fixture's daemon reports.
fn core_window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_core_window(window, cx);
        let mut shown = snapshot(40);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        view.live.snapshot = Some(Arc::new(shown));
        view.config.herdr_2_terminals = true;
        view
    });
    draw(cx);
    (view, cx)
}

/// The machines Core reports, drawn: what the menu's rows read.
fn catalog(cx: &mut VisualTestContext, machines: Vec<MachineView>) {
    cx.update(|_, cx| crate::core_terminals::set_machine_catalog_for_test(cx, Some(machines)));
    draw(cx);
}

/// The rows a new terminal can start from, in the order the menu lists them.
fn targets(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    group: GroupId,
) -> Vec<Action> {
    actions(view, cx, group)
        .into_iter()
        .filter(|action| matches!(action, Action::NewTerminal { .. }))
        .collect()
}

#[gpui::test]
fn a_core_group_lists_this_computer_then_each_machine_core_reports(cx: &mut TestAppContext) {
    let (view, cx) = core_window(cx);
    catalog(
        cx,
        vec![
            machine("lab", CONNECTED_STATE),
            machine("indigo", "disconnected"),
        ],
    );
    let group = groups(&view, cx)[0];
    let targets = targets(&view, cx, group);
    let labels: Vec<String> = targets.iter().map(|action| action.label().into()).collect();
    // Core's catalog lists machines by name, and this computer comes first.
    assert_eq!(
        labels,
        [
            fl!("group-menu-this-computer"),
            "indigo".to_owned(),
            "lab".to_owned()
        ]
    );
    // Only a machine that cannot take a terminal says why, and these are the
    // menu's first run of rows: what a group opens comes before the rest.
    assert_eq!(targets[1].detail(), Some("disconnected".to_owned()));
    assert_eq!(targets[2].detail(), None);
    assert_eq!(targets[0].heading(), Some(fl!("group-menu-new-terminal")));
    assert_eq!(targets[2].section(), targets[0].section());
    let first_other = actions(&view, cx, group)
        .into_iter()
        .find(|action| !matches!(action, Action::NewTerminal { .. }))
        .unwrap_or_else(|| panic!("the menu lists more than its new-terminal rows"));
    assert!(first_other.section() > targets[0].section());
}

#[gpui::test]
fn a_group_whose_new_tabs_use_herdr_offers_no_machine(cx: &mut TestAppContext) {
    let (view, cx) = core_window(cx);
    catalog(cx, vec![machine("lab", CONNECTED_STATE)]);
    view.update(cx, |view, _| view.config.herdr_2_terminals = false);
    let group = groups(&view, cx)[0];
    assert!(targets(&view, cx, group).is_empty());
}

#[gpui::test]
fn a_machine_that_cannot_take_a_terminal_is_refused_from_its_row(cx: &mut TestAppContext) {
    let (view, cx) = core_window(cx);
    catalog(cx, vec![machine("indigo", "disconnected")]);
    let group = groups(&view, cx)[0];
    run(
        &view,
        cx,
        group,
        Action::NewTerminal {
            machine: Some("indigo".into()),
            unavailable: Some("disconnected".into()),
        },
    );
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
            Some(fl!("core-terminals-machine-offline", machine = "indigo").to_string())
        );
    });
}

/// A Core group the window shows with nothing in it yet, so its stand-in is
/// the only place to start a terminal.
fn empty_core_group(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    let group = Uuid::from_u128(71);
    cx.update(|_, cx| {
        crate::core_terminals::set_document_for_test_as(
            cx,
            "hub-a",
            Doc {
                value: serde_json::json!({"schema_version": 1, "workspaces": [
                    {"id": group, "label": "One"}
                ]}),
                version: 3,
            },
        );
        let key = CoreGroupKey::new("hub-a", None, "spaceport", group).unwrap();
        view.update(cx, |view, cx| {
            assert!(
                view.show_core_group(&key, cx),
                "the Core group was unavailable"
            );
            view.settle_tabs();
        });
    });
    cx.simulate_resize(size(px(1600.), px(600.)));
    draw(cx);
    draw(cx);
}

#[gpui::test]
fn the_stand_in_opens_the_menu_where_a_machine_can_be_chosen(cx: &mut TestAppContext) {
    let (view, cx) = core_window(cx);
    empty_core_group(&view, cx);
    catalog(cx, vec![machine("lab", CONNECTED_STATE)]);
    let button = cx
        .debug_bounds("new-core-terminal-machine")
        .unwrap_or_else(|| panic!("a Core group with no terminal offers the machine menu"));
    cx.simulate_click(button.center(), Modifiers::none());
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::Group));
    });
    assert!(cx.debug_bounds("group-menu-NewTerminal-lab").is_some());
}

#[test]
fn a_long_machine_name_keeps_its_row_readable() {
    let action = Action::NewTerminal {
        machine: Some("b".repeat(400)),
        unavailable: None,
    };
    assert_eq!(action.label().chars().count(), 128);
    assert_eq!(action.detail(), None);
    assert_eq!(
        Action::NewTerminal {
            machine: Some("lab".into()),
            unavailable: Some("disconnected".into()),
        }
        .selector(),
        "group-menu-NewTerminal-lab"
    );
}
