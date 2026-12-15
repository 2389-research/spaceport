//! The Devices totals draw the shared metric: each agent state's label above
//! its number, the state's mark beside that number, and the detail below.

use super::*;
use gpui::{Bounds, Pixels, Quad, Rgba, px, rgb, size};
use spaceport_client::protocol::AgentStatus;

/// The side of the status dot the totals and the sidebar draw.
const DOT: f32 = 7.;

/// Every state whose total carries a mark; the online total has none.
const MARKED: [AgentStatus; 4] = [
    AgentStatus::Working,
    AgentStatus::Blocked,
    AgentStatus::Idle,
    AgentStatus::Unknown,
];

/// The scale the frame paints at: painted bounds are scaled, drawn bounds not.
fn scale(cx: &mut VisualTestContext) -> f32 {
    cx.update(|window, _| window.scale_factor())
}

/// The status dots painted inside `panel`: the totals' marks, and nothing else
/// of their size.
fn dots(cx: &mut VisualTestContext, panel: Bounds<Pixels>) -> Vec<Quad> {
    let scale = scale(cx);
    let inside = panel.scale(scale);
    let side = px(DOT).scale(scale);
    cx.update(|window, _| {
        window
            .painted_quads()
            .into_iter()
            .filter(|quad| {
                inside.contains(&quad.bounds.center())
                    && (quad.bounds.size.width - side).0.abs() <= 0.5
                    && (quad.bounds.size.height - side).0.abs() <= 0.5
            })
            .collect()
    })
}

/// Whether `dot` paints `color` as its fill or as its border.
fn paints(dot: &Quad, color: u32) -> bool {
    let want = rgb(color);
    dot.background
        .as_solid()
        .is_some_and(|fill| close(Rgba::from(fill), want))
        || close(Rgba::from(dot.border_color), want)
}

/// Whether `dot` fills its middle: idle's dot is a ring, the rest are solid.
fn filled(dot: &Quad) -> bool {
    dot.background.as_solid().is_some_and(|fill| fill.a > 0.5)
}

/// `got` is `want`, within a couple of 8-bit steps.
fn close(got: Rgba, want: Rgba) -> bool {
    let near = |left: f32, right: f32| (left - right).abs() <= 2. / 255.;
    near(got.r, want.r) && near(got.g, want.g) && near(got.b, want.b) && near(got.a, want.a)
}

#[gpui::test]
fn the_totals_put_each_states_mark_beside_its_number(cx: &mut gpui::TestAppContext) {
    let (view, cx) = window(cx);
    cx.simulate_resize(size(px(1400.), px(900.)));
    open(&view, cx);
    let panel = cx.debug_bounds("devices-totals").expect("the totals");
    let viewport = cx.debug_bounds("devices-tab").expect("the overview's tab");
    assert!(
        viewport.contains(&panel.origin) && panel.bottom() <= viewport.bottom(),
        "the totals show in the overview: {panel:?} in {viewport:?}"
    );
    let scale = scale(cx);
    let colors = view.read_with(cx, |view, cx| {
        let look = view.overview_look(cx);
        MARKED.map(|status| (status, look.status(status)))
    });
    let dots = dots(cx, panel);
    // Every state that carries a mark draws one, and the online total, which
    // has none, leaves the panel without another.
    assert_eq!(dots.len(), colors.len(), "the totals' marks: {dots:?}");
    let middle = panel.scale(scale).center().y;
    let slack = px(1.).scale(scale).0;
    for (status, color) in colors {
        let marks: Vec<&Quad> = dots.iter().filter(|dot| paints(dot, color)).collect();
        assert_eq!(marks.len(), 1, "{status:?} draws one mark in {dots:?}");
        // The sidebar's idle dot is a ring; the states with work are solid.
        assert_eq!(filled(marks[0]), status != AgentStatus::Idle, "{status:?}");
        // The label and the detail draw at one size, so the number's line —
        // and the mark centered with it — is the middle of the metric, and
        // every total's mark shares that line.
        let mark = marks[0].bounds.center().y;
        assert!(
            (mark - middle).0.abs() <= slack,
            "{status:?}'s mark is centered on its number at {mark:?} in {panel:?}"
        );
    }
}
