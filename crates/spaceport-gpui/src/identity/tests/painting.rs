// ABOUTME: Pins Callsign's painter through the real text shaping: plate, mark box, drawn sign and list.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use crate::identity::{orrery, silk, sprite, waybill};
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Pixels, Rgba, TestAppContext, VisualTestContext, Window, div, prelude::*, px, rgb, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// The size every part is measured and drawn at.
const TEXT_SIZE: f32 = 12.;

/// One badge on an empty plate, drawn where the measure step placed it, in one
/// colour mode.
struct Badge {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02).
    animates: bool,
    color_mode: ColorMode,
    placement: measure::Placement,
}

impl Render for Badge {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let config = crate::config::Config::default();
        let theme = crate::config::Theme::default();
        let ink = Ink {
            color_mode: self.color_mode,
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: TEXT_SIZE,
            theme: &theme,
            opaque: false,
            tint: Tint::Theme,
            animates: self.animates,
        };
        div()
            .relative()
            .size_full()
            .child(paint::badge(&self.placement, None, &[], &ink))
    }
}

/// The debug selector one part of a display list is read back by.
fn selector(role: Role) -> &'static str {
    match role {
        Role::Code => "identity-code",
        Role::Host => "identity-host",
        Role::Initials => "identity-initials",
        Role::Ordinal => "identity-ordinal",
        Role::Project => "identity-project",
    }
}

#[gpui::test]
fn both_densities_draw_inside_the_plate_they_measured(cx: &mut TestAppContext) {
    let usable = Rect::new(0., 0., 800., 600.);
    for density in [Density::Expanded, Density::Tab] {
        let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
        let (view, cx) = cx.add_window_view(move |window, _| {
            let config = crate::config::Config::default();
            let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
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
            Badge {
                animates: false,
                color_mode: ColorMode::Full,
                placement,
            }
        });
        cx.simulate_resize(size(px(800.), px(600.)));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let placed = view.read_with(cx, |badge, _| badge.placement.clone());
        let plate = cx
            .debug_bounds("identity-badge")
            .unwrap_or_else(|| panic!("{density:?}: no plate is drawn"));
        // Shapes round to device pixels, so a plate placed from a shaped
        // width can sit a fraction of a pixel off its measured edge.
        let close = |left: Pixels, right: f32| (f32::from(left) - right).abs() <= 0.5;
        assert!(close(plate.left(), placed.rect.left), "{density:?}");
        assert!(close(plate.top(), placed.rect.top), "{density:?}");
        assert!(close(plate.size.width, placed.rect.width()), "{density:?}");
        assert!(
            close(plate.size.height, placed.rect.height()),
            "{density:?}"
        );
        // The mark's box is the rectangle the sign is clipped to, and the sign's
        // own element lies inside it.
        let mark = cx
            .debug_bounds("identity-mark")
            .unwrap_or_else(|| panic!("{density:?}: no mark is drawn"));
        assert_eq!(mark.size.width, px(placed.mask.width()), "{density:?}");
        assert_eq!(mark.size.height, px(placed.mask.height()), "{density:?}");
        assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
        assert!(mark.top() >= plate.top() && mark.bottom() <= plate.bottom());
        // The sign canvas is drawn inside the mark box. Its bounds are the box
        // by construction (an absolute fill inside the mask div); the fitted
        // geometry itself is pinned headless in tests/marks.rs.
        let sign = cx
            .debug_bounds("identity-sign")
            .unwrap_or_else(|| panic!("{density:?}: the sign is not drawn"));
        assert!(sign.left() >= mark.left() && sign.right() <= mark.right());
        assert!(sign.top() >= mark.top() && sign.bottom() <= mark.bottom());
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

#[gpui::test]
fn mono_draws_the_same_mark_box_and_sign(cx: &mut TestAppContext) {
    // The colour mode re-derives colour and moves nothing structural: the mark
    // box and the sign stand at the same place in every mode.
    let usable = Rect::new(0., 0., 800., 600.);
    let mut drawn: Vec<(Density, ColorMode, Bounds<Pixels>, Bounds<Pixels>)> = Vec::new();
    for density in [Density::Expanded, Density::Tab] {
        for color_mode in [ColorMode::Full, ColorMode::Monochrome] {
            let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
            let (_, cx) = cx.add_window_view(move |window, _| {
                let config = crate::config::Config::default();
                let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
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
                Badge {
                    animates: false,
                    color_mode,
                    placement,
                }
            });
            cx.simulate_resize(size(px(800.), px(600.)));
            cx.update(|window, cx| window.draw(cx).clear(cx));
            let mark = cx
                .debug_bounds("identity-mark")
                .unwrap_or_else(|| panic!("{density:?} in {color_mode:?}: no mark box is drawn"));
            let sign = cx
                .debug_bounds("identity-sign")
                .unwrap_or_else(|| panic!("{density:?} in {color_mode:?}: no sign is drawn"));
            drawn.push((density, color_mode, mark, sign));
        }
    }
    for density in [Density::Expanded, Density::Tab] {
        let found = |mode: ColorMode| {
            drawn
                .iter()
                .find(|(found, mode_found, ..)| *found == density && *mode_found == mode)
                .map(|(.., mark, sign)| (*mark, *sign))
                .unwrap()
        };
        let (full_mark, full_sign) = found(ColorMode::Full);
        let (mono_mark, mono_sign) = found(ColorMode::Monochrome);
        assert_eq!(mono_mark, full_mark, "{density:?}");
        assert_eq!(mono_sign, full_sign, "{density:?}");
    }
}

/// The sign is fitted to the box the canvas covers, not to the pane's corner of
/// the frame: a GPUI path is painted in window coordinates, so a badge mounted
/// at the focused pane's corner would otherwise draw its mark at the window's
/// own upper left, on top of the first pane's cells (LY-01).
#[::std::prelude::v1::test]
fn the_sign_is_fitted_to_the_box_the_canvas_covers() {
    use gpui::{Bounds, point, size};
    let mask = Rect::new(519., 26.5, 49., 49.);
    // The mark box as the badge mounts it in a pane whose cells start 40 px in
    // and 8 px down.
    let bounds = Bounds::new(point(px(40.), px(8.)), size(px(49.), px(49.)));
    assert_eq!(paint::mask_at(bounds, mask), Rect::new(40., 8., 49., 49.));
    // The canvas's own size is the mask's, so nothing is stretched.
    let placed = paint::mask_at(bounds, mask);
    assert_eq!(placed.width(), mask.width());
    assert_eq!(placed.height(), mask.height());
}

/// Waybill's ticket and folded tab in the real painter: the measured plate, the
/// punched symbol at the mask box, the 88 px stub right of the seam with its
/// ordinal and barcode, and the folded tab with no stub.
#[gpui::test]
fn waybill_draws_the_ticket_the_stub_and_the_folded_tab(cx: &mut TestAppContext) {
    let treatment = Treatment::new(2).unwrap();
    for density in [Density::Expanded, Density::Tab] {
        let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
            .at_treatment(treatment);
        draw_waybill(cx, identity, density);
    }
    assert_waybill_empty_slot(cx, treatment);
}

/// Draws one Waybill badge at `density` and checks its plate, symbol box and
/// fitted parts, then the density's own stub or tab.
fn draw_waybill(cx: &mut TestAppContext, identity: state::Commit, density: Density) {
    let usable = Rect::new(0., 0., 800., 600.);
    let (view, cx) = cx.add_window_view(move |window, _| {
        let config = crate::config::Config::default();
        let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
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
        Badge {
            animates: false,
            color_mode: ColorMode::Full,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |badge, _| badge.placement.clone());
    let plate = cx
        .debug_bounds("identity-badge")
        .unwrap_or_else(|| panic!("{density:?}: no plate is drawn"));
    let close = |left: Pixels, right: f32| (f32::from(left) - right).abs() <= 0.5;
    assert!(close(plate.left(), placed.rect.left), "{density:?}");
    assert!(close(plate.top(), placed.rect.top), "{density:?}");
    assert!(close(plate.size.width, placed.rect.width()), "{density:?}");
    assert!(
        close(plate.size.height, placed.rect.height()),
        "{density:?}"
    );
    // The punched symbol box is the measured mask, inside the plate; the
    // plate's 1 px border insets every child by that pixel.
    const BORDER: f32 = 1.;
    let mark = cx
        .debug_bounds("identity-mark")
        .unwrap_or_else(|| panic!("{density:?}: no symbol box is drawn"));
    assert_eq!(mark.size.width, px(placed.mask.width()), "{density:?}");
    assert_eq!(mark.size.height, px(placed.mask.height()), "{density:?}");
    assert!(
        close(mark.left(), placed.mask.left + BORDER),
        "{density:?}: {mark:?} against {:?}",
        placed.mask
    );
    assert!(
        close(mark.top(), placed.mask.top + BORDER),
        "{density:?}: {mark:?} against {:?}",
        placed.mask
    );
    assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
    assert!(mark.top() >= plate.top() && mark.bottom() <= plate.bottom());
    assert_symbol_box_not_tiled(cx, &placed, mark, density);
    let sign = cx
        .debug_bounds("identity-sign")
        .unwrap_or_else(|| panic!("{density:?}: the die cut is drawn"));
    assert!(sign.left() >= mark.left() && sign.right() <= mark.right());
    assert!(sign.top() >= mark.top() && sign.bottom() <= mark.bottom());
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{density:?}: {selector} is not drawn"));
        assert!(drawn.left() >= plate.left() && drawn.right() <= plate.right());
        assert!(drawn.top() >= plate.top() && drawn.bottom() <= plate.bottom());
    }
    match density {
        Density::Expanded => check_expanded_stub(cx, plate, &placed.rect),
        Density::Tab => check_folded_tab(cx, plate, mark),
    }
}

/// The expanded ticket's stub, its ordinal and barcode, and the main zone
/// staying left of the seam.
fn check_expanded_stub(cx: &mut VisualTestContext, plate: Bounds<Pixels>, rect: &Rect) {
    const BORDER: f32 = 1.;
    let close = |left: Pixels, right: f32| (f32::from(left) - right).abs() <= 0.5;
    let stub = cx
        .debug_bounds("identity-stub")
        .expect("Waybill's expanded plate draws its stub");
    assert_eq!(stub.size.width, px(waybill::STUB));
    assert!(stub.left() >= plate.left() && stub.right() <= plate.right());
    assert!(stub.top() >= plate.top() && stub.bottom() <= plate.bottom());
    assert!(
        close(stub.right(), rect.right - BORDER),
        "{stub:?} against {rect:?}"
    );
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the stub draws the two-digit ordinal");
    let barcode = cx
        .debug_bounds("identity-barcode")
        .expect("the stub draws the barcode");
    for inside in [ordinal, barcode] {
        assert!(
            inside.left() >= stub.left() && inside.right() <= stub.right(),
            "{inside:?} spills past {stub:?}"
        );
        assert!(
            inside.top() >= stub.top() && inside.bottom() <= stub.bottom(),
            "{inside:?} spills past {stub:?}"
        );
    }
    let project = cx
        .debug_bounds("identity-project")
        .expect("the project line");
    let host = cx.debug_bounds("identity-host").expect("the host line");
    for main in [project, host] {
        assert!(
            main.right() <= stub.left(),
            "{main:?} came past the seam at {stub:?}"
        );
    }
}

/// The folded tab: no stub, the 20 px die cut and the literal ordinal in the
/// line.
fn check_folded_tab(cx: &mut VisualTestContext, plate: Bounds<Pixels>, mark: Bounds<Pixels>) {
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "the folded tab drops the stub"
    );
    assert_eq!(mark.size.width, px(waybill::TAB.mark));
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the tab keeps its literal ordinal");
    assert!(ordinal.left() >= plate.left() && ordinal.right() <= plate.right());
}

/// A workspace that holds every slot has no die cut and no barcode, while the
/// ticket and its text stay.
fn assert_waybill_empty_slot(cx: &mut TestAppContext, treatment: Treatment) {
    let usable = Rect::new(0., 0., 800., 600.);
    let mut identity =
        commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (_, cx) = cx.add_window_view(move |window, _| {
        let config = crate::config::Config::default();
        let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
        let placement = place(
            &identity,
            &Inputs {
                advance: &run,
                obstacles: &[],
                rtl: false,
                start: Density::Expanded,
                text_size: TEXT_SIZE,
                usable,
            },
        )
        .unwrap();
        Badge {
            animates: false,
            color_mode: ColorMode::Full,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(
        cx.debug_bounds("identity-sign").is_none(),
        "no accepted slot draws no die cut"
    );
    assert!(
        cx.debug_bounds("identity-barcode").is_none(),
        "no accepted slot draws no barcode"
    );
    assert!(cx.debug_bounds("identity-host").is_some());
}

/// The symbol box is never filled with a stock tile of its own: in the folded
/// tab the reverse die cut reveals the tab ground, not a square of stock (PRD
/// §27), so no solid quad carrying the stock colour is painted at the mark box.
fn assert_symbol_box_not_tiled(
    cx: &mut VisualTestContext,
    placed: &measure::Placement,
    mark: Bounds<Pixels>,
    density: Density,
) {
    let stock = {
        let config = crate::config::Config::default();
        let theme = crate::config::Theme::default();
        let ink = Ink {
            color_mode: ColorMode::Full,
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: TEXT_SIZE,
            theme: &theme,
            opaque: false,
            tint: Tint::Theme,
            animates: false,
        };
        paint::reading(placed, &ink).stock
    };
    let tiled = cx.update(|window, _| {
        let scale = window.scale_factor();
        let wanted = mark.scale(scale);
        let slack = px(1.5).scale(scale);
        let close = |drawn: f32, want: f32| (drawn - want).abs() <= slack.0;
        let stock = rgb(stock);
        window.painted_quads().into_iter().any(|quad| {
            close(quad.bounds.origin.x.0, wanted.origin.x.0)
                && close(quad.bounds.origin.y.0, wanted.origin.y.0)
                && close(quad.bounds.size.width.0, wanted.size.width.0)
                && close(quad.bounds.size.height.0, wanted.size.height.0)
                && quad.background.as_solid().is_some_and(|colour| {
                    let got = Rgba::from(colour);
                    (got.r - stock.r).abs() <= 2. / 255.
                        && (got.g - stock.g).abs() <= 2. / 255.
                        && (got.b - stock.b).abs() <= 2. / 255.
                        && got.a > 0.5
                })
        })
    });
    assert!(
        !tiled,
        "{density:?}: the symbol box is filled with a stock tile"
    );
}

/// The other three cuts draw through the real painter too, in the expanded
/// ticket and the folded tab: the fixture rows whose dye gives C=1, C=2 and
/// C=3 at treatment 02 put the block with its knocked-out form, the side rails
/// and the horizontal rules in the symbol box. The folded tab is the path the
/// stock-tile guard in `draw_waybill` covers (PRD §27: a reverse cut reveals
/// the ticket ground).
#[gpui::test]
fn waybill_draws_the_reverse_block_and_rails_and_rules(cx: &mut TestAppContext) {
    let treatment = Treatment::new(2).unwrap();
    // Row 02 (dye 1), row 03 (dye 2) and row 05 (dye 3) read cuts 1, 2 and 3.
    for (index, expected) in [(1_usize, 1), (2, 2), (4, 3)] {
        for density in [Density::Expanded, Density::Tab] {
            let identity = commit(index, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
                .at_treatment(treatment);
            let cut = identity.art.inputs.expect("the fixture holds a slot").cut;
            assert_eq!(cut, expected, "row {:02} reads cut {cut}", index + 1);
            draw_waybill(cx, identity, density);
        }
    }
}

/// Orrery in the real painter: the measured dark sky, the orb box at the mask,
/// the sky and ring layers, and the words 143 px past the nose at both sizes.
#[gpui::test]
fn orrery_draws_the_sky_the_orb_and_the_rings(cx: &mut TestAppContext) {
    let treatment = Treatment::new(3).unwrap();
    for density in [Density::Expanded, Density::Tab] {
        let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
            .at_treatment(treatment);
        check_orrery(cx, identity, density);
    }
    assert_orrery_empty_slot(cx, treatment);
}

/// Draws one Orrery badge at `density` in `color_mode`, answering the placement,
/// the plate the window painted and the context its window is drawn in.
fn draw_orrery(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    let usable = Rect::new(0., 0., 800., 600.);
    let (view, cx) = cx.add_window_view(move |window, _| {
        let config = crate::config::Config::default();
        let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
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
        Badge {
            animates,
            color_mode,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |badge, _| badge.placement.clone());
    let plate = cx
        .debug_bounds("identity-badge")
        .unwrap_or_else(|| panic!("{density:?}: no plate is drawn"));
    (cx, placed, plate)
}

/// The Orrery plate, its orb box and its art layers at `density`.
fn check_orrery(cx: &mut TestAppContext, identity: state::Commit, density: Density) {
    let (cx, placed, plate) = draw_orrery(cx, identity, density, ColorMode::Full, false);
    let close = |left: Pixels, right: f32| (f32::from(left) - right).abs() <= 0.5;
    assert!(close(plate.left(), placed.rect.left), "{density:?}");
    assert!(close(plate.top(), placed.rect.top), "{density:?}");
    assert!(close(plate.size.width, placed.rect.width()), "{density:?}");
    assert!(
        close(plate.size.height, placed.rect.height()),
        "{density:?}"
    );
    // The orb's box is the mask the measure step returned, inside the plate's
    // 1 px border.
    const BORDER: f32 = 1.;
    let mark = cx
        .debug_bounds("identity-mark")
        .unwrap_or_else(|| panic!("{density:?}: no orb box is drawn"));
    assert_eq!(mark.size.width, px(placed.mask.width()), "{density:?}");
    assert_eq!(mark.size.height, px(placed.mask.height()), "{density:?}");
    assert!(
        close(mark.left(), placed.mask.left + BORDER),
        "{density:?}: {mark:?} against {:?}",
        placed.mask
    );
    assert!(
        close(mark.top(), placed.mask.top + BORDER),
        "{density:?}: {mark:?} against {:?}",
        placed.mask
    );
    assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
    // The globe is painted inside that box, and the sky and ring layers cover
    // the plate inside its border.
    let orb = cx
        .debug_bounds("identity-orb")
        .unwrap_or_else(|| panic!("{density:?}: the globe is not drawn"));
    assert!(orb.left() >= mark.left() && orb.right() <= mark.right());
    assert!(orb.top() >= mark.top() && orb.bottom() <= mark.bottom());
    for selector in ["identity-orrery", "identity-orrery-rings"] {
        let layer = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{density:?}: {selector} is not drawn"));
        assert_eq!(layer.size.width, plate.size.width - px(2.), "{selector}");
        assert_eq!(layer.size.height, plate.size.height - px(2.), "{selector}");
    }
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Orrery draws no stub"
    );
    // Every part the measure step fitted is drawn, inside the plate and past
    // the 143 px art zone in the expanded plate.
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{density:?}: {selector} is not drawn"));
        assert!(drawn.left() >= plate.left() && drawn.right() <= plate.right());
        assert!(drawn.top() >= plate.top() && drawn.bottom() <= plate.bottom());
        if density == Density::Expanded {
            assert!(
                f32::from(drawn.left()) >= placed.rect.left + orrery::TEXT_LEAD,
                "{selector} at {drawn:?} stands in the art zone"
            );
        }
    }
    if density == Density::Expanded {
        let project = cx
            .debug_bounds("identity-project")
            .expect("the expanded sky draws its project line");
        assert!(project.right() <= plate.right());
        assert!(
            f32::from(project.left()) >= placed.rect.left + orrery::TEXT_LEAD,
            "the project line stands in the art zone"
        );
    } else {
        let ordinal = cx
            .debug_bounds("identity-ordinal")
            .expect("the tab keeps its literal ordinal in the line");
        assert!(ordinal.left() >= mark.right(), "the words clear the orb");
    }
}

/// One colour mode's drawn Orrery: the plate, the orb box and the sky layer.
type DrawnOrrery = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);

/// The colour modes re-derive the plate's material and move nothing structural:
/// the plate, the orb box, the globe and the layers stand where they did.
#[gpui::test]
fn orrery_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    let treatment = Treatment::new(3).unwrap();
    let mut drawn: Vec<DrawnOrrery> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
            .at_treatment(treatment);
        let (cx, placed, plate) = draw_orrery(cx, identity, Density::Expanded, mode, false);
        let mark = cx
            .debug_bounds("identity-mark")
            .unwrap_or_else(|| panic!("{mode:?}: no orb box is drawn"));
        let sky = cx
            .debug_bounds("identity-orrery")
            .unwrap_or_else(|| panic!("{mode:?}: no sky is drawn"));
        assert_eq!(mark.size.width, px(placed.mask.width()), "{mode:?}");
        drawn.push((mode, plate, mark, sky));
    }
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let found = |want: ColorMode| {
            drawn
                .iter()
                .find(|(mode, ..)| *mode == want)
                .map(|(_, plate, mark, sky)| (*plate, *mark, *sky))
                .unwrap()
        };
        let (full_plate, full_mark, full_sky) = found(ColorMode::Full);
        let (plate, mark, sky) = found(mode);
        assert_eq!(plate, full_plate, "{mode:?}");
        assert_eq!(mark, full_mark, "{mode:?}");
        assert_eq!(sky, full_sky, "{mode:?}");
    }
}

/// The plate's own canvases ask for no frame of their own: the corner schedules
/// the satellite's frames at the cadence MT-02 allows, as it does a travel's
/// (pinned in `window/tests/identity.rs`).
#[gpui::test]
fn an_orrery_canvas_asks_for_no_frame_of_its_own(cx: &mut TestAppContext) {
    let treatment = Treatment::new(3).unwrap();
    let identity =
        commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
    for animates in [false, true] {
        let (cx, _, _) = draw_orrery(
            cx,
            identity.clone(),
            Density::Expanded,
            ColorMode::Full,
            animates,
        );
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(
            asked, 0,
            "animates={animates}: a canvas asks for no frame of its own"
        );
    }
}

/// A workspace that holds every slot has no accepted dye: the plate and its
/// words stay, the orb box is measured, and no sky, globe or ring is drawn.
fn assert_orrery_empty_slot(cx: &mut TestAppContext, treatment: Treatment) {
    let mut identity =
        commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, _, _) = draw_orrery(cx, identity, Density::Expanded, ColorMode::Full, false);
    assert!(
        cx.debug_bounds("identity-mark").is_some(),
        "the orb box is still measured"
    );
    assert!(
        cx.debug_bounds("identity-orb").is_none(),
        "no accepted slot draws no globe"
    );
    assert!(
        cx.debug_bounds("identity-orrery").is_none(),
        "no accepted slot seeds no star field"
    );
    assert!(cx.debug_bounds("identity-orrery-rings").is_none());
    assert!(cx.debug_bounds("identity-host").is_some());
}

/// Silk in the real painter: the measured frosted plate, the ribbon's canvas
/// covering it, the words 22 px past the lead in the expanded plate, and the
/// folded tab's 22 px art box.
#[gpui::test]
fn silk_draws_the_plate_the_ribbon_and_the_folded_tab(cx: &mut TestAppContext) {
    let treatment = Treatment::new(5).unwrap();
    for density in [Density::Expanded, Density::Tab] {
        let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
            .at_treatment(treatment);
        check_silk(cx, identity, density);
    }
    assert_silk_empty_slot(cx, treatment);
}

/// Draws one Silk badge at `density` in `color_mode`, answering the placement,
/// the plate the window painted and the context its window is drawn in.
fn draw_silk(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    let usable = Rect::new(0., 0., 800., 600.);
    let (view, cx) = cx.add_window_view(move |window, _| {
        let config = crate::config::Config::default();
        let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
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
        Badge {
            animates,
            color_mode,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |badge, _| badge.placement.clone());
    let plate = cx
        .debug_bounds("identity-badge")
        .unwrap_or_else(|| panic!("{density:?}: no plate is drawn"));
    (cx, placed, plate)
}

/// The Silk plate, its ribbon canvas and its art box at `density`.
fn check_silk(cx: &mut TestAppContext, identity: state::Commit, density: Density) {
    let (cx, placed, plate) = draw_silk(cx, identity, density, ColorMode::Full, false);
    let close = |left: Pixels, right: f32| (f32::from(left) - right).abs() <= 0.5;
    assert!(close(plate.left(), placed.rect.left), "{density:?}");
    assert!(close(plate.top(), placed.rect.top), "{density:?}");
    assert!(close(plate.size.width, placed.rect.width()), "{density:?}");
    assert!(
        close(plate.size.height, placed.rect.height()),
        "{density:?}"
    );
    check_silk_roles(&placed, density);
    // The ribbon's mask is the canvas the measure step returned: the whole
    // plate inside its border, or the folded tab's 22 px art box.
    let mark = cx
        .debug_bounds("identity-mark")
        .unwrap_or_else(|| panic!("{density:?}: no ribbon box is drawn"));
    assert_eq!(mark.size.width, px(placed.mask.width()), "{density:?}");
    assert_eq!(mark.size.height, px(placed.mask.height()), "{density:?}");
    assert!(
        close(mark.left(), placed.mask.left),
        "{density:?}: {mark:?}"
    );
    assert!(close(mark.top(), placed.mask.top), "{density:?}: {mark:?}");
    assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
    assert!(mark.top() >= plate.top() && mark.bottom() <= plate.bottom());
    // The ribbon's canvas fills the mask box.
    let ribbon = cx
        .debug_bounds("identity-silk")
        .unwrap_or_else(|| panic!("{density:?}: the ribbon is not drawn"));
    assert_eq!(ribbon, mark, "{density:?}");
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Silk draws no stub"
    );
    // Every part the measure step fitted is drawn inside the plate, clear of
    // the expanded plate's 22 px lead and the folded tab's art box.
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{density:?}: {selector} is not drawn"));
        assert!(drawn.left() >= plate.left() && drawn.right() <= plate.right());
        assert!(drawn.top() >= plate.top() && drawn.bottom() <= plate.bottom());
        if density == Density::Expanded {
            assert!(
                f32::from(drawn.left()) >= placed.rect.left + silk::TEXT_LEAD,
                "{selector} at {drawn:?} stands in the ribbon's lead"
            );
        } else {
            assert!(
                drawn.left() >= mark.right(),
                "{selector} at {drawn:?} spills into the tab's art box"
            );
        }
    }
    if density == Density::Expanded {
        let project = cx
            .debug_bounds("identity-project")
            .expect("the expanded plate draws its project line");
        assert!(project.right() <= plate.right());
        assert!(
            f32::from(project.left()) >= placed.rect.left + silk::TEXT_LEAD,
            "the project line stands in the ribbon's lead"
        );
    } else {
        let ordinal = cx
            .debug_bounds("identity-ordinal")
            .expect("the tab keeps its literal ordinal in the line");
        assert!(
            ordinal.left() >= mark.right(),
            "the words clear the art box"
        );
    }
}

/// Silk's list is Callsign's: the folded tab composes the initials, the host,
/// the ordinal and the code, and the expanded plate states the project line
/// above the host with no stub (PRD §30).
fn check_silk_roles(placed: &measure::Placement, density: Density) {
    let roles: Vec<Role> = placed.display.line.iter().map(|part| part.role).collect();
    assert!(
        placed.display.stub.is_none(),
        "{density:?}: Silk has no stub"
    );
    if density == Density::Tab {
        assert_eq!(
            roles,
            vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code],
            "the folded tab keeps Callsign's list"
        );
    } else {
        assert_eq!(roles, vec![Role::Host, Role::Ordinal, Role::Code]);
        assert!(
            placed.display.project.is_some(),
            "the expanded plate draws its project line"
        );
    }
}

/// One colour mode's drawn Silk: the plate, the ribbon box and the canvas.
type DrawnSilk = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);

/// The colour modes re-derive the ribbon's inks and move nothing structural:
/// the plate, the mask and the canvas stand where they did.
#[gpui::test]
fn silk_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    let treatment = Treatment::new(5).unwrap();
    let mut drawn: Vec<DrawnSilk> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
            .at_treatment(treatment);
        let (cx, placed, plate) = draw_silk(cx, identity, Density::Expanded, mode, false);
        let mark = cx
            .debug_bounds("identity-mark")
            .unwrap_or_else(|| panic!("{mode:?}: no ribbon box is drawn"));
        let ribbon = cx
            .debug_bounds("identity-silk")
            .unwrap_or_else(|| panic!("{mode:?}: no ribbon is drawn"));
        assert_eq!(mark.size.width, px(placed.mask.width()), "{mode:?}");
        drawn.push((mode, plate, mark, ribbon));
    }
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let found = |want: ColorMode| {
            drawn
                .iter()
                .find(|(mode, ..)| *mode == want)
                .map(|(_, plate, mark, ribbon)| (*plate, *mark, *ribbon))
                .unwrap()
        };
        let (full_plate, full_mark, full_ribbon) = found(ColorMode::Full);
        let (plate, mark, ribbon) = found(mode);
        assert_eq!(plate, full_plate, "{mode:?}");
        assert_eq!(mark, full_mark, "{mode:?}");
        assert_eq!(ribbon, full_ribbon, "{mode:?}");
    }
}

/// The ribbon's canvas asks for no frame of its own: the corner schedules the
/// ribbon's frames at the cadence MT-02 allows, as it does a travel's (pinned
/// in `window/tests/identity.rs`).
#[gpui::test]
fn a_silk_canvas_asks_for_no_frame_of_its_own(cx: &mut TestAppContext) {
    let treatment = Treatment::new(5).unwrap();
    let identity =
        commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
    for animates in [false, true] {
        let (cx, _, _) = draw_silk(
            cx,
            identity.clone(),
            Density::Expanded,
            ColorMode::Full,
            animates,
        );
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(
            asked, 0,
            "animates={animates}: a canvas asks for no frame of its own"
        );
    }
}

/// A workspace that holds every slot has no accepted dye: the plate, its words
/// and the ribbon's box stay, and no ribbon is drawn.
fn assert_silk_empty_slot(cx: &mut TestAppContext, treatment: Treatment) {
    let mut identity =
        commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, _, _) = draw_silk(cx, identity, Density::Expanded, ColorMode::Full, false);
    assert!(
        cx.debug_bounds("identity-mark").is_some(),
        "the ribbon box is still measured"
    );
    assert!(
        cx.debug_bounds("identity-silk").is_none(),
        "no accepted slot draws no ribbon"
    );
    assert!(cx.debug_bounds("identity-host").is_some());
}

/// Sprite in the real painter: the 368 × 103 stepped plate, the 84 px creature
/// box at its 12 px lead, the bitmap project lettering and the monospaced host
/// line; the folded tab keeps the creature and drops the project line without
/// sparks or motion.
#[gpui::test]
fn sprite_draws_the_chassis_the_creature_and_the_project_line(cx: &mut TestAppContext) {
    let treatment = Treatment::new(sprite::TREATMENT).unwrap();
    for density in [Density::Expanded, Density::Tab] {
        let identity =
            commit(FIRST, "agent-tubes", "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
        draw_sprite(cx, identity, density);
    }
    assert_sprite_empty_slot(cx, treatment);
}

/// Draws one Sprite badge at `density` and checks its plate, art box, creature
/// canvas and fitted parts.
fn draw_sprite(cx: &mut TestAppContext, identity: state::Commit, density: Density) {
    let usable = Rect::new(0., 0., 800., 600.);
    let (view, cx) = cx.add_window_view(move |window, _| {
        let config = crate::config::Config::default();
        let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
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
        Badge {
            animates: false,
            color_mode: ColorMode::Full,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |badge, _| badge.placement.clone());
    let plate = cx
        .debug_bounds("identity-badge")
        .unwrap_or_else(|| panic!("{density:?}: no plate is drawn"));
    let close = |left: Pixels, right: f32| (f32::from(left) - right).abs() <= 0.5;
    assert!(close(plate.left(), placed.rect.left), "{density:?}");
    assert!(close(plate.top(), placed.rect.top), "{density:?}");
    assert!(close(plate.size.width, placed.rect.width()), "{density:?}");
    assert!(
        close(plate.size.height, placed.rect.height()),
        "{density:?}"
    );
    let mark = cx
        .debug_bounds("identity-mark")
        .unwrap_or_else(|| panic!("{density:?}: no art box is drawn"));
    assert!(
        (f32::from(mark.size.width) - placed.mask.width()).abs() <= 0.5,
        "{density:?}: {:?}",
        mark.size
    );
    assert!(
        (f32::from(mark.size.height) - placed.mask.height()).abs() <= 0.5,
        "{density:?}: {:?}",
        mark.size
    );
    assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
    assert!(mark.top() >= plate.top() && mark.bottom() <= plate.bottom());
    let creature = cx
        .debug_bounds("identity-sprite")
        .unwrap_or_else(|| panic!("{density:?}: no creature is drawn"));
    assert!(creature.left() >= mark.left() && creature.right() <= mark.right());
    assert!(creature.top() >= mark.top() && creature.bottom() <= mark.bottom());
    for part in &placed.display.line {
        if part.role == Role::Project {
            continue;
        }
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{density:?}: {selector} is not drawn"));
        assert!(drawn.left() >= plate.left() && drawn.right() <= plate.right());
        assert!(drawn.top() >= plate.top() && drawn.bottom() <= plate.bottom());
    }
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Sprite draws no Waybill stub"
    );
    check_sprite_density(cx, plate, &placed, density);
}

/// The density's own Sprite elements: the expanded stepped chassis, art zone
/// lead and project line, or the square tab without a project line.
fn check_sprite_density(
    cx: &mut VisualTestContext,
    plate: Bounds<Pixels>,
    placed: &measure::Placement,
    density: Density,
) {
    match density {
        Density::Expanded => {
            assert_eq!(placed.rect.width(), 368.);
            assert_eq!(placed.rect.height(), 103.);
            assert_eq!(placed.mask.width(), 84.);
            assert!(
                cx.debug_bounds("identity-sprite-chassis").is_some(),
                "the expanded plate draws its stepped chassis"
            );
            let project = cx
                .debug_bounds("identity-project")
                .expect("the expanded plate draws its bitmap project line");
            assert!(
                f32::from(project.left()) >= placed.rect.left + sprite::TEXT_LEAD - 0.5,
                "{project:?} starts at the art zone's lead"
            );
            assert!(project.right() <= plate.right());
        }
        Density::Tab => {
            assert!(
                cx.debug_bounds("identity-sprite-chassis").is_none(),
                "the folded tab is a square tab, not the stepped chassis"
            );
            assert!(
                cx.debug_bounds("identity-project").is_none(),
                "the folded tab drops the project line"
            );
            assert!(
                cx.debug_bounds("identity-initials").is_some(),
                "the folded tab keeps its initials"
            );
        }
    }
}

/// A workspace that holds every slot keeps Sprite's chassis and words, with no
/// creature in the art box.
fn assert_sprite_empty_slot(cx: &mut TestAppContext, treatment: Treatment) {
    let usable = Rect::new(0., 0., 800., 600.);
    let mut identity =
        commit(FIRST, "agent-tubes", "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (_, cx) = cx.add_window_view(move |window, _| {
        let config = crate::config::Config::default();
        let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
        let placement = place(
            &identity,
            &Inputs {
                advance: &run,
                obstacles: &[],
                rtl: false,
                start: Density::Expanded,
                text_size: TEXT_SIZE,
                usable,
            },
        )
        .unwrap();
        Badge {
            animates: false,
            color_mode: ColorMode::Full,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(
        cx.debug_bounds("identity-sprite").is_none(),
        "no accepted slot draws no creature"
    );
    assert!(
        cx.debug_bounds("identity-sprite-chassis").is_some(),
        "the chassis and words stay with no accepted slot"
    );
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
}

/// Sprite's painter puts its three inks inside the art box: body, dye on the
/// lower rows and the brow/eye highlight — real quads, not only layout bounds.
#[gpui::test]
fn sprite_paints_its_creature_cells_in_the_three_inks(cx: &mut TestAppContext) {
    let treatment = Treatment::new(sprite::TREATMENT).unwrap();
    let identity =
        commit(FIRST, "agent-tubes", "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
    let usable = Rect::new(0., 0., 800., 600.);
    let (view, cx) = cx.add_window_view(move |window, _| {
        let config = crate::config::Config::default();
        let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
        let placement = place(
            &identity,
            &Inputs {
                advance: &run,
                obstacles: &[],
                rtl: false,
                start: Density::Expanded,
                text_size: TEXT_SIZE,
                usable,
            },
        )
        .unwrap();
        Badge {
            animates: false,
            color_mode: ColorMode::Full,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |badge, _| badge.placement.clone());
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the creature box is drawn");
    let colours = {
        let config = crate::config::Config::default();
        let theme = crate::config::Theme::default();
        let ink = Ink {
            color_mode: ColorMode::Full,
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: TEXT_SIZE,
            theme: &theme,
            opaque: false,
            tint: Tint::Theme,
            animates: false,
        };
        let reading = paint::reading(&placed, &ink);
        [
            sprite::soft(reading),
            reading.mark,
            sprite::highlight(reading),
        ]
    };
    let found = cx.update(|window, _| {
        let scale = window.scale_factor();
        let wanted = mark.scale(scale);
        let in_box = |x: f32, y: f32| {
            x >= wanted.origin.x.0
                && x <= (wanted.origin.x + wanted.size.width).0
                && y >= wanted.origin.y.0
                && y <= (wanted.origin.y + wanted.size.height).0
        };
        let mut found = [0_usize; 3];
        for quad in window.painted_quads() {
            if !in_box(quad.bounds.origin.x.0, quad.bounds.origin.y.0) {
                continue;
            }
            let Some(solid) = quad.background.as_solid() else {
                continue;
            };
            let got = Rgba::from(solid);
            for (index, colour) in colours.iter().enumerate() {
                let want = rgb(*colour);
                if (got.r - want.r).abs() <= 2. / 255.
                    && (got.g - want.g).abs() <= 2. / 255.
                    && (got.b - want.b).abs() <= 2. / 255.
                    && got.a > 0.5
                {
                    found[index] += 1;
                }
            }
        }
        found
    });
    for (index, label) in ["body", "dye", "highlight"].iter().enumerate() {
        assert!(found[index] > 0, "no {label} cell is painted: {found:?}");
    }
}
