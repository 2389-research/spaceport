// ABOUTME: Pins what a desktop return puts back and what a replaced visit takes away.
// ABOUTME: Proves the detail and the unsent text return only with their own row.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use gpui::{point, size};
use spaceport_client::{
    briefing_return::ListAnchor,
    session_key::{Location, Match},
};

type Key = SessionKey<&'static str, &'static str, &'static str>;
type Visit = VisitReturn<&'static str, &'static str, &'static str>;
type VisitPath = ReturnPath<&'static str, &'static str, &'static str>;

fn generation(started: u64) -> ConnectionGeneration {
    ConnectionGeneration::new(started)
}

/// A pane of one daemon boot on one host, holding one identified conversation.
fn pane(
    host: &'static str,
    boot: &'static str,
    pane: &'static str,
    conversation: &'static str,
) -> Key {
    let location = Location::herdr(host, boot, pane).expect("a named pane");
    SessionKey::new(location, Some(conversation)).expect("a placed conversation")
}

/// A conversation reached on a host with no pane of its own.
fn unplaced(host: &'static str, conversation: &'static str) -> Key {
    SessionKey::new(Location::unplaced(host), Some(conversation)).expect("a conversation")
}

/// The reading the pane id `pane` holds in one daemon boot, with whatever
/// conversation was observed there: `None` is a conversation nobody identified.
fn observed(
    host: &'static str,
    boot: &'static str,
    pane: &'static str,
    conversation: Option<&'static str>,
) -> Key {
    let location = Location::herdr(host, boot, pane).expect("a named pane");
    SessionKey::new(location, conversation).expect("a placed reading")
}

/// A visit that had all three parts, each naming the conversation it read.
fn visit(session: Key, offset: u32) -> Visit {
    VisitReturn::new(session.clone(), generation(1))
        .with_selection(session.clone())
        .with_anchor(ListAnchor::new(session.clone(), offset))
        .with_draft(session)
}

/// A path that has left `visit` for a terminal, its detail `detail` rows down.
fn left(visit: Visit, detail: u32) -> VisitPath {
    let mut path = VisitPath::default();
    path.leave(visit, Some(detail));
    path
}

#[test]
fn an_unchanged_conversation_comes_back_with_everything_it_kept() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [pane("laptop", "boot-a", "w2:p4", "claude-1"), read.clone()];
    let returned = left(visit(read, 3), 6)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.agreement, Match::Conversation);
    assert_eq!(returned.restored.session, Some(1));
    assert_eq!(returned.restored.selection, Some(1));
    assert_eq!(
        returned
            .restored
            .anchor
            .map(|anchor| (*anchor.row(), anchor.offset())),
        Some((1, 3))
    );
    assert_eq!(returned.restored.draft, Some(1));
    assert_eq!(returned.detail, Some(6));
}

#[test]
fn a_restarted_connection_keeps_nothing() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [read.clone()];
    let returned = left(visit(read, 3), 6)
        .restore(&live, generation(2))
        .expect("the visit that was left");

    assert_eq!(returned.restored.agreement, Match::Stale);
    assert_eq!(returned.restored.session, None);
    assert_eq!(returned.restored.selection, None);
    assert_eq!(returned.restored.anchor, None);
    assert_eq!(
        returned.restored.draft, None,
        "unsent text is never offered to a row of another connection generation"
    );
    assert_eq!(returned.detail, None);
}

#[test]
fn a_new_conversation_in_the_same_pane_keeps_only_the_place() {
    let was = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [pane("laptop", "boot-a", "w1:p1", "codex-2")];
    let returned = left(visit(was, 2), 5)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.agreement, Match::Terminal);
    assert_eq!(returned.restored.session, Some(0));
    assert_eq!(returned.restored.selection, None);
    assert_eq!(returned.restored.anchor, None);
    assert_eq!(returned.restored.draft, None);
    assert_eq!(
        returned.detail, None,
        "another conversation's detail is read from its own top"
    );
}

#[test]
fn a_pane_whose_conversation_is_no_longer_identified_keeps_only_the_place() {
    let was = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [observed("laptop", "boot-a", "w1:p1", None)];
    let returned = left(visit(was, 2), 5)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.agreement, Match::Terminal);
    assert_eq!(returned.restored.session, Some(0));
    assert_eq!(returned.restored.selection, None);
    assert_eq!(returned.restored.draft, None);
    assert_eq!(returned.detail, None);
}

#[test]
fn a_pane_only_visit_restores_position_but_never_a_draft() {
    let location = Location::herdr("laptop", "boot-a", "w1:p1").expect("a named pane");
    let key = SessionKey::new(location, None::<&'static str>).expect("a placed pane");
    let record = VisitReturn::new(key.clone(), generation(1))
        .with_selection(key.clone())
        .with_anchor(ListAnchor::new(key.clone(), 3))
        .with_draft(key.clone());
    let live = [key];

    let returned = left(record, 2)
        .restore(&live, generation(1))
        .expect("the visit that was left");
    assert_eq!(returned.restored.selection, Some(0));
    assert_eq!(returned.restored.anchor, Some(ListAnchor::new(0, 3)));
    assert_eq!(
        returned.restored.draft, None,
        "a pane alone names no conversation to keep text for"
    );
    assert_eq!(returned.detail, Some(2));
}

#[test]
fn a_conversation_without_a_pane_comes_back_with_its_own_detail() {
    let read = unplaced("laptop", "codex-1");
    let live = [read.clone()];
    let returned = left(visit(read, 0), 4)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.agreement, Match::Conversation);
    assert_eq!(returned.restored.session, Some(0));
    assert_eq!(returned.restored.selection, Some(0));
    assert_eq!(returned.restored.draft, Some(0));
    assert_eq!(returned.detail, Some(4));
}

#[test]
fn a_detail_offset_comes_back_only_with_the_row_it_belonged_to() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let selected = pane("laptop", "boot-a", "w1:p2", "claude-1");
    let record = VisitReturn::new(read.clone(), generation(1))
        .with_selection(selected.clone())
        .with_anchor(ListAnchor::new(selected, 1))
        .with_draft(read.clone());

    // The selected conversation was replaced in its pane while the visit's own
    // session stayed. Only the session and its draft return.
    let live = [read, pane("laptop", "boot-a", "w1:p2", "claude-2")];
    let returned = left(record, 7)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.session, Some(0));
    assert_eq!(returned.restored.draft, Some(0));
    assert_eq!(returned.restored.selection, None);
    assert_eq!(returned.restored.anchor, None);
    assert_eq!(
        returned.detail, None,
        "another row's detail is never scrolled to this one's reading position"
    );
}

#[test]
fn a_visit_that_recorded_no_selection_carries_no_detail_offset() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [read.clone()];
    let returned = left(VisitReturn::new(read, generation(1)), 5)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.session, Some(0));
    assert_eq!(returned.restored.selection, None);
    assert_eq!(
        returned.detail, None,
        "a detail offset needs the selection whose detail it was"
    );
}

#[test]
fn conflicting_rows_never_restore_by_list_order() {
    let key = pane("laptop", "boot", "pane", "old");
    let other = pane("laptop", "boot", "pane", "new");

    for live in [[key.clone(), other], [key.clone(), key.clone()]] {
        let returned = left(visit(key.clone(), 1), 2)
            .restore(&live, generation(1))
            .expect("the visit that was left");
        assert_eq!(returned.restored.session, None);
        assert_eq!(returned.restored.selection, None);
        assert_eq!(returned.restored.anchor, None);
        assert_eq!(returned.detail, None);
    }
}

#[test]
fn an_empty_list_keeps_nothing() {
    let returned = left(visit(pane("laptop", "boot-a", "w1:p1", "codex-1"), 1), 2)
        .restore(&[], generation(1))
        .expect("the visit that was left");

    assert_eq!(
        returned,
        Returned {
            detail: None,
            restored: Restored {
                agreement: Match::Stale,
                anchor: None,
                draft: None,
                selection: None,
                session: None,
            },
        }
    );
}

#[test]
fn nothing_is_put_back_before_a_visit_is_left() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    assert_eq!(
        VisitPath::default().restore(&[read], generation(1)),
        None,
        "a return with no visit to restore is not a visit to guess"
    );
}

#[test]
fn a_return_is_answered_once() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [read.clone()];
    let mut path = left(visit(read, 2), 4);

    assert!(path.restore(&live, generation(1)).is_some());
    assert_eq!(
        path.restore(&live, generation(1)),
        None,
        "the record is spent, so its text is never offered to a row twice"
    );
}

#[test]
fn a_later_leave_replaces_the_visit_before_it() {
    let first = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let second = pane("laptop", "boot-a", "w2:p4", "claude-1");
    let mut path = left(visit(first.clone(), 2), 4);
    path.leave(visit(second.clone(), 9), Some(1));

    let live = [first, second];
    let returned = path
        .restore(&live, generation(1))
        .expect("the visit left last");
    assert_eq!(returned.restored.session, Some(1));
    assert_eq!(
        returned.restored.anchor.map(|anchor| anchor.offset()),
        Some(9)
    );
    assert_eq!(returned.restored.draft, Some(1));
    assert_eq!(returned.detail, Some(1));
}

#[test]
fn a_return_rearms_the_path_for_the_context_left_after_it() {
    let first = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let second = pane("laptop", "boot-a", "w2:p4", "claude-1");
    let live = [first.clone(), second.clone()];
    let mut path = left(visit(first, 2), 4);

    let came_back = path
        .restore(&live, generation(1))
        .expect("the visit left first");
    assert_eq!(came_back.restored.session, Some(0));
    assert_eq!(came_back.detail, Some(4));

    // The person leaves again, after a restart, so the visit records the
    // context it was left in rather than the one the first return spent.
    path.leave(
        VisitReturn::new(second.clone(), generation(2))
            .with_selection(second.clone())
            .with_anchor(ListAnchor::new(second.clone(), 9))
            .with_draft(second),
        Some(1),
    );
    let returned = path
        .restore(&live, generation(2))
        .expect("the visit left after the return");

    assert_eq!(
        returned.restored.agreement,
        Match::Conversation,
        "the rearmed record is read in the new context, never the one the first return spent"
    );
    assert_eq!(returned.restored.session, Some(1));
    assert_eq!(returned.restored.selection, Some(1));
    assert_eq!(
        returned
            .restored
            .anchor
            .map(|anchor| (*anchor.row(), anchor.offset())),
        Some((1, 9))
    );
    assert_eq!(returned.restored.draft, Some(1));
    assert_eq!(
        returned.detail,
        Some(1),
        "the detail is the one left after the return, never the one left before it"
    );
    assert_eq!(
        path.restore(&live, generation(2)),
        None,
        "the second return spends the second visit too"
    );
}

#[test]
fn the_unsent_text_stays_in_the_callers_own_field() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [read.clone()];
    let unsent = String::from("hold the release until the survey lands");

    let returned = left(visit(read, 0), 0)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.draft, Some(0));
    assert_eq!(
        unsent, "hold the release until the survey lands",
        "the record names a row and holds the text nowhere, so it can neither restore nor replay it"
    );
}

/// The desktop window's own key for one pane of a Herdr 1 daemon boot.
type DesktopKey = SessionKey<ConnectTarget, Unnamed, Unnamed>;

/// A desktop session key for `pane`: no conversation is ever named by a
/// Herdr 1 row.
fn desktop_pane(pane: &str) -> DesktopKey {
    let location = Location::herdr(ConnectTarget::Local, "boot-a", pane).expect("a named pane");
    SessionKey::new(location, None::<Unnamed>).expect("a placed session")
}

/// A row's key and its bounds in the window's pixels.
fn row(key: &DesktopKey, top: f32, height: f32) -> (DesktopKey, Bounds<Pixels>) {
    (
        key.clone(),
        Bounds::new(point(px(0.), px(top)), size(px(800.), px(height))),
    )
}

/// The bounds of a detail drawn `top` pixels down and `height` tall.
fn detail(top: f32, height: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(0.), px(top)), size(px(800.), px(height)))
}

#[test]
fn a_reading_above_the_first_row_names_no_row() {
    let first = desktop_pane("p0");
    let reading = Reading::observe(px(94.), &[row(&first, 100., 40.)], None);
    assert_eq!(
        reading,
        Reading::default(),
        "a viewport top above the first row is the list at its own start"
    );
    assert_eq!(reading.detail(), None);
}

#[test]
fn a_reading_inside_a_row_keeps_the_row_and_pixels_past_its_start() {
    let first = desktop_pane("p0");
    let second = desktop_pane("p1");
    let rows = [row(&first, 100., 40.), row(&second, 140., 40.)];
    let reading = Reading::observe(px(130.), &rows, None);
    assert_eq!(
        reading.row,
        Some(RowReading {
            key: first,
            past: 30,
        }),
        "the viewport top is inside the first row, 30px past its start"
    );
    assert_eq!(reading.detail(), None);
}

#[test]
fn a_reading_past_every_row_holds_the_last_row_at_its_end() {
    let first = desktop_pane("p0");
    let second = desktop_pane("p1");
    let rows = [row(&first, 100., 40.), row(&second, 140., 40.)];
    let reading = Reading::observe(px(220.), &rows, None);
    assert_eq!(
        reading.row,
        Some(RowReading {
            key: second,
            past: 40,
        }),
        "a viewport top past the rows holds the last row at its end"
    );
    assert_eq!(reading.detail(), None);
}

#[test]
fn a_reading_inside_the_detail_keeps_the_detail_pixels_past_its_start() {
    let first = desktop_pane("p0");
    let rows = [row(&first, 100., 40.)];
    let reading = Reading::observe(px(150.), &rows, Some(detail(140., 120.)));
    assert_eq!(reading.row, None, "the detail is past every row");
    assert_eq!(reading.detail(), Some(10));

    let past_end = Reading::observe(px(400.), &rows, Some(detail(140., 120.)));
    assert_eq!(
        past_end.detail(),
        Some(120),
        "the detail offset clamps to its height"
    );
}

#[test]
fn a_reading_at_the_detail_start_comes_back_at_the_detail_not_the_list_top() {
    let key = desktop_pane("p0");
    let rows = [row(&key, 100., 40.)];
    let reading = Reading::observe(px(140.), &rows, Some(detail(140., 120.)));
    assert_eq!(
        reading.row, None,
        "the viewport top is at the detail's start"
    );
    assert_eq!(
        reading.detail(),
        Some(0),
        "the detail's own start is a place in the detail, not the list's top"
    );

    let mut path = DesktopReturn::default();
    path.leave(reading.visit(key.clone(), generation(1)), reading.detail());
    let returned = path.restore(&[key], generation(1)).expect("the visit left");
    assert_eq!(
        returned.detail,
        Some(0),
        "a detail offset of zero comes back with its own row"
    );

    let viewport = Bounds::new(point(px(0.), px(100.)), size(px(800.), px(400.)));
    assert_eq!(
        Spot::Detail { past: 0 }.offset_in(
            point(px(0.), px(-40.)),
            viewport,
            &[],
            Some(detail(260., 500.)),
            point(px(0.), px(600.)),
        ),
        Some(point(px(0.), px(-200.))),
        "the return puts the detail's start under the viewport's top"
    );
}

#[test]
fn a_spot_puts_the_same_row_back_at_the_same_place() {
    let first = desktop_pane("p0");
    let viewport = Bounds::new(point(px(0.), px(100.)), size(px(800.), px(400.)));
    // Laid out at -40px of scroll: the row's top sits 40px above the viewport.
    let before = [row(&first, 60., 50.)];
    let spot = Spot::Row {
        key: first.clone(),
        past: 40,
    };
    let offset = spot.offset_in(
        point(px(0.), px(-40.)),
        viewport,
        &before,
        None,
        point(px(0.), px(500.)),
    );
    assert_eq!(
        offset,
        Some(point(px(0.), px(-40.))),
        "an unchanged layout keeps the offset"
    );

    // A row added above moved this one 25px down; the offset follows it so the
    // row stays at the same place under the viewport's top.
    let moved = [row(&first, 85., 50.)];
    let offset = spot.offset_in(
        point(px(0.), px(-40.)),
        viewport,
        &moved,
        None,
        point(px(0.), px(500.)),
    );
    assert_eq!(offset, Some(point(px(0.), px(-65.))));
}

#[test]
fn a_spot_puts_the_detail_back_at_its_own_offset() {
    let viewport = Bounds::new(point(px(0.), px(100.)), size(px(800.), px(400.)));
    let spot = Spot::Detail { past: 30 };
    let offset = spot.offset_in(
        point(px(0.), px(-40.)),
        viewport,
        &[],
        Some(detail(260., 500.)),
        point(px(0.), px(600.)),
    );
    assert_eq!(offset, Some(point(px(0.), px(-230.))));
}

#[test]
fn a_spot_is_dropped_when_its_place_is_not_laid_out() {
    let first = desktop_pane("p0");
    let other = desktop_pane("p9");
    let viewport = Bounds::new(point(px(0.), px(100.)), size(px(800.), px(400.)));
    let spot = Spot::Row {
        key: other,
        past: 10,
    };
    assert_eq!(
        spot.offset_in(
            point(px(0.), px(-40.)),
            viewport,
            &[row(&first, 60., 50.)],
            None,
            point(px(0.), px(500.)),
        ),
        None,
        "a row the restored frame did not lay out restores no offset"
    );
    assert_eq!(
        Spot::Detail { past: 5 }.offset_in(
            point(px(0.), px(-40.)),
            viewport,
            &[row(&first, 60., 50.)],
            None,
            point(px(0.), px(500.)),
        ),
        None,
        "no detail drawn means no detail offset"
    );
}

#[test]
fn a_spot_clamps_to_the_surface_limits() {
    let first = desktop_pane("p0");
    let viewport = Bounds::new(point(px(0.), px(100.)), size(px(800.), px(400.)));
    let at_end = Spot::Row {
        key: first.clone(),
        past: 0,
    };
    assert_eq!(
        at_end.offset_in(
            point(px(0.), px(-40.)),
            viewport,
            &[row(&first, 300., 50.)],
            None,
            point(px(0.), px(120.)),
        ),
        Some(point(px(0.), px(-120.))),
        "a row far below scrolls no further than the surface allows"
    );
    let at_top = Spot::Row {
        key: first.clone(),
        past: 0,
    };
    assert_eq!(
        at_top.offset_in(
            point(px(0.), px(-40.)),
            viewport,
            &[row(&first, 30., 50.)],
            None,
            point(px(0.), px(120.)),
        ),
        Some(point(px(0.), px(0.))),
        "a row above the top scrolls no higher than the surface allows"
    );
}

#[test]
fn a_desktop_return_resolves_its_own_session_after_the_list_moves() {
    let first = desktop_pane("p0");
    let second = desktop_pane("p1");
    let mut path = DesktopReturn::default();
    path.leave(
        DesktopVisit::new(second.clone(), generation(1))
            .with_selection(second.clone())
            .with_anchor(ListAnchor::new(first.clone(), 12)),
        None,
    );
    // The reading now lists the two sessions the other way round.
    let live = [second, first];
    let returned = path
        .restore(&live, generation(1))
        .expect("the visit that was left");
    assert_eq!(
        returned.restored.selection,
        Some(0),
        "the restored selection is its own row, not its old index"
    );
    assert_eq!(
        returned
            .restored
            .anchor
            .map(|anchor| (*anchor.row(), anchor.offset())),
        Some((1, 12)),
        "the reading position follows its own row"
    );
}

#[test]
fn a_desktop_row_names_no_conversation_so_it_carries_no_draft() {
    let first = desktop_pane("p0");
    let second = desktop_pane("p1");
    let visit = DesktopVisit::new(first.clone(), generation(1))
        .with_selection(second.clone())
        .with_draft(second.clone());
    let restored = visit.restore(&[first.clone(), second.clone()], generation(1));
    assert_eq!(restored.selection, Some(1));
    assert_eq!(
        restored.draft, None,
        "a Herdr 1 row names no provider conversation, so no unsent text can stay beside it"
    );

    let changed = visit.restore(&[first, second], generation(2));
    assert_eq!(changed.agreement, Match::Stale);
    assert_eq!(changed.selection, None);
    assert_eq!(changed.draft, None);
}
