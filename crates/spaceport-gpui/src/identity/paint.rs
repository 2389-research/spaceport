// ABOUTME: Callsign's painter: the washed plate, the shaped mark, the folded tab and the fitted list.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! B2's construction of Callsign (PRD §26, §15): the plate the measure step
//! returned, filled with the session's own ground; the sign the accepted slot
//! indexes, clipped to the box the measure step returned and filled with the
//! session's dye; the mask's opaque stock standing in for the reference's 11 px
//! desaturated blur; and the parts of the list it fitted, through the app's own
//! text path.
//!
//! Every colour arrives from [`palette`](super::palette), every form from the
//! sign table, and every size from [`measure`](super::measure): this module
//! chooses none of them. It reads the colour mode, the tint and the theme's
//! accent to ask for the material, draws it with opaque quads (gpui 0.3 has no
//! backdrop blur, so VS-06's opaque substitute *is* Callsign's plate treatment)
//! and moves nothing: the reveal, the fold handoff and the working bars are
//! later slices', and the folded tab keeps its silhouette with no pulse.
//!
//! A workspace that holds every slot has no accepted slot, so it has no sign and
//! no dye: the plate falls back to the theme's own surface and edge, which is
//! the art H-06 keeps for it.

use gpui::{
    AnyElement, Bounds, BoxShadow, Div, FontWeight, Pixels, Stateful, canvas, div, point,
    prelude::*, px, rgb,
};
use spaceport_settings::contrast::ink as contrast_ink;
use spaceport_settings::{ColorMode, FontConfig, Theme, Tint};
use spaceport_widgets::fonts::StyledFont;

use super::display::{Density, Role};
use super::measure::{Placement, Rect};
use super::palette::{Field, GRAPHIC_CONTRAST, Reading, Wash};
use super::sign;

/// The width of the contour VS-05 puts on a pale field's mark, in logical
/// pixels: one hairline, the same in every colour mode.
const OUTLINE: f32 = 1.;

/// What the painter takes from the window: how the session's material is
/// coloured, the two faces the display list's parts are drawn in, the size every
/// part is shaped at, and the theme its text is drawn from.
pub(crate) struct Ink<'a> {
    /// Whether the treatment carries its own dye, neutral values or one hue
    /// (PRD §15).
    pub(crate) color_mode: ColorMode,
    /// The face the host, the ordinal, the code and the initials are drawn in.
    pub(crate) mono: &'a FontConfig,
    /// The face the project line is drawn in.
    pub(crate) project: &'a FontConfig,
    /// The size every part is shaped at, which the measure step measured at.
    pub(crate) text_size: f32,
    /// The theme the text takes its colours from, and the accent a theme tint
    /// means.
    pub(crate) theme: &'a Theme,
    /// Where a tinted treatment's hue comes from.
    pub(crate) tint: Tint,
}

/// The badge, drawn inside the rectangle the measure step returned. It is the
/// one stateful control AX-01 exposes to the accessibility tree; the window
/// gives it its action and its place in the chrome's keyboard stops.
pub(crate) fn badge(placement: &Placement, ink: &Ink<'_>) -> Stateful<Div> {
    let display = &placement.display;
    let metrics = display.density.metrics();
    let rect = placement.rect;
    let reading = reading(placement, ink);
    let ground = reading.ground;
    let edge = reading.edge;
    let mark = mark(
        metrics.mark,
        crate::config::corners::SMALL,
        Mark {
            sign: display.commit.slot.map(|slot| slot.sign),
            stock: reading.stock,
            dye: reading.mark,
            contour: reading.contour,
            outlined: display.density == Density::Expanded
                && !crate::caption::dark(ink.theme)
                && !reading.plain,
            mask: placement.mask,
        },
    );
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| part_of(part.role, &part.shaped(), reading, ink)),
    );
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .child(project_line(project, reading, ink))
            .child(line),
        None => div().flex().child(line),
    };
    let contents = div().flex().items_center().gap(px(metrics.mark_gap));
    let contents = if display.rtl {
        contents.child(column).child(mark)
    } else {
        contents.child(mark).child(column)
    };
    div()
        .id("identity-badge")
        .debug_selector(|| "identity-badge".into())
        .absolute()
        .left(px(rect.left))
        .top(px(rect.top))
        .w(px(rect.width()))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .overflow_hidden()
        .rounded(px(metrics.corners))
        .border_1()
        .border_color(rgb(edge))
        .bg(rgb(ground))
        .px(px(metrics.inset))
        .child(contents)
}

/// The final colours the badge paints with for `placement`, after AX-02's
/// backing-first contrast adjustment.
pub(crate) fn reading(placement: &Placement, ink: &Ink<'_>) -> Reading {
    let field = Field::of(crate::caption::dark(ink.theme));
    Reading::of(wash(placement, ink), field, ink.theme)
}

/// The session's material for the accepted slot, or `None` when the workspace
/// holds every slot and the badge keeps the theme's own plate.
fn wash(placement: &Placement, ink: &Ink<'_>) -> Option<Wash> {
    let slot = placement.display.commit.slot?;
    let field = Field::of(crate::caption::dark(ink.theme));
    Wash::of(
        slot.dye,
        ink.color_mode,
        field,
        ink.tint,
        ink.theme.primary(),
    )
}

/// What a mark is drawn from: the sign the accepted slot indexes, the colours it
/// takes, whether the pale-field outline is drawn and where the sign's mask sits
/// on screen. Every surface that draws the mark — the corner plate, a toast —
/// fills one in and calls [`mark`], so all of them draw one mark.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mark {
    /// The sign the accepted slot indexes, `None` when the workspace holds every
    /// slot and the caller keeps its static fallback art.
    pub(crate) sign: Option<u8>,
    /// The opaque stock inside the mark box.
    pub(crate) stock: u32,
    /// The session's dye on the silhouette.
    pub(crate) dye: u32,
    /// The outline a pale field draws when [`Mark::outlined`] is set.
    pub(crate) contour: u32,
    /// Whether the pale-field outline is drawn: the expanded mark on a pale
    /// field, never in high contrast (VS-05, AX-02).
    pub(crate) outlined: bool,
    /// Where the sign's mask sits, in the window's own coordinates.
    pub(crate) mask: Rect,
}

/// The mark: `size` pixels square with a `corners` radius — the app's small
/// corner radius rather than a pill, because the box clips the sign and a
/// rounder corner would cut the artwork's own corners — the sign `accent` names
/// in its dye on its stock.
pub(crate) fn mark(size: f32, corners: f32, accent: Mark) -> Div {
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .flex_none()
        .w(px(size))
        .h(px(size))
        .rounded(px(corners))
        .overflow_hidden()
        .bg(rgb(accent.stock));
    let Some(sign) = accent.sign else {
        return box_;
    };
    box_.child(
        div()
            .debug_selector(|| "identity-sign".into())
            .absolute()
            .size_full()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let mask = mask_at(bounds, accent.mask);
                        if let Some(path) = sign::filled(sign, mask) {
                            window.paint_path(path, rgb(accent.dye));
                        }
                        if accent.outlined
                            && let Some(path) = sign::outlined(sign, mask, OUTLINE)
                        {
                            window.paint_path(path, rgb(accent.contour));
                        }
                    },
                )
                .absolute()
                .size_full(),
            ),
    )
}

/// The mark's box as the canvas at `bounds` draws it. A GPUI path is painted in
/// the window's own coordinates, and the badge hangs at the focused pane's
/// corner rather than at the window's, so the sign is fitted to the box the
/// canvas actually covers instead of to the pane's corner of the frame (LY-01).
pub(super) fn mask_at(bounds: Bounds<Pixels>, mask: Rect) -> Rect {
    Rect::new(
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        mask.width(),
        mask.height(),
    )
}

/// One part of the display list, in the face its fact is drawn in: the host and
/// the code quieter than the ordinal and the initials, both at AX-02's text
/// contrast over the plate they sit on.
fn part_of(role: Role, content: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let colour = match role {
        Role::Code | Role::Host => reading.muted,
        Role::Initials | Role::Ordinal | Role::Project => reading.text,
    };
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(ink.text_size))
        .text_font(ink.mono)
        // `text_font` sets family and fallbacks only; the configured weight is
        // what LY-01 measured this role at.
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(content))
        .into_any_element()
}

/// The project line the expanded plate draws above its host, semibold in the
/// face the project is configured in (PRD §26).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(ink.text_size))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// The focus outline AX-01 asks for: two bands painted *outside* the plate and
/// every custom mask, both at [`GRAPHIC_CONTRAST`] over the plate's ground and
/// the theme's own background, so the keyboard's place never hides in a fill.
pub(crate) fn focus_ring(theme: &Theme, ground: u32) -> Vec<BoxShadow> {
    let accent = contrast_ink(
        theme.primary(),
        &[ground, theme.background],
        GRAPHIC_CONTRAST,
    );
    let edge = contrast_ink(
        theme.text_on(accent),
        &[accent, ground, theme.background],
        GRAPHIC_CONTRAST,
    );
    [(edge, 4.), (accent, 2.)]
        .into_iter()
        .map(|(color, width)| BoxShadow {
            color: rgb(color).into(),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(width),
            inset: false,
        })
        .collect()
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
