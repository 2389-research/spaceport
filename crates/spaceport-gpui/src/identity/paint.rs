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

use gpui::{AnyElement, Bounds, Div, FontWeight, Pixels, canvas, div, prelude::*, px, rgb};
use spaceport_settings::{ColorMode, FontConfig, Tint};
use spaceport_widgets::fonts::StyledFont;

use super::display::{Density, Role};
use super::measure::{Placement, Rect};
use super::palette::{Field, Wash};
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
    pub(crate) theme: &'a crate::config::Theme,
    /// Where a tinted treatment's hue comes from.
    pub(crate) tint: Tint,
}

/// The badge, drawn inside the rectangle the measure step returned.
pub(crate) fn badge(placement: &Placement, ink: &Ink<'_>) -> AnyElement {
    let display = &placement.display;
    let metrics = display.density.metrics();
    let rect = placement.rect;
    let wash = wash(placement, ink);
    let ground = wash.map_or(ink.theme.surface, |wash| wash.ground);
    let edge = wash.map_or(ink.theme.active, |wash| wash.edge);
    let mark = mark(placement, wash, ink);
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| part_of(part.role, &part.text, ink)),
    );
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .child(project_line(project, ink))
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
        .into_any_element()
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

/// The mark: the sign the accepted slot indexes, in the session's dye, on the
/// opaque stock that stands in for the reference's frosted backing. The stock is
/// the app's small corner radius rather than a pill, because the box clips the
/// sign: a rounder corner would cut the artwork's own corners, and every sign
/// keeps its ink clear of them.
fn mark(placement: &Placement, wash: Option<Wash>, ink: &Ink<'_>) -> Div {
    let metrics = placement.display.density.metrics();
    let mask = placement.mask;
    let stock = wash.map_or(ink.theme.active, |wash| wash.stock);
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .flex_none()
        .w(px(metrics.mark))
        .h(px(metrics.mark))
        .rounded(px(crate::config::corners::SMALL))
        .overflow_hidden()
        .bg(rgb(stock));
    let Some((sign, wash)) = placement
        .display
        .commit
        .slot
        .map(|slot| slot.sign)
        .zip(wash)
    else {
        return box_;
    };
    // VS-05's dark outlines belong to pale fields, so only a pale field's
    // expanded mark draws one; the folded tab keeps §26's bare silhouette.
    let outlined =
        placement.display.density == Density::Expanded && !crate::caption::dark(ink.theme);
    let (contour, fill) = (wash.contour, wash.mark);
    box_.child(
        div()
            .debug_selector(|| "identity-sign".into())
            .absolute()
            .size_full()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let mask = mask_at(bounds, mask);
                        if let Some(path) = sign::filled(sign, mask) {
                            window.paint_path(path, rgb(fill));
                        }
                        if outlined && let Some(path) = sign::outlined(sign, mask, OUTLINE) {
                            window.paint_path(path, rgb(contour));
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
/// the code quieter than the ordinal and the initials.
fn part_of(role: Role, content: &str, ink: &Ink<'_>) -> AnyElement {
    let colour = match role {
        Role::Code | Role::Host => ink.theme.muted,
        Role::Initials | Role::Ordinal => ink.theme.foreground,
    };
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(ink.text_size))
        .text_font(ink.mono)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(content))
        .into_any_element()
}

/// The project line the expanded plate draws above its host, semibold in the
/// face the project is configured in (PRD §26).
fn project_line(project: &str, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(ink.text_size))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(ink.theme.foreground))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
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
