// ABOUTME: Draws the roster list and reads the rows GPUI builds for a person.
// ABOUTME: Pins exact selections, stable rows, refused keys, long names and each stated state.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::{
    briefing::{
        list::{Link, List},
        roster_list::{RosterList, RosterLook, hover_fill},
    },
    config::{Config, Theme},
    i18n::fl,
};
use gpui::{
    Bounds, ClickEvent, Context, KeyDownEvent, Keystroke, Modifiers, Pixels, PlatformInput, Render,
    TestAppContext, VisualTestContext, Window, div, prelude::*, px, size,
};

/// The time these tests ask their ages at: one and a half minutes after the
/// reading every fixture takes, so no age here is a reading of a real clock.
const DRAWN_AT_MS: u64 = OBSERVED_MS + 90_000;

/// What the drawn list reports, as the caller that owns the action records it.
struct Harness {
    chosen: Vec<Key>,
    /// The modifiers of every click the layer above the rows saw, where the
    /// command that owns a chord reads them.
    chords: Vec<Modifiers>,
    link: Link,
    names: fn(&Key) -> String,
    now_ms: u64,
    roster: Roster,
    roster_list: RosterList,
    selection: Option<Selection>,
}

impl Harness {
    /// A harness drawing `roster`'s list at [`DRAWN_AT_MS`], naming each row
    /// with [`name`].
    fn new(roster: Roster) -> Self {
        Self {
            chosen: Vec::new(),
            chords: Vec::new(),
            link: Link::Current,
            names: name,
            now_ms: DRAWN_AT_MS,
            roster,
            roster_list: RosterList::default(),
            selection: None,
        }
    }
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = List::prepare(
            &self.roster,
            self.selection.as_ref(),
            self.link,
            self.now_ms,
        );
        let theme = Theme::default();
        let ui = Config::default().ui;
        let look = RosterLook {
            theme: &theme,
            ui: &ui,
        };
        div()
            .id("briefing-roster-test-chord-layer")
            .size_full()
            .on_click(cx.listener(|harness, event: &ClickEvent, _, _| {
                let modifiers = event.modifiers();
                if modifiers != Modifiers::default() {
                    harness.chords.push(modifiers);
                }
            }))
            .child(self.roster_list.render(
                &list,
                &look,
                self.names,
                |harness: &mut Harness, selection, _: &mut Window, _: &mut Context<Harness>| {
                    harness.chosen.push(selection.key().clone());
                },
                cx,
            ))
    }
}

/// One reading listing the two sessions most of these tests draw, in the
/// daemon's order.
fn two_agents() -> Roster {
    published(
        &local(),
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Blocked, 11),
            ],
        ),
    )
}

/// The name the caller shows for a session, from its own columns rather than
/// from the key's pane id.
fn name(key: &Key) -> String {
    let Some(Place::Herdr { pane, .. }) = key.location().place() else {
        panic!("every row of these fixtures names a Herdr 1 pane");
    };
    match pane.as_str() {
        "w1:p1" => "Mira".to_owned(),
        "w1:p2" => "Sol".to_owned(),
        "w1:p3" => "Ellis".to_owned(),
        other => panic!("no name for {other}"),
    }
}

/// A caller with no name for any session, as a partial snapshot leaves it.
fn no_name(_: &Key) -> String {
    String::new()
}

/// The enter and space a row uses, and other presses and chords it refuses.
fn row_key(source: &'static str, is_held: bool) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke::parse(source)
            .unwrap_or_else(|error| panic!("{source} is a keystroke: {error}")),
        is_held,
        prefer_character_input: false,
    }
}

/// A press of one of a row's own keys on the focused row, as the platform
/// delivers it, answering what the window did with it.
fn press(cx: &mut VisualTestContext, event: KeyDownEvent) -> gpui::DispatchEventResult {
    cx.update(|window, cx| window.dispatch_event(PlatformInput::KeyDown(event), cx))
}

#[gpui::test]
fn a_rows_click_and_its_keys_hand_the_caller_that_exact_session(cx: &mut TestAppContext) {
    let roster = two_agents();
    let first_key = key_of(&roster, "w1:p1");
    let second_key = key_of(&roster, "w1:p2");
    let (view, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(360.)));
    cx.update(|window, _| window.activate_window());
    draw(cx);
    draw(cx);

    let first = cx
        .debug_bounds("briefing-roster-row-0")
        .unwrap_or_else(|| panic!("the first row is drawn"));
    let second = cx
        .debug_bounds("briefing-roster-row-1")
        .unwrap_or_else(|| panic!("the second row is drawn"));
    assert!(
        first.center().y < second.center().y,
        "the rows keep the daemon's order"
    );

    // The rows are tab stops in the daemon's order, and Enter or Space uses
    // the row the keyboard is on, as the chrome uses any focused control.
    cx.update(|window, cx| {
        window.blur(cx);
        window.focus_next(cx);
    });
    draw(cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|window, cx| window.focus_next(cx));
    draw(cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    // A click anywhere on a row is the same act.
    cx.simulate_click(first.center(), Default::default());
    cx.run_until_parked();
    cx.simulate_click(second.center(), Default::default());
    cx.run_until_parked();

    assert_eq!(
        view.read_with(cx, |harness, _| harness.chosen.clone()),
        [first_key.clone(), second_key.clone(), first_key, second_key],
        "every click and key press reports the row's own session"
    );
}

#[gpui::test]
fn a_reordered_reading_draws_each_session_under_the_row_it_was_given(cx: &mut TestAppContext) {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Blocked, 11),
            ],
        ),
    );
    let first_key = key_of(&roster, "w1:p1");
    let second_key = key_of(&roster, "w1:p2");
    let (view, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(360.)));
    cx.update(|window, _| window.activate_window());
    draw(cx);
    draw(cx);
    let first = cx
        .debug_bounds("briefing-roster-row-0")
        .unwrap_or_else(|| panic!("the first row is drawn"));
    let second = cx
        .debug_bounds("briefing-roster-row-1")
        .unwrap_or_else(|| panic!("the second row is drawn"));
    assert!(
        first.top() < second.top(),
        "the daemon's order is the drawn order"
    );

    // A newer reading lists the same two sessions the other way round. The row
    // a session was given keeps its id, so the session that was second is now
    // drawn first under its own id, and the one that moved keeps its own.
    view.update(cx, |harness, cx| {
        read(
            &mut harness.roster,
            &target,
            3,
            &listing(
                "boot-v1",
                8,
                &[
                    ("w1:p2", AgentStatus::Idle, 12),
                    ("w1:p1", AgentStatus::Working, 13),
                ],
            ),
        );
        cx.notify();
    });
    draw(cx);

    let top = cx
        .debug_bounds("briefing-roster-row-1")
        .unwrap_or_else(|| panic!("the session that moved kept its own row"));
    let bottom = cx
        .debug_bounds("briefing-roster-row-0")
        .unwrap_or_else(|| panic!("the session that moved kept its own row"));
    assert!(
        top.top() < bottom.top(),
        "the rows follow the daemon's order, not their element ids"
    );
    assert!(
        cx.debug_bounds("briefing-roster-row-2").is_none(),
        "a reading that renames no session allocates no new row"
    );
    assert_ne!(first_key, second_key, "the two rows are two sessions");
    cx.simulate_click(top.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |harness, _| harness.chosen.clone()),
        [second_key],
        "the row acts on the session that holds it now"
    );
}

#[gpui::test]
fn a_pane_id_reused_by_another_boot_is_another_row_and_another_selection(cx: &mut TestAppContext) {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let before = key_of(&roster, "w1:p1");
    let (view, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(240.)));
    cx.update(|window, _| window.activate_window());
    draw(cx);
    draw(cx);

    // The daemon restarted: the same pane id now names a session of another
    // boot, so the row is not the row it was.
    view.update(cx, |harness, cx| {
        read(
            &mut harness.roster,
            &target,
            3,
            &listing("boot-v2", 1, &[("w1:p1", AgentStatus::Idle, 1)]),
        );
        cx.notify();
    });
    draw(cx);

    assert!(cx.debug_bounds("briefing-roster-row-0").is_none());
    let row = cx
        .debug_bounds("briefing-roster-row-1")
        .unwrap_or_else(|| panic!("the restarted daemon's row is drawn"));
    cx.simulate_click(row.center(), Default::default());
    cx.run_until_parked();
    let after = view.read_with(cx, |harness, _| key_of(&harness.roster, "w1:p1"));
    assert_ne!(
        before, after,
        "a pane id reused by another boot names another session"
    );
    assert_eq!(
        view.read_with(cx, |harness, _| harness.chosen.clone()),
        [after]
    );
}

#[gpui::test]
fn the_drawn_tree_names_each_row_and_never_reads_out_its_key(cx: &mut TestAppContext) {
    let roster = two_agents();
    let selection = Selection::new(key_of(&roster, "w1:p2"));
    let (_harness, cx) = cx.add_window_view(|_, _| {
        let mut harness = Harness::new(roster);
        // The connection stopped refreshing, and Sol's row is the person's.
        harness.link = Link::Retained;
        harness.selection = Some(selection);
        harness
    });
    cx.simulate_resize(size(px(420.), px(360.)));
    cx.simulate_accessibility_activation();
    draw(cx);

    let tree = drawn_tree(cx);
    let mira = named(
        &tree,
        &spoken("Mira", &fl!("briefing-attention-working"), 90_000),
    );
    assert_eq!(mira["aria"]["role"], "ListItem");
    assert_ne!(
        mira["aria"]["selected"].as_bool(),
        Some(true),
        "Mira is not the session the person chose"
    );
    let sol = named(
        &tree,
        &spoken("Sol", &fl!("briefing-attention-waiting"), 90_000),
    );
    assert_eq!(sol["aria"]["role"], "ListItem");
    assert_eq!(
        sol["aria"]["selected"].as_bool(),
        Some(true),
        "the chosen session's row is the selected one"
    );
    assert_eq!(
        nodes(&tree)
            .filter(|node| node["aria"]["role"] == "ListItem")
            .count(),
        2,
        "two sessions are two rows"
    );
    // The link's state is stated beside the rows it stopped refreshing, and the
    // list names itself.
    named(&tree, &fl!("briefing-retained"));
    named(&tree, &fl!("briefing-list-label"));
    // A key is an address, not a name: no row reads out any part of one.
    for node in nodes(&tree) {
        let Some(label) = node["aria"]["label"].as_str() else {
            continue;
        };
        for key in ["w1:p1", "w1:p2", "boot-v1"] {
            assert!(!label.contains(key), "{label} reads out {key}");
        }
    }
}

#[test]
fn a_hovered_row_keeps_the_wash_that_marks_it_selected() {
    let theme = Theme::default();

    assert_eq!(
        hover_fill(&theme, true),
        theme.primary_wash(),
        "the pointer on the chosen row leaves its selected wash in place"
    );
    assert_eq!(
        hover_fill(&theme, false),
        theme.active,
        "any other row answers the pointer with the hover fill"
    );
    assert_ne!(
        theme.primary_wash(),
        theme.active,
        "a hover and a selection are two fills, so the choice shows"
    );
}

#[gpui::test]
fn a_held_or_modified_key_never_uses_the_focused_row(cx: &mut TestAppContext) {
    let roster = two_agents();
    let first_key = key_of(&roster, "w1:p1");
    let (view, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(360.)));
    cx.update(|window, _| window.activate_window());
    draw(cx);
    draw(cx);
    cx.update(|window, cx| {
        window.blur(cx);
        window.focus_next(cx);
    });
    draw(cx);

    // A held key is the platform repeating a press the person is still on. It
    // belongs to the row, so nothing above the rows sees it, but it selects
    // nothing while the press it repeats has already been answered.
    for event in [row_key("enter", true), row_key("space", true)] {
        let result = press(cx, event);
        assert!(
            !result.propagate,
            "a repeated press is still the focused row's key"
        );
        assert!(
            view.read_with(cx, |harness, _| harness.chosen.is_empty()),
            "a repeated press selects nothing"
        );
    }
    // A chord is another command's key, so the row neither uses the session nor
    // takes that command's key or the platform's default away from it.
    for event in [row_key("shift-enter", false), row_key("alt-space", false)] {
        let result = press(cx, event);
        assert!(
            view.read_with(cx, |harness, _| harness.chosen.is_empty()),
            "a modified key never uses the row"
        );
        assert!(
            result.propagate,
            "a chord still reaches the command it belongs to"
        );
        assert!(
            !result.default_prevented,
            "a chord keeps the platform default it was pressed for"
        );
    }
    // The same row, on a fresh plain press of either of its keys, is used, and
    // the platform's default for that key is prevented.
    let result = press(cx, row_key("enter", false));
    assert!(
        result.default_prevented,
        "a row that uses Enter prevents the platform default"
    );
    assert!(!result.propagate, "a used row consumes the key");
    let result = press(cx, row_key("space", false));
    assert!(
        result.default_prevented,
        "a row that uses Space prevents the platform default"
    );
    assert_eq!(
        view.read_with(cx, |harness, _| harness.chosen.clone()),
        [first_key.clone(), first_key],
        "both fresh presses select the same row until focus moves"
    );
}

#[gpui::test]
fn a_click_carrying_a_chord_uses_no_row_and_still_reaches_its_command(cx: &mut TestAppContext) {
    let roster = two_agents();
    let first_key = key_of(&roster, "w1:p1");
    let (view, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(360.)));
    cx.update(|window, _| window.activate_window());
    draw(cx);
    draw(cx);
    let first = cx
        .debug_bounds("briefing-roster-row-0")
        .unwrap_or_else(|| panic!("the first row is drawn"));

    // A click carrying a chord is another command's click, as a modified key is
    // another command's key: the row uses no session for it, and every one of
    // them still reaches the layer above the rows that owns such a command.
    let chords = [
        Modifiers {
            control: true,
            ..Modifiers::default()
        },
        Modifiers {
            shift: true,
            ..Modifiers::default()
        },
    ];
    for chord in chords {
        cx.simulate_click(first.center(), chord);
        cx.run_until_parked();
    }
    assert!(
        view.read_with(cx, |harness, _| harness.chosen.clone())
            .is_empty(),
        "a click carrying a chord never uses the row"
    );
    assert_eq!(
        view.read_with(cx, |harness, _| harness.chords.clone()),
        chords,
        "each chord click still reaches the command it belongs to"
    );

    // The same row, on a click with nothing held, is the row's own act.
    cx.simulate_click(first.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |harness, _| harness.chosen.clone()),
        [first_key],
        "a plain click uses the row it is on"
    );
    assert_eq!(
        view.read_with(cx, |harness, _| harness.chords.len()),
        chords.len(),
        "a plain click is no command's chord"
    );
}

#[gpui::test]
fn a_reading_that_could_not_place_its_listings_prunes_every_row(cx: &mut TestAppContext) {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Blocked, 11),
            ],
        ),
    );
    let first_key = key_of(&roster, "w1:p1");
    let (view, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(240.)));
    cx.update(|window, _| window.activate_window());
    draw(cx);
    draw(cx);
    assert!(cx.debug_bounds("briefing-roster-row-0").is_some());
    assert!(cx.debug_bounds("briefing-roster-row-1").is_some());

    // A newer reading lists one pane twice, so it names no session. The rows go
    // with it instead of being kept for sessions no entry draws.
    view.update(cx, |harness, cx| {
        read(
            &mut harness.roster,
            &target,
            3,
            &listing(
                "boot-v1",
                8,
                &[
                    ("w1:p1", AgentStatus::Working, 4),
                    ("w1:p1", AgentStatus::Blocked, 11),
                ],
            ),
        );
        cx.notify();
    });
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-roster-ambiguous").is_some(),
        "the reading that placed nothing is stated"
    );
    assert!(
        cx.debug_bounds("briefing-roster-row-0").is_none()
            && cx.debug_bounds("briefing-roster-row-1").is_none(),
        "no row outlives the reading that stopped naming its session"
    );

    // The next reading names both sessions again, and they are drawn as fresh
    // rows rather than under the ids the ambiguous reading pruned.
    view.update(cx, |harness, cx| {
        read(
            &mut harness.roster,
            &target,
            3,
            &listing(
                "boot-v1",
                9,
                &[
                    ("w1:p1", AgentStatus::Working, 4),
                    ("w1:p2", AgentStatus::Blocked, 11),
                ],
            ),
        );
        cx.notify();
    });
    draw(cx);
    let first = cx
        .debug_bounds("briefing-roster-row-2")
        .unwrap_or_else(|| panic!("the returned session is drawn as a fresh row"));
    assert!(cx.debug_bounds("briefing-roster-row-3").is_some());
    assert!(
        cx.debug_bounds("briefing-roster-row-0").is_none(),
        "the pruned id is not reused as if the session had kept it"
    );
    cx.simulate_click(first.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |harness, _| harness.chosen.clone()),
        [first_key],
        "the fresh row acts on the session the reading names there"
    );
}

#[gpui::test]
fn a_session_the_caller_cannot_name_is_never_announced_by_its_pane(cx: &mut TestAppContext) {
    let roster = published(
        &local(),
        &listing("boot-v1", 7, &[("w1:p9", AgentStatus::Idle, 3)]),
    );
    let (_harness, cx) = cx.add_window_view(|_, _| {
        let mut harness = Harness::new(roster);
        harness.names = no_name;
        harness
    });
    cx.simulate_resize(size(px(420.), px(240.)));
    cx.simulate_accessibility_activation();
    draw(cx);

    let tree = drawn_tree(cx);
    named(
        &tree,
        &spoken(
            &fl!("briefing-row-unnamed"),
            &fl!("briefing-attention-idle"),
            90_000,
        ),
    );
    for node in nodes(&tree) {
        let Some(label) = node["aria"]["label"].as_str() else {
            continue;
        };
        assert!(!label.contains("w1:p9"), "{label} reads out the pane id");
    }
}

#[gpui::test]
fn a_connection_without_a_reading_claims_no_row_and_no_empty_list(cx: &mut TestAppContext) {
    let (_harness, cx) = cx.add_window_view(|_, _| Harness::new(attached(&local(), 3)));
    cx.simulate_resize(size(px(420.), px(240.)));
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-roster-unread").is_some(),
        "no reading yet is stated"
    );
    assert!(
        cx.debug_bounds("briefing-roster-empty").is_none(),
        "no reading is not a device that listed no agent"
    );
    assert!(
        cx.debug_bounds("briefing-roster-list").is_none(),
        "no list is claimed for a connection that published nothing"
    );
    assert!(
        cx.debug_bounds("briefing-roster-row-0").is_none(),
        "no row is claimed for any session"
    );
}

#[gpui::test]
fn a_device_that_listed_no_agent_says_so(cx: &mut TestAppContext) {
    let roster = published(&local(), &listing("boot-v1", 7, &[]));
    let (_harness, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(240.)));
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-roster-empty").is_some(),
        "a device with no agent is stated"
    );
    assert!(
        cx.debug_bounds("briefing-roster-unread").is_none(),
        "a reading that arrived is not an unread connection"
    );
    assert!(
        cx.debug_bounds("briefing-roster-list").is_none(),
        "an empty device holds no rows to list"
    );
}

#[gpui::test]
fn an_empty_list_of_this_machine_names_it_and_no_host(cx: &mut TestAppContext) {
    let roster = published(&local(), &listing("boot-v1", 7, &[]));
    let (_harness, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(240.)));
    cx.simulate_accessibility_activation();
    draw(cx);

    let tree = drawn_tree(cx);
    // The one empty state drawn is this machine's own words, and a reading from
    // this machine has no host to name.
    let stated = named(&tree, &fl!("briefing-list-empty-this-machine"));
    let label = stated["aria"]["label"]
        .as_str()
        .unwrap_or_else(|| panic!("the empty state is announced"));
    for host in ["@", "ssh ", ".example", ".ts.net"] {
        assert!(
            !label.contains(host),
            "{label} names a host for this machine's own reading"
        );
    }
}

#[gpui::test]
fn an_empty_list_of_another_machine_names_that_host(cx: &mut TestAppContext) {
    // The saved target carries a login and a port; the machine it names is the
    // host, so neither reaches the words a person reads.
    let studio = ssh("dev@studio.example:2222");
    let roster = published(&studio, &listing("boot-v2", 1, &[]));
    let (_harness, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(240.)));
    cx.simulate_accessibility_activation();
    draw(cx);

    let tree = drawn_tree(cx);
    let stated = fl!("briefing-list-empty-other", host = "studio.example");
    let label = named(&tree, &stated)["aria"]["label"]
        .as_str()
        .unwrap_or_else(|| panic!("the empty state is announced"));
    assert!(
        !label.contains("dev@") && !label.contains("2222"),
        "{label} reads out the login or the port rather than the machine"
    );
    assert!(
        plain(label) != plain(&fl!("briefing-list-empty-this-machine")),
        "another machine's reading never claims this machine"
    );
}

#[test]
fn neither_empty_state_promises_an_install() {
    // The person is given a next step they take in a terminal, because this app
    // installs and starts nothing: an agent appears once its daemon reports one.
    for state in [
        fl!("briefing-list-empty-this-machine"),
        fl!("briefing-list-empty-other", host = "studio.example"),
    ] {
        let said = state.to_lowercase();
        for promise in ["install", "set up", "we will", "download"] {
            assert!(
                !said.contains(promise),
                "{state} promises {promise}, which this app never does"
            );
        }
    }
}

#[gpui::test]
fn a_listing_the_reading_could_not_attribute_is_stated_not_drawn(cx: &mut TestAppContext) {
    // Two entries name one pane, so the reading omits both and the list says so
    // rather than drawing one of two readings as if the daemon listed one.
    let roster = published(
        &local(),
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p1", AgentStatus::Blocked, 11),
            ],
        ),
    );
    let (_harness, cx) = cx.add_window_view(|_, _| Harness::new(roster));
    cx.simulate_resize(size(px(420.), px(240.)));
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-roster-ambiguous").is_some(),
        "the duplicate listing is stated"
    );
    assert!(
        cx.debug_bounds("briefing-roster-empty").is_none(),
        "a duplicate listing is not a device with no agent"
    );
    assert!(
        cx.debug_bounds("briefing-roster-row-0").is_none(),
        "neither of the two readings is drawn"
    );
}

/// The one drawn row a screen reader hears as `name` with `status` at this
/// file's clock, checked to be a list row.
fn listed_row<'a>(tree: &'a Value, name: &str, status: &str) -> &'a Value {
    let node = named(tree, &spoken(name, status, 90_000));
    assert_eq!(node["aria"]["role"], "ListItem");
    node
}

/// The bounds of one drawn element, or a panic naming `what` the frame was
/// expected to draw.
fn drawn(cx: &mut VisualTestContext, selector: &'static str, what: &str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{what} is drawn"))
}

/// The long names these tests draw: the shared right-to-left name on `w1:p1`
/// and a long Latin name on `w1:p2`.
fn long_names(key: &Key) -> String {
    let Some(Place::Herdr { pane, .. }) = key.location().place() else {
        panic!("every row of these fixtures names a Herdr 1 pane");
    };
    match pane.as_str() {
        "w1:p1" => LONG_RTL_NAME.to_owned(),
        "w1:p2" => "x".repeat(120),
        other => panic!("no name for {other}"),
    }
}

/// One long right-to-left name two sessions are both called.
fn same_long_name(_: &Key) -> String {
    LONG_RTL_NAME.to_owned()
}

#[gpui::test]
fn long_names_cut_inside_their_rows_and_announce_whole_at_a_narrow_width(cx: &mut TestAppContext) {
    let roster = two_agents();
    let first_key = key_of(&roster, "w1:p1");
    let second_key = key_of(&roster, "w1:p2");
    let (view, cx) = cx.add_window_view(|_, _| {
        let mut harness = Harness::new(roster);
        harness.names = long_names;
        harness
    });
    cx.simulate_resize(size(px(800.), px(300.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    draw(cx);
    draw(cx);
    let wide_first = drawn(cx, "briefing-roster-row-0", "the first row");
    let wide_second = drawn(cx, "briefing-roster-row-1", "the second row");

    // The list narrows to 220 px: the two rows keep their one-line height and
    // fit the window, so a long name is cut inside its row rather than wrapped
    // or pushing the row wider.
    cx.simulate_resize(size(px(220.), px(300.)));
    draw(cx);
    draw(cx);
    let first = drawn(
        cx,
        "briefing-roster-row-0",
        "the first row at a narrow width",
    );
    let second = drawn(
        cx,
        "briefing-roster-row-1",
        "the second row at a narrow width",
    );
    assert!(
        first.size.width <= px(220.) + px(1.) && second.size.width <= px(220.) + px(1.),
        "a long name widens its row: {first:?} {second:?}"
    );
    assert_eq!(
        first.size.height, wide_first.size.height,
        "the right-to-left name wraps instead of being cut inside its row"
    );
    assert_eq!(
        second.size.height, wide_second.size.height,
        "the long Latin name wraps instead of being cut inside its row"
    );
    assert!(
        second.top() >= first.bottom(),
        "the rows do not overlap at a narrow width: {first:?} {second:?}"
    );

    // What a listener hears is the whole name, its status and its age, with no
    // part of the key the row is addressed by.
    let tree = drawn_tree(cx);
    listed_row(&tree, LONG_RTL_NAME, &fl!("briefing-attention-working"));
    let latin = "x".repeat(120);
    listed_row(&tree, &latin, &fl!("briefing-attention-waiting"));
    assert_eq!(
        nodes(&tree)
            .filter(|node| node["aria"]["role"] == "ListItem")
            .count(),
        2,
        "two sessions are two rows"
    );
    for node in nodes(&tree) {
        let Some(label) = node["aria"]["label"].as_str() else {
            continue;
        };
        for key in ["w1:p1", "w1:p2", "boot-v1"] {
            assert!(!label.contains(key), "{label} reads out {key}");
        }
    }

    // The connection stops refreshing: the same rows are what the daemon last
    // reported, stated beside them, and each still announces its whole name.
    view.update(cx, |harness, cx| {
        harness.link = Link::Retained;
        cx.notify();
    });
    draw(cx);
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-roster-retained").is_some(),
        "a stopped link is stated beside the rows it kept"
    );
    let stopped = drawn(cx, "briefing-roster-row-0", "the retained row");
    assert!(
        stopped.size.width <= px(220.) + px(1.),
        "a retained long-name row is wider than the window: {stopped:?}"
    );
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-retained"));
    listed_row(&tree, LONG_RTL_NAME, &fl!("briefing-attention-working"));

    // A row cut by the window still hands back the exact session it names. The
    // stopped link's statement sits above the rows, so their bounds moved.
    let first = drawn(
        cx,
        "briefing-roster-row-0",
        "the first row below the statement",
    );
    let second = drawn(
        cx,
        "briefing-roster-row-1",
        "the second row below the statement",
    );
    cx.simulate_click(second.center(), Default::default());
    cx.run_until_parked();
    cx.simulate_click(first.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |harness, _| harness.chosen.clone()),
        [second_key, first_key],
        "a truncated long name never moves a row's selection to its neighbour"
    );
}

#[gpui::test]
fn two_sessions_with_one_long_name_stay_two_rows_and_two_selections(cx: &mut TestAppContext) {
    let roster = two_agents();
    let first_key = key_of(&roster, "w1:p1");
    let second_key = key_of(&roster, "w1:p2");
    // The person picked the second of the two sessions sharing the name.
    let selection = Selection::new(second_key.clone());
    let (view, cx) = cx.add_window_view(move |_, _| {
        let mut harness = Harness::new(roster);
        harness.names = same_long_name;
        harness.selection = Some(selection);
        harness
    });
    cx.simulate_resize(size(px(240.), px(300.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    draw(cx);
    draw(cx);

    let tree = drawn_tree(cx);
    // One name, two statuses: each row is announced with the whole name and its
    // own status, and only the session the person chose is drawn selected.
    let working = listed_row(&tree, LONG_RTL_NAME, &fl!("briefing-attention-working"));
    assert_ne!(
        working["aria"]["selected"].as_bool(),
        Some(true),
        "the neighbour sharing the name is not the selected row"
    );
    let waiting = listed_row(&tree, LONG_RTL_NAME, &fl!("briefing-attention-waiting"));
    assert_eq!(
        waiting["aria"]["selected"].as_bool(),
        Some(true),
        "the chosen session's row is the selected one"
    );
    assert_eq!(
        nodes(&tree)
            .filter(|node| node["aria"]["role"] == "ListItem")
            .count(),
        2,
        "two sessions sharing one name are two rows"
    );
    let first = drawn(cx, "briefing-roster-row-0", "the first row");
    let second = drawn(cx, "briefing-roster-row-1", "the second row");
    assert!(
        first.size.width <= px(240.) + px(1.) && second.size.width <= px(240.) + px(1.),
        "two rows sharing one long name widen themselves: {first:?} {second:?}"
    );

    // Each row of the repeated name hands back its own session.
    cx.simulate_click(first.center(), Default::default());
    cx.run_until_parked();
    cx.simulate_click(second.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |harness, _| harness.chosen.clone()),
        [first_key, second_key],
        "a repeated name never merges two rows' selections"
    );
}
