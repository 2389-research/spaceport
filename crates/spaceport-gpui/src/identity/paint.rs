// ABOUTME: The plain badge painter: the measured plate, the mark's box and the display list, drawn in place.
// ABOUTME: The one GPUI module under `identity/`, and it never washes, blurs, folds or animates.

//! A4's drawn-plainly rule (PRD VS-02, §26): the plate the measure step
//! returned, the box it returned for the mark, and the parts of the list it
//! fitted — through the app's own text path, in the theme's plate colours, with
//! one accent-filled mark slot. No frosted material, no dye wash, no motion and
//! no fold animation. Callsign's own construction is B2 (#1374), which paints
//! inside exactly this rectangle, mask and hit geometry, so A5's native capture
//! (#1372) is of real geometry rather than of a mock.
//!
//! This is the only module under `identity/` that holds a GPUI type, and it
//! holds no decision: everything it draws was decided before it was called.

use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Rgba, Styled, div, px, rgb};
use spaceport_settings::FontConfig;
use spaceport_widgets::fonts::StyledFont;

use super::display::Role;
use super::measure::Placement;

/// What the plain painter takes from the window: the two faces the display
/// list's parts are drawn in, the theme its colours come from, and the size the
/// measure step measured at.
pub(crate) struct Ink<'a> {
    /// The accent the mark's box is filled with. A treatment's own colour is
    /// B2's, so this is the caller's.
    pub(crate) accent: Rgba,
    /// The face the host, the ordinal, the code and the initials are drawn in.
    pub(crate) mono: &'a FontConfig,
    /// The face the project line is drawn in.
    pub(crate) project: &'a FontConfig,
    /// The size every part is shaped at, which the measure step measured at.
    pub(crate) text_size: f32,
    /// The theme the plate, its edge and its text take their colours from.
    pub(crate) theme: &'a crate::config::Theme,
}

/// The badge, drawn inside the rectangle the measure step returned.
pub(crate) fn badge(placement: &Placement, ink: &Ink<'_>) -> AnyElement {
    let display = &placement.display;
    let metrics = display.density.metrics();
    let rect = placement.rect;
    let mark = div()
        .debug_selector(|| "identity-mark".into())
        .flex_none()
        .w(px(metrics.mark))
        .h(px(metrics.mark))
        .rounded(px(metrics.mark / 4.))
        .bg(ink.accent);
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
        .border_color(rgb(ink.theme.active))
        .bg(rgb(ink.theme.surface))
        .px(px(metrics.inset))
        .child(contents)
        .into_any_element()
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
