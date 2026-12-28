// ABOUTME: Draws one prepared detail and reads what a person and a listener get.
// ABOUTME: Pins the facts, every gap, no history, long names, a stale link and an untouched mark.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::{
    ago,
    briefing::{
        detail::{DetailLook, render},
        history::{Detail, Records},
        list::Link,
    },
    config::{Config, Theme},
    i18n::fl,
};
use gpui::{Context, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px, size};
use spaceport_client::briefing_attention::Failure;
use std::rc::Rc;

/// The time these tests draw at: two minutes after the reading every fixture
/// takes, so no age here is a reading of a real clock.
const DRAWN_AT_MS: u64 = OBSERVED_MS + 120_000;

/// One prepared detail, drawn with the caller's name, clock and link.
struct Harness {
    detail: Rc<Detail>,
    link: Link,
    name: &'static str,
    now_ms: u64,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let ui = Config::default().ui;
        let look = DetailLook {
            link: self.link,
            theme: &theme,
            ui: &ui,
        };
        div()
            .size_full()
            .child(render(&self.detail, &look, self.name, self.now_ms, None))
    }
}

/// The detail of `pane` as `records` prepared it for `roster`'s reading.
fn prepared(records: &Records, roster: &Roster, pane: &str) -> Rc<Detail> {
    let selection = selecting(roster, pane);
    let row = selection.resolve(roster).expect("a row naming the pane");
    Rc::new(records.detail(row, Failure::Unreported))
}

/// Draws `harness` in a window of its own and runs `check` against the frame it
/// leaves.
fn with_drawn<R>(
    cx: &mut TestAppContext,
    harness: Harness,
    check: impl FnOnce(&mut VisualTestContext) -> R,
) -> R {
    let (_view, cx) = cx.add_window_view(|_, _| harness);
    cx.simulate_resize(size(px(420.), px(320.)));
    cx.simulate_accessibility_activation();
    draw(cx);
    draw(cx);
    check(cx)
}

/// A harness drawing `detail` at [`DRAWN_AT_MS`].
fn harness(detail: Rc<Detail>, link: Link, name: &'static str) -> Harness {
    Harness {
        detail,
        link,
        name,
        now_ms: DRAWN_AT_MS,
    }
}

#[gpui::test]
fn the_detail_states_the_label_the_last_report_and_the_change_since_the_last_check(
    cx: &mut TestAppContext,
) {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let first = prepared(&records, &roster, "w1:p1");
    // The person read the first report before the agent changed.
    records.mark_reviewed(selection.key(), first.shown());
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 8, &[("w1:p1", AgentStatus::Blocked, 5)]),
    );

    with_drawn(
        cx,
        harness(prepared(&records, &roster, "w1:p1"), Link::Current, "Mira"),
        |cx| {
            let tree = drawn_tree(cx);
            // The detail names the agent once, with what it asks of the person
            // now.
            let group = named(
                &tree,
                &fl!(
                    "briefing-detail-label",
                    name = "Mira",
                    status = fl!("briefing-attention-waiting")
                ),
            );
            assert_eq!(group["aria"]["role"], "Group");
            // When the device last reported it, and the one fact since the last
            // check.
            named(&tree, &fl!("briefing-row-age", age = ago::text(120)));
            named(
                &tree,
                &fl!(
                    "briefing-detail-change",
                    status = fl!("sidebar-status-blocked"),
                    reported = fl!("briefing-row-age", age = ago::text(120))
                ),
            );
            named(&tree, &fl!("briefing-detail-changes-label"));
            assert_eq!(
                nodes(&tree)
                    .filter(|node| node["aria"]["role"] == "ListItem")
                    .count(),
                1,
                "the one unread fact is the one change listed"
            );
            // A change is not a quiet interval, and no other state is drawn.
            assert!(cx.debug_bounds("briefing-detail-quiet").is_none());
            assert!(cx.debug_bounds("briefing-detail-retained").is_none());
            assert!(cx.debug_bounds("briefing-detail-no-record").is_none());
        },
    );
}

#[gpui::test]
fn a_detail_with_no_kept_history_says_so_and_is_not_quiet(cx: &mut TestAppContext) {
    // Nothing was observed into these records, so the session has no history.
    let records = Records::default();
    let roster = published(
        &local(),
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Idle, 3)]),
    );
    let detail = prepared(&records, &roster, "w1:p1");
    assert!(!detail.catchup().is_quiet());

    with_drawn(cx, harness(detail, Link::Current, "Jules"), |cx| {
        let tree = drawn_tree(cx);
        named(&tree, &fl!("briefing-detail-no-record"));
        assert!(
            cx.debug_bounds("briefing-detail-no-record").is_some(),
            "a gap is stated rather than hidden"
        );
        assert!(
            cx.debug_bounds("briefing-detail-quiet").is_none(),
            "an empty record is not a quiet interval"
        );
        assert!(
            cx.debug_bounds("briefing-detail-changes").is_none(),
            "no fact arrived after a mark that was never made"
        );
    });
}

#[gpui::test]
fn a_quiet_detail_says_nothing_changed(cx: &mut TestAppContext) {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let first = prepared(&records, &roster, "w1:p1");
    records.mark_reviewed(selection.key(), first.shown());
    // The same fact is reported again, so nothing arrived after the mark.
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let detail = prepared(&records, &roster, "w1:p1");
    assert!(detail.catchup().is_quiet());

    with_drawn(cx, harness(detail, Link::Current, "Ellis"), |cx| {
        let tree = drawn_tree(cx);
        named(&tree, &fl!("briefing-detail-quiet"));
        assert!(
            cx.debug_bounds("briefing-detail-changes").is_none(),
            "a quiet interval lists no change"
        );
        assert!(
            cx.debug_bounds("briefing-detail-no-record").is_none(),
            "a quiet interval has no gap"
        );
    });
}

#[gpui::test]
fn a_detail_whose_reading_is_retained_says_the_connection_is_down(cx: &mut TestAppContext) {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 11)]),
    );

    with_drawn(
        cx,
        harness(prepared(&records, &roster, "w1:p1"), Link::Retained, "Sol"),
        |cx| {
            let tree = drawn_tree(cx);
            named(&tree, &fl!("briefing-retained"));
            assert!(
                cx.debug_bounds("briefing-detail-retained").is_some(),
                "a stale detail says its facts are the last report"
            );
            // The facts are still drawn: what went stale is the link, not the
            // detail.
            named(&tree, &fl!("briefing-row-age", age = ago::text(120)));
            named(
                &tree,
                &fl!(
                    "briefing-detail-label",
                    name = "Sol",
                    status = fl!("briefing-attention-waiting")
                ),
            );
        },
    );
}

#[gpui::test]
fn an_unnamed_agent_is_stated_without_its_pane_id(cx: &mut TestAppContext) {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p9", AgentStatus::Idle, 3)]),
    );

    with_drawn(
        cx,
        harness(prepared(&records, &roster, "w1:p9"), Link::Current, ""),
        |cx| {
            let tree = drawn_tree(cx);
            named(
                &tree,
                &fl!(
                    "briefing-detail-label",
                    name = fl!("briefing-row-unnamed"),
                    status = fl!("briefing-attention-idle")
                ),
            );
            for node in nodes(&tree) {
                let Some(label) = node["aria"]["label"].as_str() else {
                    continue;
                };
                for key in ["w1:p9", "boot-v1"] {
                    assert!(!label.contains(key), "{label} reads out {key}");
                }
            }
        },
    );
}

#[gpui::test]
fn a_clock_that_reads_earlier_than_the_report_states_an_unknown_time(cx: &mut TestAppContext) {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let detail = prepared(&records, &roster, "w1:p1");

    // The caller's clock reads a second before the report it is asked about.
    let (_view, cx) = cx.add_window_view(|_, _| Harness {
        detail,
        link: Link::Current,
        name: "Ellis",
        now_ms: OBSERVED_MS - 1_000,
    });
    cx.simulate_resize(size(px(420.), px(320.)));
    cx.simulate_accessibility_activation();
    draw(cx);
    draw(cx);
    let tree = drawn_tree(cx);

    named(&tree, &fl!("briefing-row-age-unstated"));
    named(
        &tree,
        &fl!(
            "briefing-detail-change",
            status = fl!("sidebar-status-working"),
            reported = fl!("briefing-row-age-unstated")
        ),
    );
}

#[gpui::test]
fn drawing_a_detail_marks_nothing_reviewed(cx: &mut TestAppContext) {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let detail = prepared(&records, &roster, "w1:p1");
    assert_eq!(detail.catchup().changes().len(), 1);

    with_drawn(cx, harness(detail.clone(), Link::Current, "Ellis"), |_| {});

    // Drawing the detail is not the person's mark: the same prepared detail
    // still shows the fact, and a detail prepared after the drawing lists it as
    // unread exactly as before.
    assert_eq!(detail.catchup().changes().len(), 1);
    let after = prepared(&records, &roster, "w1:p1");
    assert_eq!(
        after.catchup().changes().len(),
        1,
        "a drawn detail is not a read one"
    );
    assert!(after.catchup().unknown().is_empty());
    assert!(!after.catchup().is_quiet());
}

#[gpui::test]
fn a_long_right_to_left_name_is_announced_whole_in_a_narrow_detail_with_no_history(
    cx: &mut TestAppContext,
) {
    // No history was observed into these records, so the detail states a gap
    // beside a name wider than its heading.
    let records = Records::default();
    let roster = published(
        &local(),
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Idle, 3)]),
    );
    let detail = prepared(&records, &roster, "w1:p1");
    let (_view, cx) = cx.add_window_view(|_, _| harness(detail, Link::Current, LONG_RTL_NAME));
    cx.simulate_resize(size(px(800.), px(320.)));
    cx.simulate_accessibility_activation();
    draw(cx);
    draw(cx);
    let wide = cx
        .debug_bounds("briefing-detail-heading")
        .unwrap_or_else(|| panic!("the heading is drawn"));

    // The window narrows to 220 px: the heading keeps its one-line height and
    // fits the window, so a long name is cut inside the heading rather than
    // wrapped or pushing it wider.
    cx.simulate_resize(size(px(220.), px(320.)));
    draw(cx);
    draw(cx);
    let heading = cx
        .debug_bounds("briefing-detail-heading")
        .unwrap_or_else(|| panic!("the heading is drawn at a narrow width"));
    assert!(
        heading.size.width <= px(220.) + px(1.),
        "a long name widens the detail heading: {heading:?}"
    );
    assert_eq!(
        heading.size.height, wide.size.height,
        "the right-to-left name wraps the heading instead of being cut on one line"
    );

    let tree = drawn_tree(cx);
    let group = named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = LONG_RTL_NAME,
            status = fl!("briefing-attention-idle")
        ),
    );
    assert_eq!(group["aria"]["role"], "Group");
    named(&tree, &fl!("briefing-detail-no-record"));
    assert!(
        cx.debug_bounds("briefing-detail-no-record").is_some(),
        "a gap is stated rather than hidden"
    );
    assert!(
        cx.debug_bounds("briefing-detail-quiet").is_none(),
        "an empty record is not a quiet interval"
    );
    for node in nodes(&tree) {
        let Some(label) = node["aria"]["label"].as_str() else {
            continue;
        };
        for key in ["w1:p1", "boot-v1"] {
            assert!(!label.contains(key), "{label} reads out {key}");
        }
    }
}

#[gpui::test]
fn a_retained_detail_of_a_long_name_keeps_its_facts_inside_a_narrow_window(
    cx: &mut TestAppContext,
) {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 11)]),
    );
    let detail = prepared(&records, &roster, "w1:p1");
    let (_view, cx) = cx.add_window_view(|_, _| harness(detail, Link::Retained, LONG_RTL_NAME));
    cx.simulate_resize(size(px(220.), px(320.)));
    cx.simulate_accessibility_activation();
    draw(cx);
    draw(cx);

    let heading = cx
        .debug_bounds("briefing-detail-heading")
        .unwrap_or_else(|| panic!("the heading is drawn"));
    assert!(
        heading.size.width <= px(220.) + px(1.),
        "a retained long-name heading is wider than the window: {heading:?}"
    );
    let tree = drawn_tree(cx);
    let group = named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = LONG_RTL_NAME,
            status = fl!("briefing-attention-waiting")
        ),
    );
    assert_eq!(group["aria"]["role"], "Group");
    named(&tree, &fl!("briefing-retained"));
    assert!(
        cx.debug_bounds("briefing-detail-retained").is_some(),
        "a stale detail says its facts are the last report"
    );
    // The one fact the daemon reported is still drawn beside the retained
    // state, in the row's own words and age.
    named(
        &tree,
        &fl!(
            "briefing-detail-change",
            status = fl!("sidebar-status-blocked"),
            reported = fl!("briefing-row-age", age = ago::text(120))
        ),
    );
    for node in nodes(&tree) {
        let Some(label) = node["aria"]["label"].as_str() else {
            continue;
        };
        for key in ["w1:p1", "boot-v1"] {
            assert!(!label.contains(key), "{label} reads out {key}");
        }
    }
}
