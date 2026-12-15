//! The Devices totals draw the shared metric: each agent state's label above
//! its number, the state's mark beside that number, and the detail below.

use super::*;
use gpui::{Bounds, Hsla, Pixels, Quad, Rgba, ScaledPixels, px, rgb, size};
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

/// One status dot as the frame painted it: a rounded outline paints one quad
/// per side, and every quad of a dot shares its bounds.
#[derive(Debug)]
struct Dot(Vec<Quad>);

impl Dot {
    /// The line the dot centers on.
    fn line(&self) -> ScaledPixels {
        self.0[0].bounds.center().y
    }

    /// Whether the dot paints `color`, as the fill of its middle or as its
    /// outline.
    fn paints(&self, color: u32) -> bool {
        let want = rgb(color);
        let same = |color: Hsla| close(Rgba::from(color), want);
        self.0
            .iter()
            .all(|quad| quad.background.as_solid().is_some_and(same) || same(quad.border_color))
    }

    /// Whether the dot fills its middle: idle's dot is a ring, the rest are
    /// solid.
    fn filled(&self) -> bool {
        let middle = self.0[0].bounds.center();
        self.0.iter().any(|quad| {
            quad.background.as_solid().is_some_and(|fill| fill.a > 0.5)
                && quad.content_mask.bounds.contains(&middle)
        })
    }
}

/// The status dots painted inside `panel`: the totals' marks, and nothing else
/// of their size.
fn dots(cx: &mut VisualTestContext, panel: Bounds<Pixels>) -> Vec<Dot> {
    let scale = scale(cx);
    let inside = panel.scale(scale);
    let side = px(DOT).scale(scale);
    let quads: Vec<Quad> = cx.update(|window, _| {
        window
            .painted_quads()
            .into_iter()
            .filter(|quad| {
                inside.contains(&quad.bounds.center())
                    && (quad.bounds.size.width - side).0.abs() <= 0.5
                    && (quad.bounds.size.height - side).0.abs() <= 0.5
            })
            .collect()
    });
    let mut dots: Vec<Dot> = Vec::new();
    for quad in quads {
        match dots.iter_mut().find(|dot| dot.0[0].bounds == quad.bounds) {
            Some(dot) => dot.0.push(quad),
            None => dots.push(Dot(vec![quad])),
        }
    }
    dots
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
        let marks: Vec<&Dot> = dots.iter().filter(|dot| dot.paints(color)).collect();
        assert_eq!(marks.len(), 1, "{status:?} draws one mark in {dots:?}");
        // The sidebar's idle dot is a ring; the states with work are solid.
        assert_eq!(marks[0].filled(), status != AgentStatus::Idle, "{status:?}");
        // The label and the detail draw at one size, so the number's line —
        // and the mark centered with it — is the middle of the metric, and
        // every total's mark shares that line.
        let mark = marks[0].line();
        assert!(
            (mark - middle).0.abs() <= slack,
            "{status:?}'s mark is centered on its number at {mark:?} in {panel:?}"
        );
    }
}
