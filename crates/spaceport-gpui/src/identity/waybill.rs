// ABOUTME: Waybill's art (PRD §27): the ticket geometry, the die-cut glyph table and the barcode.
// ABOUTME: Data and plain geometry: constants, a deterministic barcode and the painted body.

//! Treatment 02, Waybill (PRD §27): a 376 × 103 px ticket with a 5 px corner
//! radius and a perforation 88 px from its right edge. The host and its punched
//! symbol sit together left of the seam, a two-digit ordinal centred above a
//! 62 × 15 px barcode to its right, and the folded tab keeps the 2-D die cut
//! at 20 px, drops the stub and keeps the literal ordinal in the text line.
//!
//! Every mark is frozen: the glyph form `F` and cut `C` come from the
//! treatment's renderer inputs, the barcode starts at `1 + H mod 2147483646`
//! and advances by the H-01 generator per bar, and nothing here reads a clock.
//! The five forms and four cuts are the §27 atlas's path data in its own
//! 30-unit view box, whose upper left corner is `ORIGIN`.

use gpui::{AnyElement, FontWeight, canvas, div, prelude::*, px, rgb};
use spaceport_widgets::fonts::StyledFont;

use super::display::{Density, Display, Metrics, Part, Style};
use super::measure::{self, Placement, Rect};
use super::outline;
use super::paint::Ink;
use super::palette::{self, Reading};
use super::sign;
use spaceport_settings::contrast::ink_on_chrome;

/// The treatment ID Waybill draws (PRD §27).
pub(crate) const TREATMENT: u8 = 2;

/// The size the project line and the stub ordinal are shaped at, against the
/// body's `text_size` (PRD §27).
pub(crate) const PROJECT_SCALE: f32 = 2.;

/// Waybill's expanded ticket geometry: 376 × 103, a 5 px corner radius, a
/// 17 px inset, a 22 px punched symbol, an 8 px mark gap and a 9 px line gap
/// (PRD §27). The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 5.,
    corners_left: 5.,
    corners_right: 5.,
    gap: 9.,
    height: 103.,
    inset: 17.,
    mark: 22.,
    mark_gap: 8.,
    narrowest: 376.,
    width: 376.,
    widest: 376.,
};

/// Waybill's folded tab: Callsign's tab with the die cut at 20 px (PRD §27).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: crate::config::corners::CONTROL,
    corners_left: crate::config::corners::CONTROL,
    corners_right: crate::config::corners::CONTROL,
    gap: 4.,
    height: 32.,
    inset: 6.,
    mark: 20.,
    mark_gap: 8.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The perforation's distance from the plate's right edge: the stub's width.
pub(crate) const STUB: f32 = 88.;

/// The room the stub's ordinal keeps clear of the stub's own edges.
pub(crate) const STUB_PADDING: f32 = 2.;

/// The stub's inset from the plate's top and bottom edges.
const STUB_INSET: f32 = 5.;

/// The gap between the stub's ordinal and its barcode.
const STUB_GAP: f32 = 6.;

/// The barcode's box (PRD §27).
pub(crate) const BARCODE_WIDTH: f32 = 62.;
pub(crate) const BARCODE_HEIGHT: f32 = 15.;

/// The barcode generator's modulus, `2^31 - 1`, and the span its state starts
/// in: `1 + H mod 2147483646` (PRD §27).
const BARCODE_MODULUS: u64 = 2_147_483_647;
const BARCODE_SPAN: u64 = 2_147_483_646;
const BARCODE_MULTIPLIER: u64 = 16_807;

/// The view box every Waybill glyph is drawn in (PRD §27).
pub(crate) const VIEW: f32 = 30.;

/// The atlas view box's upper left corner in its own coordinates.
pub(crate) const ORIGIN: outline::Point = outline::Point { x: -3., y: -4. };

/// The five die-cut forms at `F`, in the atlas's 30-unit view box (PRD §27).
const FORMS: [&str; 5] = [
    "M0 2H5V20H0ZM9 2H11V20H9ZM16 2H22V20H16Z",
    "M0 3H22V8H0ZM0 14H22V19H0Z",
    "M0 20L9 2H15L6 20ZM12 20L21 2H24L18 20Z",
    "M1 3H10V11H1ZM12 11H21V19H12Z",
    "M0 1L21 11L0 21L0 16L11 11L0 6Z",
];

/// The C1 solid block the form is knocked out of.
const BLOCK: &str = "M-3 -3H27V25H-3Z";

/// The C2 side rails.
const RAILS: &str = "M-3 -3H1V25H-3ZM23 -3H27V25H23Z";

/// The C3 horizontal rules.
const RULES: &str = "M-3 -4H27V0H-3ZM-3 22H27V26H-3Z";

/// The first cache id Waybill's shapes take: past the 24 published signs, so
/// nothing can collide with one.
const SHAPE_BASE: u16 = 24;

/// One shape of a Waybill glyph beside the form itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    /// The solid C1 block the form is knocked out of.
    Block,
    /// The form's own contours.
    Form,
    /// The C2 side rails.
    Rails,
    /// The C3 horizontal rules.
    Rules,
}

impl Shape {
    /// The shape's slot inside one `(form, cut)` entry of the path cache.
    fn code(self) -> u16 {
        match self {
            Self::Block => 0,
            Self::Form => 1,
            Self::Rails => 2,
            Self::Rules => 3,
        }
    }
}

/// The cache id of `shape` for `(form, cut)`, or `None` outside the atlas's
/// five forms and four cuts.
pub(crate) fn shape_id(form: u8, cut: u8, shape: Shape) -> Option<u16> {
    if usize::from(form) >= FORMS.len() || cut > 3 {
        return None;
    }
    Some(SHAPE_BASE + u16::from(form) * 16 + u16::from(cut) * 4 + shape.code())
}

/// The path data behind cache id `id`, when `id` names a Waybill shape.
pub(crate) fn path_data(id: u16) -> Option<&'static str> {
    let offset = id.checked_sub(SHAPE_BASE)?;
    let form = usize::from(offset / 16);
    let cut = (offset % 16 / 4) as u8;
    let shape = offset % 4;
    match shape {
        0 if cut == 1 => Some(BLOCK),
        1 => FORMS.get(form).copied(),
        2 if cut == 2 => Some(RAILS),
        3 if cut == 3 => Some(RULES),
        _ => None,
    }
}

/// One bar of a Waybill barcode: where it starts across the 62 px box, and its
/// width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bar {
    pub(crate) width: f32,
    pub(crate) x: f32,
}

/// The barcode bars for the owner hash `hash` (PRD §27): the state starts at
/// `1 + H mod 2147483646`, each bar advances `n = n × 16807 mod 2147483647`,
/// draws `1 + n mod 3` px and leaves `1 + (n >> 3) mod 3` px before the next.
/// A bar that would cross the 62 px box is clipped to what remains, so the
/// formula's trailing gap can end the last bar 1–2 px short of the edge.
pub(crate) fn barcode(hash: u32) -> Vec<Bar> {
    let mut n = 1 + u64::from(hash) % BARCODE_SPAN;
    let mut bars = Vec::new();
    let mut x = 0_f32;
    loop {
        n = (n * BARCODE_MULTIPLIER) % BARCODE_MODULUS;
        let width = 1. + (n % 3) as f32;
        let gap = 1. + ((n >> 3) % 3) as f32;
        let rest = BARCODE_WIDTH - x;
        if width >= rest {
            if rest >= 1. {
                bars.push(Bar { width: rest, x });
            }
            break;
        }
        bars.push(Bar { width, x });
        x += width + gap;
        if x >= BARCODE_WIDTH {
            break;
        }
    }
    bars
}

/// The project line's height at `text_size`, drawn at [`PROJECT_SCALE`].
pub(crate) fn project_height(text_size: f32) -> f32 {
    measure::body_height(text_size * PROJECT_SCALE)
}

/// The host row's height: the die-cut symbol's box or one body line,
/// whichever is taller.
pub(crate) fn host_row_height(metrics: Metrics, text_size: f32) -> f32 {
    measure::body_height(text_size).max(metrics.mark)
}

/// The expanded ticket's two-line content height.
pub(crate) fn content_height(metrics: Metrics, text_size: f32) -> f32 {
    project_height(text_size) + metrics.gap + host_row_height(metrics, text_size)
}

/// The top of the expanded ticket's content inside `rect`, centred vertically
/// like Callsign's column.
pub(crate) fn content_top(rect: Rect, metrics: Metrics, text_size: f32) -> f32 {
    rect.top + (rect.height() - content_height(metrics, text_size)) / 2.
}

/// The top of the host row inside `rect`.
pub(crate) fn host_row_top(rect: Rect, metrics: Metrics, text_size: f32) -> f32 {
    content_top(rect, metrics, text_size) + project_height(text_size) + metrics.gap
}

/// The punched symbol's box inside the expanded ticket's host row: the leading
/// side of the main zone, left of the perforation.
pub(crate) fn symbol_box(rect: Rect, metrics: Metrics, text_size: f32, rtl: bool) -> Rect {
    let top = host_row_top(rect, metrics, text_size)
        + (host_row_height(metrics, text_size) - metrics.mark) / 2.;
    let left = if rtl {
        rect.right - STUB - metrics.inset - metrics.mark
    } else {
        rect.left + metrics.inset
    };
    Rect::new(left, top, metrics.mark, metrics.mark)
}

/// The Waybill body inside `paint::badge`'s plate: the expanded ticket or the
/// folded tab, positioned relative to `plate`.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    match placement.display.density {
        Density::Expanded => expanded(placement, metrics, reading, ink, plate),
        Density::Tab => tab(placement, metrics, reading, ink, plate),
    }
}

/// The expanded ticket: the main zone's project and host lines left of the
/// perforation, and the stub with the ordinal and barcode right of it.
fn expanded(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let project_h = project_height(ink.text_size);
    let row_h = host_row_height(metrics, ink.text_size);
    let main_width = rect.width() - STUB;
    let content_width = main_width - 2. * metrics.inset;
    let symbol = symbol(display, placement.mask, reading);
    let parts: Vec<AnyElement> = display
        .line
        .iter()
        .map(|part| super::paint::part_of(part.role, &part.shaped(), reading, ink))
        .collect();
    let host_row = div()
        .flex()
        .items_center()
        .gap(px(metrics.mark_gap))
        .w(px(content_width))
        .h(px(row_h))
        .when(display.rtl, |row| row.justify_end());
    let host_row = if display.rtl {
        host_row.children(parts).child(symbol)
    } else {
        host_row.child(symbol).children(parts)
    };
    let project = match &display.project {
        Some(project) => div()
            .flex()
            .w(px(content_width))
            .when(display.rtl, |row| row.justify_end())
            .child(project_line(
                project,
                reading,
                ink,
                Style::Waybill.project_size(ink.text_size),
                project_h,
            ))
            .into_any_element(),
        None => div().flex_none().h(px(project_h)).into_any_element(),
    };
    let column = div()
        .flex()
        .flex_col()
        .gap(px(metrics.gap))
        .child(project)
        .child(host_row);
    let words = div()
        .absolute()
        .left(px(rect.left - plate.left))
        .top(px(rect.top - plate.top))
        .w(px(main_width))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .px(px(metrics.inset))
        .child(column);
    div()
        .child(words)
        .child(stub(placement, reading, ink))
        .into_any_element()
}

/// The folded tab: Callsign's single line, led by the 20 px die cut and with
/// no stub (PRD §27).
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let symbol = symbol(display, placement.mask, reading);
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| super::paint::part_of(part.role, &part.shaped(), reading, ink)),
    );
    let contents = div()
        .flex()
        .items_center()
        .gap(px(metrics.mark_gap))
        .w(px(rect.width() - 2. * metrics.inset))
        .when(display.rtl, |row| row.justify_end());
    let contents = if display.rtl {
        contents.child(line).child(symbol)
    } else {
        contents.child(symbol).child(line)
    };
    div()
        .absolute()
        .left(px(rect.left - plate.left))
        .top(px(rect.top - plate.top))
        .w(px(rect.width()))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .px(px(metrics.inset))
        .child(contents)
        .into_any_element()
}

/// The ink the stub's ordinal and barcode take: `reading.text` held to
/// [`palette::TEXT_CONTRAST`] over the stub's own stock. `Reading::text` is
/// derived against the plate's ground, and the fallback palette (no accepted
/// slot, or an opaque plate) can put the stock far from it.
pub(crate) fn stub_ink(reading: Reading) -> u32 {
    ink_on_chrome(reading.text, [reading.stock; 3], palette::TEXT_CONTRAST)
}

/// The stub right of the perforation: the two-digit ordinal above the barcode,
/// bottom-aligned and centred on the stock in the column (PRD §27).
fn stub(placement: &Placement, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let display = &placement.display;
    let height = placement.rect.height() - 2. * STUB_INSET;
    let ink_colour = stub_ink(reading);
    let ordinal = display
        .stub
        .as_ref()
        .map(|part| stub_ordinal(part, ink, ink_colour));
    let barcode = display
        .commit
        .art
        .inputs
        .map(|_| barcode_element(display.commit.art.hash, ink_colour));
    let column = div()
        .debug_selector(|| "identity-stub".into())
        .absolute()
        .right(px(0.))
        .top(px(STUB_INSET))
        .w(px(STUB))
        .h(px(height))
        .bg(rgb(reading.stock))
        .border_l_1()
        .border_dashed()
        .border_color(rgb(reading.edge))
        .flex()
        .flex_col()
        .items_center()
        .justify_end()
        .gap(px(STUB_GAP));
    let column = match ordinal {
        Some(ordinal) => column.child(ordinal),
        None => column,
    };
    let column = match barcode {
        Some(barcode) => column.child(barcode),
        None => column,
    };
    column.into_any_element()
}

/// The stub's ordinal: the two-digit literal in the mono face at twice the
/// body size, in the configured mono weight the measure step reads for the
/// mono roles.
fn stub_ordinal(part: &Part, ink: &Ink<'_>, ink_colour: u32) -> AnyElement {
    div()
        .debug_selector(|| "identity-ordinal".into())
        .flex_none()
        .text_size(px(Style::Waybill.project_size(ink.text_size)))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(ink_colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&part.shaped()))
        .into_any_element()
}

/// The expanded ticket's project line: semibold at twice the body size in the
/// project face, in a row of its measured height.
fn project_line(
    project: &str,
    reading: Reading,
    ink: &Ink<'_>,
    size: f32,
    height: f32,
) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .h(px(height))
        .flex()
        .items_center()
        .text_size(px(size))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// The barcode's 62 × 15 px box with one bar per [`barcode`] entry.
fn barcode_element(hash: u32, ink: u32) -> AnyElement {
    div()
        .debug_selector(|| "identity-barcode".into())
        .relative()
        .flex_none()
        .w(px(BARCODE_WIDTH))
        .h(px(BARCODE_HEIGHT))
        .children(barcode(hash).into_iter().map(|bar| {
            div()
                .absolute()
                .left(px(bar.x))
                .top(px(0.))
                .w(px(bar.width))
                .h(px(BARCODE_HEIGHT))
                .bg(rgb(ink))
                .into_any_element()
        }))
        .into_any_element()
}

/// The punched symbol at `mask`: the die cut for the commit's renderer inputs
/// in `reading.text`, knocked out in the plate ground — the ticket's own paper
/// in the expanded plate and the tab ground in the folded tab (PRD §27). With
/// no accepted slot it draws no glyph, and the box is never filled with a
/// stock tile of its own.
fn symbol(display: &Display, mask: Rect, reading: Reading) -> AnyElement {
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .flex_none()
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    match glyph(display, mask, reading.text, reading.ground) {
        Some(glyph) => box_.child(glyph),
        None => box_,
    }
    .into_any_element()
}

/// The die-cut glyph inside a symbol box, painted through the cached GPUI
/// paths: the C1 ink block with the form knocked out, or the form with its C2
/// rails or C3 rules.
fn glyph(display: &Display, mask: Rect, ink: u32, knockout: u32) -> Option<AnyElement> {
    let inputs = display.commit.art.inputs?;
    let (form, cut) = (inputs.form, inputs.cut);
    Some(
        div()
            .debug_selector(|| "identity-sign".into())
            .absolute()
            .size_full()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let painter = window.window_handle().window_id().as_u64();
                        let area = super::paint::mask_at(bounds, mask);
                        let mut draw = |shape: Shape, colour: u32| {
                            if let Some(path) =
                                sign::waybill_filled(painter, form, cut, shape, area)
                            {
                                window.paint_path(path, rgb(colour));
                            }
                        };
                        match cut {
                            1 => {
                                draw(Shape::Block, ink);
                                draw(Shape::Form, knockout);
                            }
                            2 => {
                                draw(Shape::Form, ink);
                                draw(Shape::Rails, ink);
                            }
                            3 => {
                                draw(Shape::Form, ink);
                                draw(Shape::Rules, ink);
                            }
                            _ => draw(Shape::Form, ink),
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
            .into_any_element(),
    )
}
