//! The metric keeps the ink, the sizes and the ending its caller asks for, and
//! takes a narrow width the way that caller chose.

use super::*;
use core::prelude::v1::test;
use spaceport_settings::Theme;
use spaceport_settings::contrast::{Contrast, ratio};

/// The width every measured metric is given: narrow enough that a long number
/// and a long detail have to meet the edge.
const NARROW: f32 = 120.;

/// The style an element carries.
fn style(build: impl FnOnce(StyleRefinement) -> StyleRefinement) -> StyleRefinement {
    build(StyleRefinement::default())
}

/// The style a drawn element carries.
fn drawn<E: Styled>(mut element: E) -> StyleRefinement {
    element.style().clone()
}

/// The ink a drawn line paints its text, as packed RGB.
fn painted(mut line: Div) -> u32 {
    let color = line
        .text_style()
        .color
        .unwrap_or_else(|| panic!("a metric line paints its text"))
        .to_rgb();
    [color.r, color.g, color.b]
        .into_iter()
        .fold(0, |packed, channel| {
            (packed << 8) | (channel * 255.).round() as u32
        })
}

/// A line of small text, as both screens draw one.
fn line(text: &str) -> Part<'_> {
    Part {
        color: 0x9a9a9a,
        size: 12.,
        text,
        weight: FontWeight::NORMAL,
    }
}

/// The number both screens draw.
fn number(text: &str) -> Part<'_> {
    Part {
        color: 0xd8dee9,
        size: 21.,
        text,
        weight: FontWeight::SEMIBOLD,
    }
}

/// A square mark, as the Devices totals' status dot is.
fn dot(size: f32) -> AnyElement {
    div()
        .flex_none()
        .size(px(size))
        .rounded_full()
        .bg(rgb(0xff79c6))
        .into_any_element()
}

#[test]
fn a_line_keeps_the_size_weight_and_ink_its_caller_asked_for() {
    assert_eq!(
        drawn(number("42").draw()),
        style(|part| part
            .text_size(px(21.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(0xd8dee9)))
    );
}

#[test]
fn a_detail_line_wraps_or_stops_at_the_edge_as_its_caller_chose() {
    let small = |detail: StyleRefinement| {
        detail
            .text_size(px(12.))
            .font_weight(FontWeight::NORMAL)
            .text_color(rgb(0x9a9a9a))
    };
    assert_eq!(drawn(Detail::Wrap(line("2 of 5")).draw()), style(small));
    assert_eq!(
        drawn(Detail::Truncate(line("2 of 5")).draw()),
        style(|detail| small(detail).truncate())
    );
}

#[test]
fn a_metric_stacks_its_lines_with_the_callers_gap() {
    assert_eq!(
        drawn(metric(Metric {
            detail: Some(Detail::Wrap(line("last run"))),
            gap: 3.,
            label: line("Build time"),
            mark: None,
            value: number("42"),
        })),
        style(|stack| stack.flex().flex_col().gap(px(3.)))
    );
}

#[test]
fn the_callers_inks_keep_their_contrast_on_the_surface_under_them() {
    for &name in Theme::BUILTIN_NAMES {
        for contrast in [Contrast::Standard, Contrast::High] {
            let theme = Theme::builtin(name)
                .unwrap_or_else(|| panic!("missing {name}"))
                .with_contrast(contrast);
            // The number is body text: the Devices totals draw the theme's
            // foreground and a chat card inks its accent to 4.5 (checked where
            // the accent is chosen). The label and the detail are dimmer, at
            // the theme's own mark ratio.
            for (color, least) in [
                (theme.foreground, 4.5),
                (theme.subtext(), contrast.mark_ratio()),
            ] {
                let drawn = painted(
                    Part {
                        color,
                        ..number("3")
                    }
                    .draw(),
                );
                let (wanted, got) = (ratio(color, theme.surface), ratio(drawn, theme.surface));
                assert!(
                    wanted >= least,
                    "{name} {contrast:?}: {color:06x} is {wanted} on {:06x}",
                    theme.surface
                );
                assert!(
                    (got - wanted).abs() < 0.01,
                    "{name} {contrast:?}: {drawn:06x} painted for {color:06x}"
                );
            }
        }
    }
}

/// What one measured metric shows, rebuilt on every frame.
#[derive(Clone, Copy)]
struct Case {
    ending: Ending,
    id: &'static str,
    mark: Option<f32>,
    value: &'static str,
}

/// How a case's detail line ends, or that the case has none.
#[derive(Clone, Copy)]
enum Ending {
    Cut(&'static str),
    None,
    Wrapped(&'static str),
}

struct Harness {
    cases: Vec<Case>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .children(self.cases.iter().map(|case| {
                let detail = match case.ending {
                    Ending::Cut(text) => Some(Detail::Truncate(line(text))),
                    Ending::None => None,
                    Ending::Wrapped(text) => Some(Detail::Wrap(line(text))),
                };
                let id = case.id;
                div()
                    .debug_selector(move || id.to_string())
                    .w(px(NARROW))
                    .child(metric(Metric {
                        detail,
                        gap: 3.,
                        label: line("Build time"),
                        mark: case.mark.map(dot),
                        value: number(case.value),
                    }))
            }))
    }
}

/// Refresh and draw one frame.
fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

/// The room each case took, in the order they were given.
fn rooms<const N: usize>(cx: &mut TestAppContext, cases: [Case; N]) -> [Bounds<Pixels>; N] {
    let ids = cases.map(|case| case.id);
    let (_, window) = cx.add_window_view(move |_, _| Harness {
        cases: cases.to_vec(),
    });
    draw(window);
    draw(window);
    core::array::from_fn(|index| {
        let id = ids[index];
        window
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
    })
}

#[gpui::test]
fn a_metric_without_a_detail_line_ends_at_the_number(cx: &mut TestAppContext) {
    let [bare, with_detail] = rooms(
        cx,
        [
            Case {
                ending: Ending::None,
                id: "bare",
                mark: None,
                value: "42",
            },
            Case {
                ending: Ending::Wrapped("last run"),
                id: "with-detail",
                mark: None,
                value: "42",
            },
        ],
    );
    assert_eq!(bare.size.width, px(NARROW));
    // More than the gap: the detail line itself took room, and without one
    // nothing does.
    assert!(
        with_detail.size.height - bare.size.height > px(3.),
        "{with_detail:?} {bare:?}"
    );
}

#[gpui::test]
fn a_long_number_wraps_inside_a_narrow_metric(cx: &mut TestAppContext) {
    let [short, long] = rooms(
        cx,
        [
            Case {
                ending: Ending::None,
                id: "short",
                mark: None,
                value: "42",
            },
            Case {
                ending: Ending::None,
                id: "long",
                mark: None,
                value: "125 130 999 250 400 12 34 56 78 90",
            },
        ],
    );
    assert!(long.size.height > short.size.height, "{long:?} {short:?}");
    assert_eq!(long.size.width, px(NARROW));
}

#[gpui::test]
fn a_cut_detail_stays_one_line_where_a_wrapped_one_grows(cx: &mut TestAppContext) {
    let [cut, cut_short, wrapped, wrapped_short] = rooms(
        cx,
        [
            Case {
                ending: Ending::Cut("2 of 5 agents reporting from five devices"),
                id: "cut",
                mark: None,
                value: "3",
            },
            Case {
                ending: Ending::Cut("2 of 5"),
                id: "cut-short",
                mark: None,
                value: "3",
            },
            Case {
                ending: Ending::Wrapped("2 of 5 agents reporting from five devices"),
                id: "wrapped",
                mark: None,
                value: "3",
            },
            Case {
                ending: Ending::Wrapped("2 of 5"),
                id: "wrapped-short",
                mark: None,
                value: "3",
            },
        ],
    );
    assert_eq!(cut.size.height, cut_short.size.height);
    assert!(
        wrapped.size.height > wrapped_short.size.height,
        "{wrapped:?} {wrapped_short:?}"
    );
}

#[gpui::test]
fn a_mark_draws_inside_the_number_line_without_resizing_it(cx: &mut TestAppContext) {
    let [bare, small, tall] = rooms(
        cx,
        [
            Case {
                ending: Ending::None,
                id: "bare",
                mark: None,
                value: "3",
            },
            Case {
                ending: Ending::None,
                id: "small",
                mark: Some(7.),
                value: "3",
            },
            Case {
                ending: Ending::None,
                id: "tall",
                mark: Some(40.),
                value: "3",
            },
        ],
    );
    // A dot shorter than the number's line leaves the metric's height alone.
    assert_eq!(small.size.height, bare.size.height);
    assert!(tall.size.height > bare.size.height, "{tall:?} {bare:?}");
}
