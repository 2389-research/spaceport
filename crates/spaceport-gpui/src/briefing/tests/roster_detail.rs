// ABOUTME: Draws the combined roster and detail and applies the rows it hands back.
// ABOUTME: Pins the exact row, its endpoint and attachment, long names, refusals and no review.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::{
    briefing::{
        list::{Chosen, List},
        roster_detail::{Refusal, RosterDetail, RosterDetailLook, RosterFrame, RowAction},
        visit::Refusal as VisitRefusal,
    },
    config::{Config, Theme},
    endpoint::{Endpoint, visit_controller::VisitController},
    i18n::fl,
};
use gpui::{
    Context, Entity, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px, size,
};
use spaceport_client::{
    briefing_attention::Attention, briefing_review::Marked, session_key::Location,
};
use std::{rc::Rc, sync::Arc};

/// The time these tests draw at: ninety seconds after the reading every fixture
/// takes, so no age here is a reading of a real clock.
const DRAWN_AT_MS: u64 = OBSERVED_MS + 90_000;

/// An endpoint holding `snapshot` as its newest reading, read the way a poll
/// leaves it, with no daemon and no dial.
fn endpoint_of(snapshot: ClientShellSnapshot) -> Endpoint {
    let mut endpoint = Endpoint::new("local".into(), "Local".into(), local(), true);
    endpoint.never_connect();
    endpoint.live_mut().snapshot = Some(Arc::new(snapshot));
    endpoint.sync_live();
    endpoint
}

/// The exact session key of one pane of the fixture's daemon boot, as selecting
/// that row records it.
fn pane_key(pane: &str) -> Key {
    Key::new(
        Location::herdr(local(), "boot-v1", pane).expect("a boot and a pane name a place"),
        None,
    )
    .expect("a pane names a session")
}

/// One reading listing the two sessions most of these tests draw, in the
/// daemon's order.
fn two_agents() -> ClientShellSnapshot {
    listing(
        "boot-v1",
        7,
        &[
            ("w1:p1", AgentStatus::Working, 4),
            ("w1:p2", AgentStatus::Blocked, 11),
        ],
    )
}

/// The name the caller shows for a session, as a window reads it from its own
/// columns rather than from the key's pane id.
fn name(key: &Key) -> String {
    let Some(Place::Herdr { pane, .. }) = key.location().place() else {
        panic!("every row of these fixtures names a Herdr 1 pane");
    };
    match pane.as_str() {
        "w1:p1" => "Mira".to_owned(),
        "w1:p2" => "Sol".to_owned(),
        other => panic!("no name for {other}"),
    }
}

/// A window holding one endpoint, its Briefing visit and the combined surface,
/// recording every row the surface hands back and what applying it answered.
struct Harness {
    applied: Vec<Result<(), Refusal>>,
    controller: VisitController,
    endpoint: Endpoint,
    names: fn(&Key) -> String,
    now_ms: u64,
    rows: Vec<RowAction>,
    surface: RosterDetail,
    terminal: Vec<RowAction>,
}

impl Harness {
    /// A window onto `endpoint` drawing at [`DRAWN_AT_MS`], choosing nothing yet.
    fn new(endpoint: Endpoint) -> Self {
        Self {
            applied: Vec::new(),
            controller: VisitController::default(),
            endpoint,
            names: name,
            now_ms: DRAWN_AT_MS,
            rows: Vec::new(),
            surface: RosterDetail::default(),
            terminal: Vec::new(),
        }
    }

    /// Applies the row a person acted on, as the window owning the selection
    /// does: the endpoint and the visit controller here are the ones it owns.
    fn apply(&mut self, action: RowAction) {
        let answer = action
            .apply(&mut self.endpoint, &mut self.controller)
            .map(|_| ());
        self.applied.push(answer);
    }

    /// Applies the row a person acted on to `endpoint` and `controller` instead,
    /// as a window that owns another endpoint would after its own endpoint was
    /// replaced.
    fn apply_elsewhere(
        action: RowAction,
        endpoint: &mut Endpoint,
        controller: &mut VisitController,
    ) -> Result<(), Refusal> {
        action.apply(endpoint, controller).map(|_| ())
    }

    /// The row the surface handed back last, for a test to deliver late.
    fn take_row(&mut self) -> RowAction {
        assert_eq!(self.rows.len(), 1, "one click hands one action");
        self.rows.remove(0)
    }
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = RosterFrame {
            endpoint: &self.endpoint,
            visit: &self.controller,
        };
        let theme = Theme::default();
        let ui = Config::default().ui;
        let look = RosterDetailLook {
            now_ms: self.now_ms,
            theme: &theme,
            ui: &ui,
            question: None,
        };
        div().size_full().child(self.surface.render(
            &frame,
            look,
            self.names,
            |harness: &mut Harness, action, _: &mut Window, cx: &mut Context<Harness>| {
                harness.rows.push(action);
                cx.notify();
            },
            |harness: &mut Harness, action, _: &mut Window, cx: &mut Context<Harness>| {
                harness.terminal.push(action);
                cx.notify();
            },
            cx,
        ))
    }
}

/// Draws `endpoint` in a window of its own and leaves two frames drawn, as the
/// roster list's own tests do.
fn open(cx: &mut TestAppContext, endpoint: Endpoint) -> (Entity<Harness>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|_, _| Harness::new(endpoint));
    cx.simulate_resize(size(px(420.), px(360.)));
    cx.update(|window, _| window.activate_window());
    draw(cx);
    draw(cx);
    (view, cx)
}

/// Clicks the row drawn at `selector` and parks what the click handed back.
fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(bounds.center(), Default::default());
    cx.run_until_parked();
}

#[gpui::test]
fn a_clicked_row_hands_the_exact_session_its_frame_drew(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, endpoint_of(two_agents()));
    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "no row is chosen, so no detail is drawn"
    );

    click(cx, "briefing-roster-row-1");

    let clicked = view.update(cx, |harness, _| {
        harness.take_row().selection().key().clone()
    });
    assert_eq!(
        clicked,
        pane_key("w1:p2"),
        "the action names the session of the row that was clicked, not its place"
    );
    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "handing a row back chooses nothing by itself"
    );
    view.read_with(cx, |harness, _| {
        assert!(
            harness.applied.is_empty(),
            "a click is the window's to apply, so it opened nothing"
        );
    });
}

#[gpui::test]
fn an_applied_row_draws_its_detail_and_no_frame_marks_it(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, endpoint_of(two_agents()));
    click(cx, "briefing-roster-row-0");
    let action = view.update(cx, |harness, _| harness.take_row());
    view.update(cx, |harness, cx| {
        harness.apply(action);
        cx.notify();
    });
    draw(cx);
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-detail").is_some(),
        "the detail of the chosen row is drawn beside the roster"
    );
    assert!(
        cx.debug_bounds("briefing-roster-row-0").is_some(),
        "the roster keeps drawing the row the detail belongs to"
    );
    view.update(cx, |harness, _| {
        assert_eq!(harness.applied.as_slice(), [Ok(())]);
        assert!(
            harness.controller.detail(&harness.endpoint).is_some(),
            "the row's visit prepared its detail"
        );
        assert_eq!(
            harness.controller.review(&mut harness.endpoint),
            Err(VisitRefusal::Undisplayed),
            "a frame that drew a detail is not an acknowledgement of it"
        );
    });
}

#[gpui::test]
fn a_row_action_delivered_after_a_connection_start_is_stale(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, endpoint_of(two_agents()));
    click(cx, "briefing-roster-row-0");
    // The endpoint counts another connection start before the click reaches it,
    // as `connect` does, and holds no reading until its next one arrives.
    view.update(cx, |harness, cx| {
        harness.endpoint.live_mut().snapshot = None;
        harness.endpoint.generation += 1;
        harness.endpoint.sync_live();
        cx.notify();
    });
    draw(cx);

    let action = view.update(cx, |harness, _| harness.take_row());
    let stale_key = action.selection().key().clone();
    view.update(cx, |harness, cx| {
        harness.apply(action);
        cx.notify();
    });
    draw(cx);
    view.read_with(cx, |harness, _| {
        assert_eq!(
            harness.applied.as_slice(),
            [Err(Refusal::Stale)],
            "a row drawn on another attachment chooses nothing"
        );
        assert!(
            harness.controller.detail(&harness.endpoint).is_none(),
            "no detail is prepared for a reading the frame was not drawn on"
        );
        assert!(
            harness.controller.selection().is_none(),
            "the row of a stale action does not become the person's pick"
        );
    });
    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "a refused action draws no detail"
    );

    // A fresh frame draws the reading the endpoint holds now, and its row is the
    // one the window applies: the refusal asked for a choice, not for a wait.
    view.update(cx, |harness, cx| {
        harness.endpoint.live_mut().snapshot = Some(Arc::new(listing(
            "boot-v1",
            8,
            &[
                ("w1:p1", AgentStatus::Blocked, 12),
                ("w1:p2", AgentStatus::Idle, 13),
            ],
        )));
        harness.endpoint.sync_live();
        cx.notify();
    });
    draw(cx);
    click(cx, "briefing-roster-row-0");
    let fresh = view.update(cx, |harness, _| harness.take_row());
    assert_eq!(
        fresh.selection().key(),
        &stale_key,
        "the session key is the one refused before, drawn on the attachment the endpoint reads now"
    );
    view.update(cx, |harness, cx| {
        harness.apply(fresh);
        cx.notify();
    });
    draw(cx);
    view.read_with(cx, |harness, _| {
        assert_eq!(harness.applied.as_slice(), [Err(Refusal::Stale), Ok(())]);
        assert!(harness.controller.detail(&harness.endpoint).is_some());
    });
    assert!(cx.debug_bounds("briefing-detail").is_some());
}

#[gpui::test]
fn a_row_action_from_a_recreated_endpoint_is_refused(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, endpoint_of(two_agents()));
    click(cx, "briefing-roster-row-1");
    let action = view.update(cx, |harness, _| harness.take_row());

    // The same host, counted connection start and rows in another endpoint
    // instance: this is what an entry removed and added again looks like, since
    // the catalog id it reuses is not an identity.
    let mut recreated = endpoint_of(two_agents());
    view.read_with(cx, |harness, _| {
        assert_eq!(
            recreated.briefing_attachment(),
            harness.endpoint.briefing_attachment(),
            "the re-created endpoint reads the very attachment the frame drew"
        );
    });
    let mut recreated_controller = VisitController::default();

    assert_eq!(
        Harness::apply_elsewhere(action, &mut recreated, &mut recreated_controller),
        Err(Refusal::Elsewhere),
        "a row drawn in one endpoint instance chooses nothing in another"
    );
    assert!(
        recreated_controller.detail(&recreated).is_none()
            && recreated_controller.selection().is_none(),
        "no visit is opened and no row becomes the person's pick in the other endpoint"
    );
    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "a refused action draws no detail"
    );
}

#[gpui::test]
fn a_detail_the_reading_no_longer_names_is_not_drawn(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, endpoint_of(two_agents()));
    click(cx, "briefing-roster-row-0");
    let action = view.update(cx, |harness, _| harness.take_row());
    view.update(cx, |harness, cx| {
        harness.apply(action);
        cx.notify();
    });
    draw(cx);
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-detail").is_some(),
        "the detail of a row this reading names is drawn beside the roster"
    );

    // The endpoint's next reading no longer names the chosen session, and it is
    // another revision than the one the detail was prepared from.
    view.update(cx, |harness, cx| {
        harness.endpoint.live_mut().snapshot = Some(Arc::new(listing(
            "boot-v1",
            8,
            &[("w1:p2", AgentStatus::Idle, 13)],
        )));
        harness.endpoint.sync_live();
        cx.notify();
    });
    draw(cx);

    view.read_with(cx, |harness, _| {
        assert_eq!(
            harness.controller.selection().map(|row| row.key().clone()),
            Some(pane_key("w1:p1")),
            "the person's pick stands even when the reading stopped naming it"
        );
        assert!(
            harness.controller.detail(&harness.endpoint).is_none(),
            "no detail speaks for a reading other than the one it was prepared from"
        );
    });
    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "a detail of a session the reading stopped naming is not drawn beside it"
    );
    assert!(
        cx.debug_bounds("briefing-roster-refused").is_some(),
        "the roster states why no row is the person's instead"
    );
}

#[gpui::test]
fn a_recreated_endpoints_rows_do_not_draw_the_detail_of_another_visit(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, endpoint_of(two_agents()));
    click(cx, "briefing-roster-row-0");
    let action = view.update(cx, |harness, _| harness.take_row());
    view.update(cx, |harness, cx| {
        harness.apply(action);
        cx.notify();
    });
    draw(cx);
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-detail").is_some(),
        "the endpoint instance that opened the visit draws its detail"
    );

    // The entry is removed and added again under the same id: another instance
    // reading one host and counted connection start, with the same rows.
    let recreated = endpoint_of(two_agents());
    let drawn = view.read_with(cx, |harness, _| {
        harness.endpoint.briefing_attachment().clone()
    });
    assert_eq!(
        recreated.briefing_attachment(),
        &drawn,
        "the re-created endpoint reads the very attachment the frame drew"
    );
    view.update(cx, |harness, cx| {
        harness.endpoint = recreated;
        cx.notify();
    });
    draw(cx);

    view.read_with(cx, |harness, _| {
        let List::Read { chosen, .. } = harness.controller.list(&harness.endpoint, harness.now_ms)
        else {
            panic!("a reading in hand draws a list");
        };
        assert_eq!(
            chosen,
            Chosen::Row,
            "the other instance's reading names the row, so only the instance that opened the visit says whether its detail stands"
        );
        assert!(
            harness.controller.detail(&harness.endpoint).is_none(),
            "another instance's rows are never drawn beside this visit's detail"
        );
        assert_eq!(
            harness.controller.selection().map(|row| row.key().clone()),
            Some(pane_key("w1:p1")),
            "the person's pick stands whatever endpoint instance reads it next"
        );
    });
    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "a detail the replaced endpoint instance prepared is not drawn beside the new one's rows"
    );
}

#[gpui::test]
fn a_detail_of_a_connection_start_the_endpoint_left_is_not_drawn(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, endpoint_of(two_agents()));
    click(cx, "briefing-roster-row-0");
    let action = view.update(cx, |harness, _| harness.take_row());
    view.update(cx, |harness, cx| {
        harness.apply(action);
        cx.notify();
    });
    draw(cx);
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-detail").is_some(),
        "the connection that opened the visit draws its detail"
    );

    // The endpoint counts another connection start and reads the same daemon
    // boot again. The newer reading names the very session the visit was opened
    // for, so nothing about the rows says the detail was prepared before it.
    view.update(cx, |harness, cx| {
        harness.endpoint.generation += 1;
        harness.endpoint.live_mut().snapshot = Some(Arc::new(listing(
            "boot-v1",
            8,
            &[
                ("w1:p1", AgentStatus::Blocked, 12),
                ("w1:p2", AgentStatus::Idle, 13),
            ],
        )));
        harness.endpoint.sync_live();
        cx.notify();
    });
    draw(cx);

    view.read_with(cx, |harness, _| {
        let List::Read { chosen, .. } = harness.controller.list(&harness.endpoint, harness.now_ms)
        else {
            panic!("a reading in hand draws a list");
        };
        assert_eq!(
            chosen,
            Chosen::Row,
            "the newer connection's reading still names the row the person picked"
        );
        assert!(
            harness.controller.detail(&harness.endpoint).is_none(),
            "the detail was prepared in the connection the endpoint left, so no detail speaks for this reading"
        );
        assert_eq!(
            harness.controller.selection().map(|row| row.key().clone()),
            Some(pane_key("w1:p1")),
            "the pick stands across the connection start"
        );
    });
    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "no catch-up of the connection the endpoint left is drawn as this reading's"
    );
    view.update(cx, |harness, _| {
        assert_eq!(
            harness.controller.review(&mut harness.endpoint),
            Err(VisitRefusal::Detached),
            "the facts of that connection mark nothing in this one"
        );
    });
}

fn newer_reading() -> ClientShellSnapshot {
    listing(
        "boot-v1",
        8,
        &[
            ("w1:p1", AgentStatus::Blocked, 12),
            ("w1:p2", AgentStatus::Idle, 13),
        ],
    )
}

#[gpui::test]
fn a_newer_reading_is_not_drawn_until_the_detail_is_prepared_again(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, endpoint_of(two_agents()));
    click(cx, "briefing-roster-row-0");
    let action = view.update(cx, |harness, _| harness.take_row());
    view.update(cx, |harness, cx| {
        harness.apply(action);
        cx.notify();
    });
    draw(cx);
    draw(cx);
    let when_opened = view.read_with(cx, |harness, _| {
        harness
            .controller
            .detail(&harness.endpoint)
            .cloned()
            .expect("the detail the chosen row prepared")
    });
    assert_eq!(
        when_opened.catchup().label(),
        Attention::Working,
        "the reading the row was chosen in says the agent is working"
    );

    // The same connection publishes a newer revision that still names the
    // session, with a status the person has not been shown.
    view.update(cx, |harness, cx| {
        harness.endpoint.live_mut().snapshot = Some(Arc::new(newer_reading()));
        harness.endpoint.sync_live();
        cx.notify();
    });
    draw(cx);

    view.read_with(cx, |harness, _| {
        let List::Read { chosen, .. } = harness.controller.list(&harness.endpoint, harness.now_ms)
        else {
            panic!("a reading in hand draws a list");
        };
        assert_eq!(
            chosen,
            Chosen::Row,
            "the newer reading names the row the person picked"
        );
        assert!(
            harness.controller.detail(&harness.endpoint).is_none(),
            "a detail prepared from the reading before is not this reading's answer"
        );
    });
    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "the row's newer status is never drawn beside a catch-up of the one before"
    );

    // The window prepares the detail the reading in hand deserves, without
    // opening the visit again.
    view.update(cx, |harness, cx| {
        harness
            .controller
            .refresh(&harness.endpoint)
            .expect("the visit still stands, so the reading prepares its detail");
        cx.notify();
    });
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-detail").is_some(),
        "the detail prepared from the reading in hand is drawn beside its rows"
    );
    view.update(cx, |harness, _| {
        let refreshed = harness
            .controller
            .detail(&harness.endpoint)
            .cloned()
            .expect("the detail of the reading in hand");
        assert_eq!(
            refreshed.catchup().label(),
            Attention::Waiting,
            "the refreshed detail states what the newer reading reports"
        );
        assert!(
            !Rc::ptr_eq(&refreshed, &when_opened),
            "a newer reading is prepared again instead of drawn from the reading before"
        );
        assert_eq!(
            harness.controller.selection().map(|row| row.key().clone()),
            Some(pane_key("w1:p1")),
            "preparing again moves no pick"
        );
        assert_eq!(
            harness.controller.display(&harness.endpoint, &when_opened),
            Err(VisitRefusal::Unprepared),
            "the detail of the reading before is not the one this visit prepared last"
        );
        assert_eq!(
            harness.controller.review(&mut harness.endpoint),
            Err(VisitRefusal::Undisplayed),
            "preparing a newer detail is not reading it"
        );
        harness
            .controller
            .display(&harness.endpoint, &refreshed)
            .expect("the detail this visit prepared last");
        assert_eq!(
            harness.controller.review(&mut harness.endpoint),
            Ok(Marked::Advanced),
            "only the person's own display and review mark what the newer reading showed"
        );
    });
}

/// One long right-to-left name two sessions are both called.
fn same_long_name(_: &Key) -> String {
    LONG_RTL_NAME.to_owned()
}

/// What a row announces when the endpoint read its snapshot after this frame's
/// clock, as `sync_live` reads the machine's own time: the row states no age
/// rather than claiming one.
fn spoken_unstated(name: &str, status: &str) -> String {
    fl!(
        "briefing-row-spoken",
        name = name,
        status = status,
        age = fl!("briefing-row-age-unstated")
    )
}

#[gpui::test]
fn a_chosen_long_name_draws_its_own_detail_beside_a_same_named_row_at_a_narrow_width(
    cx: &mut TestAppContext,
) {
    // Two sessions the caller names the same, and the person picks the second.
    let (view, cx) = cx.add_window_view(|_, _| {
        let mut harness = Harness::new(endpoint_of(two_agents()));
        harness.names = same_long_name;
        harness
    });
    cx.simulate_resize(size(px(260.), px(420.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    draw(cx);
    draw(cx);
    let second = cx
        .debug_bounds("briefing-roster-row-1")
        .unwrap_or_else(|| panic!("the second row is drawn"));
    cx.simulate_click(second.center(), Default::default());
    cx.run_until_parked();
    let action = view.update(cx, |harness, _| harness.take_row());
    view.update(cx, |harness, cx| {
        harness.apply(action);
        cx.notify();
    });
    draw(cx);
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-detail").is_some(),
        "the chosen name's detail is drawn beside its row"
    );
    let tree = drawn_tree(cx);
    // Both rows announce the same long name with their own status, and the
    // detail names the session the person picked rather than its neighbour.
    let working = named(
        &tree,
        &spoken_unstated(LONG_RTL_NAME, &fl!("briefing-attention-working")),
    );
    assert_eq!(working["aria"]["role"], "ListItem");
    assert_ne!(
        working["aria"]["selected"].as_bool(),
        Some(true),
        "the same-named neighbour is not the selected row"
    );
    let waiting = named(
        &tree,
        &spoken_unstated(LONG_RTL_NAME, &fl!("briefing-attention-waiting")),
    );
    assert_eq!(waiting["aria"]["role"], "ListItem");
    assert_eq!(
        waiting["aria"]["selected"].as_bool(),
        Some(true),
        "the chosen session's row is the selected one"
    );
    let group = named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = LONG_RTL_NAME,
            status = fl!("briefing-attention-waiting")
        ),
    );
    assert_eq!(group["aria"]["role"], "Group");

    // The heading and both rows fit the narrow window the detail was drawn in.
    let heading = cx
        .debug_bounds("briefing-detail-heading")
        .unwrap_or_else(|| panic!("the detail heading is drawn"));
    assert!(
        heading.size.width <= px(260.) + px(1.),
        "a long name widens the detail heading: {heading:?}"
    );
    for selector in ["briefing-roster-row-0", "briefing-roster-row-1"] {
        let row = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        assert!(
            row.size.width <= px(260.) + px(1.),
            "{selector} is wider than the window: {row:?}"
        );
    }

    view.read_with(cx, |harness, _| {
        assert_eq!(harness.applied.as_slice(), [Ok(())]);
        assert_eq!(
            harness.controller.selection().map(|row| row.key().clone()),
            Some(pane_key("w1:p2")),
            "the visit is bound to the second of two same-named sessions"
        );
    });
    for node in nodes(&tree) {
        let Some(label) = node["aria"]["label"].as_str() else {
            continue;
        };
        for key in ["w1:p1", "w1:p2", "boot-v1"] {
            assert!(!label.contains(key), "{label} reads out {key}");
        }
    }
}
