// ABOUTME: International's painter: the oversized host, the dye block, the rules matrix, registration bar and knockout.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 17's painted plate (PRD §42), inside [`super`]'s constants: the
//! square 336 × 96 plate in its pale stock with its 1 px edge, the full-height
//! 90 px dye block with the reversed ordinal and `F`'s × `1 + C` rule matrix in
//! its top 55 × 18 area, the registration bar below the host with the narrow
//! knockout at `204 + (t · 12 mod 28)`, the oversized host flush left with the
//! project and code under it, and the folded tab's 28 px box holding the
//! 25 × 22 matrix in solid ink at rest.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s block inks,
//! every rectangle from [`super`]'s geometry and every size from the
//! supermodule: this module chooses none of them. The expanded plate's
//! knockout is the only thing that reads a clock, through [`super::knockout_offset`],
//! which stands at offset zero where the plate may not animate; the rules
//! matrix, the block and the ordinal never move.

use gpui::{
    AnyElement, Bounds, Font, FontWeight, Pixels, ShapedLine, SharedString, TextRun, Window,
    canvas, div, fill, point, prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::super::permutation::Inputs;
use super::{
    BAR_HEIGHT, BAR_WIDTH, BLOCK_WIDTH, BLOCK_X, BORDER, KNOCKOUT_WIDTH, ORDINAL_CENTER_X,
    TEXT_LEAD, TEXT_TRAIL, ordinal_baseline, ordinal_fit, ordinal_size,
};

/// Everything the expanded plate's art canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Art {
    /// `F` and `C` choose the rules matrix, or `None` where the workspace holds
    /// every slot and the plate keeps its fallback block and ordinal (H-06).
    inputs: Option<Inputs>,
    /// The knockout's offset in the bar, in `0..28`; zero at rest and in the
    /// folded tab.
    offset: f32,
}

/// The art one plate draws from `placement` and `ink`.
fn art(placement: &Placement, ink: &Ink<'_>) -> Art {
    let display = &placement.display;
    Art {
        inputs: display.commit.art.inputs,
        offset: match display.density {
            Density::Expanded => super::knockout_offset(ink.animates),
            Density::Tab => 0.,
        },
    }
}

/// The International body inside `paint::badge`'s plate: the plate and its art
/// (or the folded tab's matrix box) and the words the lead leaves.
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

/// The measured rect's area in the plate's own pixels, as the handoff clips the
/// plate around the anchor.
fn plate_area(placement: &Placement, plate: Rect) -> Rect {
    let rect = placement.rect;
    Rect::new(
        rect.left - plate.left,
        rect.top - plate.top,
        rect.width(),
        rect.height(),
    )
}

/// The expanded plate: its own square plate and edge, the art canvas, the
/// ordinal's canvas over the dye block and the words at the left.
fn expanded(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let area = plate_area(placement, plate);
    let art = art(placement, ink);
    let hue = super::hue(ink.tint, ink.theme.primary());
    let block = match art.inputs {
        Some(_) => super::block(reading, ink.color_mode, hue),
        None => super::fallback_block(reading),
    };
    let ordinal = placement
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Ordinal)
        .map(|part| part.shaped());
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    layers.push(art_layer(area, art, reading, block));
    if let Some(text) = ordinal {
        let font = crate::config::font_for(ink.mono);
        let natural = ordinal_size(ink.text_size);
        layers.push(ordinal_layer(area, text, block, font, natural));
    }
    layers.push(words(placement, metrics, reading, ink, area));
    div().children(layers).into_any_element()
}

/// The expanded plate's art canvas, under the `identity-international`
/// selector: the plate fill and edge, the dye block, the rules matrix, the
/// registration bar and the knockout.
fn art_layer(area: Rect, art: Art, reading: Reading, block: super::Block) -> AnyElement {
    div()
        .debug_selector(|| "identity-international".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_plate(bounds, window, art, reading, block),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The ordinal's canvas over the dye block, under the `identity-ordinal`
/// selector (the block is its box, so the ordinal is painted on the block and
/// never in the text column).
fn ordinal_layer(
    area: Rect,
    text: String,
    block: super::Block,
    font: Font,
    natural: f32,
) -> AnyElement {
    div()
        .debug_selector(|| "identity-ordinal".into())
        .absolute()
        .left(px(area.left + BLOCK_X))
        .top(px(area.top))
        .w(px(BLOCK_WIDTH))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_ordinal(window, bounds, &text, &font, natural, block.ink);
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The folded tab: the 28 px matrix box at the tab's leading inset, holding the
/// 25 × 22 matrix in solid ink when the workspace holds a slot, and the words
/// in the column the box leaves.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let rect = placement.rect;
    // The mask is the art box in the window's coordinates; the badge's 1 px
    // border shifts every child inward by that pixel, so the element subtracts
    // it to sit exactly on the box the measure step returned.
    let mask = Rect::new(
        placement.mask.left - plate.left - BORDER,
        placement.mask.top - plate.top - BORDER,
        placement.mask.width(),
        placement.mask.height(),
    );
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left))
        .top(px(mask.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    let box_ = match placement.display.commit.art.inputs {
        Some(inputs) => {
            let unit = metrics.mark / super::TAB_BOX;
            box_.child(
                div()
                    .debug_selector(|| "identity-international-tab".into())
                    .absolute()
                    .size_full()
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                paint_tab(bounds, window, inputs, reading, unit)
                            },
                        )
                        .absolute()
                        .size_full(),
                    ),
            )
        }
        None => box_,
    };
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        placement
            .display
            .line
            .iter()
            .map(|part| super::super::paint::part_of(part.role, &part.shaped(), reading, ink)),
    );
    let lead = metrics.inset + metrics.mark + metrics.mark_gap;
    div()
        .child(box_)
        .child(
            div()
                .absolute()
                .left(px(rect.left - plate.left - BORDER))
                .top(px(rect.top - plate.top - BORDER))
                .w(px(rect.width()))
                .h(px(rect.height()))
                .flex()
                .items_center()
                .pl(px(lead))
                .pr(px(metrics.inset))
                .child(line),
        )
        .into_any_element()
}

/// The expanded plate's words: the oversized host at the lead, then the project
/// and the code on one lower row kept clear of the registration bar (PRD §42).
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    area: Rect,
) -> AnyElement {
    let display = &placement.display;
    let host_size = super::host_size(ink.text_size);
    let project_size = Style::International.project_size(ink.text_size);
    let mut column = div().flex().flex_col().items_start().gap(px(metrics.gap));
    if let Some(host) = display.line.iter().find(|part| part.role == Role::Host) {
        column = column.child(
            div()
                .debug_selector(|| "identity-host".into())
                .flex_none()
                .text_size(px(host_size))
                .line_height(px(host_size))
                .text_font(ink.mono)
                .font_weight(crate::config::font_for(ink.mono).weight)
                .text_color(rgb(reading.text))
                .whitespace_nowrap()
                .child(crate::sidebar::label_text(&host.shaped())),
        );
    }
    let mut lower: Vec<AnyElement> = Vec::with_capacity(2);
    if let Some(project) = &display.project {
        lower.push(project_line(project, project_size, reading, ink));
    }
    if let Some(code) = display.line.iter().find(|part| part.role == Role::Code) {
        lower.push(
            div()
                .debug_selector(|| "identity-code".into())
                .flex_none()
                .text_size(px(ink.text_size))
                .line_height(px(ink.text_size))
                .text_font(ink.mono)
                .font_weight(crate::config::font_for(ink.mono).weight)
                .text_color(rgb(reading.muted))
                .whitespace_nowrap()
                .child(crate::sidebar::label_text(&code.shaped()))
                .into_any_element(),
        );
    }
    if !lower.is_empty() {
        column = column.child(
            div()
                .flex()
                .items_center()
                .gap(px(metrics.gap))
                .children(lower),
        );
    }
    div()
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .flex()
        .items_center()
        .pl(px(TEXT_LEAD))
        .pr(px(TEXT_TRAIL))
        .child(column)
        .into_any_element()
}

/// The expanded plate's project line: the configured project face at
/// [`Style::International`]'s scale, semibold, on the 1.0 line box the Atlas's
/// canvas baseline draws (PRD §42, AX-02).
fn project_line(project: &str, size: f32, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// `colour` as the `rrggbbaa` value [`rgba`] paints at full alpha.
fn opaque(colour: u32) -> u32 {
    (colour << 8) | 0xff
}

/// One solid rectangle at `(x, y)` in the window's pixels, `width` by `height`,
/// in `colour` (`rrggbb`).
fn quad(window: &mut Window, x: f32, y: f32, width: f32, height: f32, colour: u32) {
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        rgba(opaque(colour)),
    ));
}

/// Strokes a closed rectangle in the window's pixels in `colour` at `width`.
fn stroke_rect(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
    if points.len() < 2 || width <= 0. {
        return;
    }
    let mut builder = gpui::PathBuilder::stroke(px(width));
    for (index, &(x, y)) in points.iter().enumerate() {
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// Paints the plate itself: its pale stock, the full-height dye block, the
/// rules matrix, the registration bar and the knockout, then its 1 px edge
/// (Atlas `volumeArt()` International block and `folio.t16`'s square corners).
fn paint_plate(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    art: Art,
    reading: Reading,
    block: super::Block,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    // The plate in its forced-pale stock.
    quad(window, ox, oy, width, height, reading.ground);
    // The full-height dye block at the trailing edge, in the Atlas's darkening.
    quad(window, ox + BLOCK_X, oy, BLOCK_WIDTH, height, block.face);
    if let Some(inputs) = art.inputs {
        // The rules matrix inside the top 55 × 18 area of the block, in the
        // reversed ink.
        for cell in super::expanded_matrix(inputs.form, inputs.cut) {
            quad(
                window,
                ox + cell[0].0,
                oy + cell[0].1,
                cell[1].0 - cell[0].0,
                cell[3].1 - cell[0].1,
                block.ink,
            );
        }
        // The short registration bar in the plate's ink, and the narrow
        // knockout passing through it in the paper.
        let bar = super::registration_bar(height);
        quad(
            window,
            ox + bar[0].0,
            oy + bar[0].1,
            BAR_WIDTH,
            BAR_HEIGHT,
            reading.text,
        );
        let knockout = super::knockout(height, art.offset);
        quad(
            window,
            ox + knockout[0].0,
            oy + knockout[0].1,
            KNOCKOUT_WIDTH,
            BAR_HEIGHT,
            reading.ground,
        );
    }
    // The plate's 1 px edge, inset half a pixel so it lies inside the plate.
    let inset = BORDER / 2.;
    let edge = [
        (ox + inset, oy + inset),
        (ox + width - inset, oy + inset),
        (ox + width - inset, oy + height - inset),
        (ox + inset, oy + height - inset),
    ];
    stroke_rect(window, &edge, reading.edge, BORDER);
}

/// The ordinal shaped in the app's own text system at `size`.
fn shape(window: &Window, font: &Font, text: &str, size: f32) -> ShapedLine {
    window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(size),
        &[TextRun {
            len: text.len(),
            font: font.clone(),
            color: rgb(0xffffff).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }],
        None,
    )
}

/// Paints the ordinal centred in the block at [`ORDINAL_CENTER_X`], baseline
/// [`ordinal_baseline`], in `colour`, scaled only as far as the Atlas's
/// [`ORDINAL_MAX_WIDTH`](super::ORDINAL_MAX_WIDTH) needs (AX-02).
fn paint_ordinal(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    text: &str,
    font: &Font,
    natural: f32,
    colour: u32,
) {
    if text.is_empty() || natural <= 0. {
        return;
    }
    let line = shape(&*window, font, text, natural);
    let width = line.width().as_f32();
    let scale = ordinal_fit(width);
    let fitted = natural * scale;
    if fitted <= 0. || width <= 0. {
        return;
    }
    let centre = f32::from(bounds.origin.x) + (ORDINAL_CENTER_X - BLOCK_X);
    let baseline = f32::from(bounds.origin.y) + ordinal_baseline(f32::from(bounds.size.height));
    let start = centre - width * scale / 2.;
    let colour = rgb(colour).into();
    for run in &line.runs {
        for glyph in &run.glyphs {
            if glyph.is_emoji {
                continue;
            }
            let x = start + glyph.position.x.as_f32() * scale;
            let _ = window.paint_glyph(
                point(px(x), px(baseline)),
                run.font_id,
                glyph.id,
                px(fitted),
                colour,
            );
        }
    }
}

/// Paints the folded tab's matrix: the same rules and rows as the expanded
/// plate, on the Atlas's 25 × 22 box in the 28-unit mini canvas, in solid ink
/// (PRD §42: "Use solid ink without a gradient").
fn paint_tab(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    inputs: Inputs,
    reading: Reading,
    unit: f32,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let colour = super::ink(reading);
    for cell in super::tab_matrix(inputs.form, inputs.cut) {
        quad(
            window,
            ox + cell[0].0 * unit,
            oy + cell[0].1 * unit,
            (cell[1].0 - cell[0].0) * unit,
            (cell[3].1 - cell[0].1) * unit,
            colour,
        );
    }
}
