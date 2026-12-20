// ABOUTME: Pins the plain painter through the real text shaping: the plate, the mark box and the list.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{SharedString, TestAppContext, TextRun, Window, div, prelude::*, px, rgb, size};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::FontConfig;

/// The size every part is measured and drawn at.
const TEXT_SIZE: f32 = 12.;

/// One badge on an empty plate, drawn where the measure step placed it.
struct Badge {
    placement: measure::Placement,
}

impl Render for Badge {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let config = crate::config::Config::default();
        let theme = crate::config::Theme::default();
        let ink = Ink {
            accent: gpui::rgb(theme.active),
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: TEXT_SIZE,
            theme: &theme,
        };
        div()
            .relative()
            .size_full()
            .child(paint::badge(&self.placement, &ink))
    }
}

/// The width `text` takes as the window shapes it in `face` at `at`: the face
/// the painter draws it in, so the measure step and the painter read the same
/// metrics.
fn shaped(window: &Window, face: &FontConfig, text: &str, at: f32) -> f32 {
    let font = spaceport_widgets::fonts::font_for(face);
    window
        .text_system()
        .shape_line(
            SharedString::from(text.to_owned()),
            px(at),
            &[TextRun {
                len: text.len(),
                font,
                color: rgb(0xffffff).into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            }],
            None,
        )
        .width
        .as_f32()
}

/// The debug selector one part of a display list is read back by.
fn selector(role: Role) -> &'static str {
    match role {
        Role::Code => "identity-code",
        Role::Host => "identity-host",
        Role::Initials => "identity-initials",
        Role::Ordinal => "identity-ordinal",
    }
}

#[gpui::test]
fn both_densities_draw_inside_the_plate_they_measured(cx: &mut TestAppContext) {
    let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    let usable = Rect::new(0., 0., 800., 600.);
    for density in [Density::Expanded, Density::Tab] {
        let (view, cx) = cx.add_window_view(|window, _| {
            let face = crate::config::Config::default().terminal;
            let run = |text: &str, at: f32| shaped(window, &face, text, at);
            let placement = place(
                &identity,
                &Inputs {
                    advance: &run,
                    obstacles: &[],
                    rtl: false,
                    start: density,
                    text_size: TEXT_SIZE,
                    usable,
                },
            )
            .unwrap();
            Badge { placement }
        });
        cx.simulate_resize(size(px(800.), px(600.)));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let placed = view.read_with(cx, |badge, _| badge.placement.clone());
        let plate = cx.debug_bounds("identity-badge").unwrap();
        assert_eq!(plate.left(), px(placed.rect.left), "{density:?}");
        assert_eq!(plate.top(), px(placed.rect.top), "{density:?}");
        assert_eq!(plate.size.width, px(placed.rect.width()), "{density:?}");
        assert_eq!(plate.size.height, px(placed.rect.height()), "{density:?}");
        // The mark's box is the rectangle the treatment's art is clipped to.
        let mark = cx.debug_bounds("identity-mark").unwrap();
        assert_eq!(mark.size.width, px(placed.mask.width()), "{density:?}");
        assert_eq!(mark.size.height, px(placed.mask.height()), "{density:?}");
        assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
        assert!(mark.top() >= plate.top() && mark.bottom() <= plate.bottom());
        // Every part the measure step fitted is drawn, and ends inside the
        // plate: a part the painter drops is a failure, not a skip.
        for part in &placed.display.line {
            let selector = selector(part.role);
            let drawn = cx
                .debug_bounds(selector)
                .unwrap_or_else(|| panic!("{density:?}: {selector} is not drawn"));
            assert!(
                drawn.left() >= plate.left() && drawn.right() <= plate.right(),
                "{density:?}: {selector} at {drawn:?} spills past {plate:?}"
            );
            assert!(
                drawn.top() >= plate.top() && drawn.bottom() <= plate.bottom(),
                "{density:?}: {selector} at {drawn:?} spills past {plate:?}"
            );
        }
        if placed.display.project.is_some() {
            let project = cx
                .debug_bounds("identity-project")
                .expect("the expanded plate draws its project line");
            assert!(project.left() >= plate.left() && project.right() <= plate.right());
            assert!(project.top() >= plate.top() && project.bottom() <= plate.bottom());
        }
    }
}
