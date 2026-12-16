// ABOUTME: Draws the combined roster and detail and applies the rows it hands back.
// ABOUTME: Pins the exact row, its endpoint and attachment, refusals and no review.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::{
    briefing::{
        roster_detail::{Refusal, RosterDetail, RosterDetailLook, RosterFrame, RowAction},
        visit::Refusal as VisitRefusal,
    },
    config::{Config, Theme},
    endpoint::{Endpoint, visit_controller::VisitController},
};
use gpui::{
    Context, Entity, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px, size,
};
use spaceport_client::session_key::Location;
use std::sync::Arc;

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
    now_ms: u64,
    rows: Vec<RowAction>,
    surface: RosterDetail,
}

impl Harness {
    /// A window onto `endpoint` drawing at [`DRAWN_AT_MS`], choosing nothing yet.
    fn new(endpoint: Endpoint) -> Self {
        Self {
            applied: Vec::new(),
            controller: VisitController::default(),
            endpoint,
            now_ms: DRAWN_AT_MS,
            rows: Vec::new(),
            surface: RosterDetail::default(),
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
        };
        div().size_full().child(self.surface.render(
            &frame,
            &look,
            name,
            |harness: &mut Harness, action, _: &mut Window, cx: &mut Context<Harness>| {
                harness.rows.push(action);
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
            harness.controller.detail().is_some(),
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
            harness.controller.detail().is_none(),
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
        assert!(harness.controller.detail().is_some());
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
        recreated_controller.detail().is_none() && recreated_controller.selection().is_none(),
        "no visit is opened and no row becomes the person's pick in the other endpoint"
    );
    assert!(cx.debug_bounds("briefing-detail").is_none(), "a refused action draws no detail");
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

    // The endpoint's next reading no longer names the chosen session, while the
    // visit keeps the detail it prepared from the reading before.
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
            harness.controller.detail().is_some(),
            "the visit still holds the detail it prepared from the reading before"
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
