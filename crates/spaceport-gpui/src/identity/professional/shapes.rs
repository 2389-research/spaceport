// ABOUTME: Professional's plain geometry: the shape list, the Atlas desktop-icon families, the chassis, the graduated title, the status rail and the strip.
// ABOUTME: Raw stops and coordinates only: the inks and GPUI paints live beside this file.

use super::super::palette;
use super::*;

/// One painted primitive of the Professional branch, in sheet pixels: a filled
/// rectangle, a left-to-right gradient, a stroked segment or polyline, or a
/// disc. The geometry returns these raw stops; [`inks::paint_ink`] maps them to
/// the session dye, colour mode and AX-02 floor.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Shape {
    /// A filled axis-aligned rectangle.
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        ink: u32,
    },
    /// The graduated title rail: the Atlas `grad(3, 0, W − 3, 0, '#0a246a',
    /// '#a6caf0')` across its own bounds. Its two stops are the one gradient in
    /// the branch, and [`inks::title`] resolves and holds them.
    TitleRail {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    /// A stroked segment `from → to`.
    Line {
        from: (f32, f32),
        to: (f32, f32),
        ink: u32,
        width: f32,
    },
    /// An open stroked polyline.
    Polyline {
        points: Vec<(f32, f32)>,
        ink: u32,
        width: f32,
    },
    /// A disc, filled and/or stroked.
    Disc {
        centre: (f32, f32),
        radius: f32,
        fill: Option<u32>,
        stroke: Option<(u32, f32)>,
    },
}

impl Shape {
    /// The raw inks this shape paints, in painting order.
    #[cfg(test)]
    pub(crate) fn inks(&self) -> Vec<u32> {
        match self {
            Self::Rect { ink, .. } | Self::Line { ink, .. } | Self::Polyline { ink, .. } => {
                vec![*ink]
            }
            Self::TitleRail { .. } => vec![TITLE_DARK, TITLE_LIGHT],
            Self::Disc { fill, stroke, .. } => fill
                .iter()
                .copied()
                .chain(stroke.map(|(ink, _)| ink))
                .collect(),
        }
    }
}

/// `F`'s clamped index: past the study's five objects the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the study's four icon classes the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The desktop icon class the Atlas `desktopIcon(0, …)` bank selects:
/// `kind = (0 + C) % 4` — `0` computer, `1` diskette, `2` program, `3` the
/// white square with the palm.
pub(crate) fn icon_class(cut: u8) -> u8 {
    clamped_cut(cut)
}

/// The primary machine's object or the icon class's object: the Atlas
/// `styleOf` value `F`.
pub(crate) fn icon_object(form: u8) -> u8 {
    clamped_form(form)
}

/// The secondary machine's `who`: the Atlas `(id + 1) % 5`, which is never the
/// primary's own, so collapse never swaps the two. Only the computer class
/// reads it; the other classes draw [`icon_object`] (`F`) on both machines.
pub(crate) fn secondary_form(form: u8) -> u8 {
    (clamped_form(form) + SECONDARY_AHEAD) % 5
}

/// The title rail's height at `text_size`: the Atlas 22 units, or the title
/// line plus the rail's 2-unit pads when 200% text outgrows it (AX-02).
pub(crate) fn title_height(text_size: f32) -> f32 {
    TITLE_BAR.max(project_size(text_size) + 2. * TITLE_PAD)
}

/// The title line's shaped size: `15 / 12` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The oversized host's shaped size: `30 / 12` times the body.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The separator rules' vertical span: the first rule's y through the last
/// rule's bottom edge.
pub(crate) fn rule_band() -> f32 {
    (RULE_COUNT - 1) as f32 * RULE_PITCH + 1.
}

/// The white document's height at `text_size`: the 55-unit Atlas document, or
/// the host's 5-unit pad, the oversized host, its 7-unit gap, the separator
/// band and the 6-unit pad under it when larger text outgrows it (AX-02).
pub(crate) fn document_height(text_size: f32) -> f32 {
    let content = V_PAD + host_size(text_size) + LINE_GAP + rule_band() + RULE_BOTTOM_PAD;
    DOCUMENT_HEIGHT.max(content)
}

/// The status rail's height at `text_size`: the Atlas 22 units, or the body
/// line plus its 4-unit pads when 200% text outgrows it (AX-02).
pub(crate) fn rail_height(text_size: f32) -> f32 {
    RAIL_HEIGHT.max(text_size + 2. * RAIL_PAD)
}

/// The document's top edge at `text_size`: the title rail's 3-unit frame, the
/// rail and the 2-unit gap under it, and never above the Atlas 27.
pub(crate) fn document_top(text_size: f32) -> f32 {
    DOCUMENT_TOP.max(TITLE_TOP + title_height(text_size) + DOCUMENT_GAP)
}

/// The status rail's top edge at `text_size`: the document and the 3-unit gap
/// under it.
pub(crate) fn rail_top(text_size: f32) -> f32 {
    document_top(text_size) + document_height(text_size) + RAIL_GAP
}

/// The expanded plate's height at `text_size`: the 111-unit Atlas plate, or the
/// grown title rail, document and status rail with the 4-unit bottom margin
/// when larger text outgrows it (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    let needed = rail_top(text_size) + rail_height(text_size) + BOTTOM_MARGIN;
    PLATE_HEIGHT.max(needed)
}

/// The folded tab's title column for a `width`-wide tab: returns `(x, width)`
/// in tab pixels, centred between the leading icon box (`inset + mark +
/// mark_gap`) and the reserved trailing control bevel (`inset + 18 + 5`), and
/// capped at the Atlas 111 units.
pub(crate) fn tab_title_box(width: f32) -> (f32, f32) {
    let left = TAB.inset + TAB.mark + TAB.mark_gap;
    let right = width - TAB.inset - TAB_TRAIL;
    let available = (right - left).max(0.);
    let title = TAB_TITLE_MAX.min(available);
    (left + (available - title) / 2., title)
}

/// The word room inside status box `index`: its right edge less the Atlas text
/// lead for that box.
pub(crate) fn status_room(index: usize) -> f32 {
    let (x, width) = STATUS_BOXES[index];
    x + width - STATUS_LEADS[index]
}

/// A filled rectangle pushed onto `out`.
fn rect(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, ink: u32) {
    out.push(Shape::Rect {
        x,
        y,
        width,
        height,
        ink,
    });
}

/// A `l`-unit rectangle outline in `ink`: `edge(x, y, w, h, v, l)`.
fn edge(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, ink: u32, l: f32) {
    rect(out, x, y, width, l, ink);
    rect(out, x, y + height - l, width, l, ink);
    rect(out, x, y, l, height, ink);
    rect(out, x + width - l, y, l, height, ink);
}

/// The Atlas `rail(x, y, w, h, light, shade, 1)`: the one-unit light top/left
/// and the one-unit shade bottom/right.
fn rail(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, light: u32, shade: u32) {
    rect(out, x, y, width, 1., light);
    rect(out, x, y, 1., height, light);
    rect(out, x + width - 1., y, 1., height, shade);
    rect(out, x, y + height - 1., width, 1., shade);
}

/// The Atlas `bevel(x, y, w, h, v, down)`: the fill, the outer rail and the
/// inner rail `1` unit in.
fn bevel(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, v: u32, down: bool) {
    rect(out, x, y, width, height, v);
    rail(
        out,
        x,
        y,
        width,
        height,
        if down { GREY } else { WHITE },
        if down { WHITE } else { BLACK },
    );
    rail(
        out,
        x + 1.,
        y + 1.,
        width - 2.,
        height - 2.,
        if down { INK } else { BEVEL_LIGHT },
        if down { BEVEL_SHADE } else { GREY },
    );
}

/// The Atlas `xmark(x, y, v)`: the 8-step × close cross of 2 × 1 strokes.
fn xmark(out: &mut Vec<Shape>, x: f32, y: f32) {
    for q in 0..XMARK_ARMS {
        let step = q as f32;
        rect(out, x + step, y + step, 2., 1., INK);
        rect(out, x + 7. - step, y + step, 2., 1., INK);
    }
}

/// The Atlas `winControls`' first control: the minimize bevel `bevel(x, y, 18,
/// 17)` and its `rect(x + 4, y + 12, 8, 2, K)` bar. The folded tab keeps this
/// one alone (PRD §66: "Retain one bevel on the right"). The Atlas `bevel`
/// defaults its fill to `G` (`#c0c0c0`, [`SILVER`]), not the chassis `v`.
fn minimize(out: &mut Vec<Shape>, x: f32, y: f32) {
    bevel(out, x, y, CONTROL_BOX, CONTROL_HEIGHT, SILVER, false);
    rect(
        out,
        x + CONTROL_BAR_LEFT,
        y + CONTROL_BAR_TOP,
        CONTROL_BAR_WIDTH,
        CONTROL_BAR_HEIGHT,
        INK,
    );
}

/// The Atlas `winControls(x, y)`: the minimize control, the maximize bevel with
/// its `edge` and top rule, and the close bevel with its `xmark`.
fn win_controls(out: &mut Vec<Shape>, x: f32, y: f32) {
    minimize(out, x, y);
    bevel(
        out,
        x + CONTROL_STEP,
        y,
        CONTROL_BOX,
        CONTROL_HEIGHT,
        SILVER,
        false,
    );
    edge(
        out,
        x + MAXIMIZE_LEFT,
        y + MAXIMIZE_TOP,
        MAXIMIZE_WIDTH,
        MAXIMIZE_HEIGHT,
        INK,
        1.,
    );
    rect(
        out,
        x + MAXIMIZE_LEFT,
        y + MAXIMIZE_TOP + 1.,
        MAXIMIZE_WIDTH,
        1.,
        INK,
    );
    bevel(
        out,
        x + CLOSE_LEFT,
        y,
        CLOSE_BOX,
        CONTROL_HEIGHT,
        SILVER,
        false,
    );
    xmark(out, x + XMARK_LEFT, y + XMARK_TOP);
}

/// The Atlas `folder(x, y, s, v)`: the 17 × 12 body, its tab, the paper face,
/// the eight ruled lines and their shadows.
fn folder(out: &mut Vec<Shape>, x: f32, y: f32, s: f32, v: u32) {
    let r = |out: &mut Vec<Shape>, u: f32, w: f32, width: f32, height: f32, ink: u32| {
        rect(out, x + u * s, y + w * s, width * s, height * s, ink);
    };
    r(out, 0., 2., 17., 12., INK);
    r(out, 1., 0., 7., 3., INK);
    r(out, 2., 1., 5., 2., v);
    r(out, 1., 3., 15., 10., v);
    r(out, 3., 4., 12., 8., WHITE);
    r(out, 4., 5., 8., 1., SILVER);
    for i in 0..9 {
        let u = 3. - (i / 3) as f32;
        let row = 6. + i as f32;
        r(out, u, row, 17., 1., INK);
        if i > 0 && i < 8 {
            r(out, u + 1., row, 15., 1., if i == 1 { WHITE } else { v });
        }
    }
}

/// The Atlas `disk(x, y, r, fill, stroke, l)` pushed onto `out`.
fn disc(
    out: &mut Vec<Shape>,
    centre: (f32, f32),
    radius: f32,
    fill: Option<u32>,
    stroke: Option<(u32, f32)>,
) {
    out.push(Shape::Disc {
        centre,
        radius,
        fill,
        stroke,
    });
}

/// The Atlas `rule(x, y, u, v, col, l)` pushed onto `out`.
fn rule(out: &mut Vec<Shape>, from: (f32, f32), to: (f32, f32), ink: u32, width: f32) {
    out.push(Shape::Line {
        from,
        to,
        ink,
        width,
    });
}

/// The Atlas `shape(pts, null, stroke, l)` open polyline pushed onto `out`.
fn polyline(out: &mut Vec<Shape>, points: Vec<(f32, f32)>, ink: u32, width: f32) {
    out.push(Shape::Polyline { points, ink, width });
}

/// The Atlas `rawcomputer(x, y, s, who)`: the five workstation silhouettes,
/// their frames in `Z`, their fill `a`, highlight `b`, shadow `d`, screen and
/// details, all in the computer's own scale `s`. The branch calls `computer`
/// without its `mono` flag, so the colour bodies are drawn and the mode ramps
/// neutralise them.
fn rawcomputer(out: &mut Vec<Shape>, x: f32, y: f32, s: f32, who: u8) {
    let who = usize::from(clamped_form(who));
    let a = COMPUTER_BODY[who];
    let b = palette::blend(a, WHITE, COMPUTER_HIGHLIGHT_SHARE);
    let d = palette::blend(a, BLACK, COMPUTER_SHADOW_SHARE);
    let screen = COMPUTER_SCREEN[who];
    let r = |out: &mut Vec<Shape>, u: f32, v: f32, width: f32, height: f32, ink: u32| {
        rect(out, x + u * s, y + v * s, width * s, height * s, ink);
    };
    let frame = |out: &mut Vec<Shape>, u: f32, v: f32, width: f32, height: f32, f: u32| {
        r(out, u, v + 1., width, height - 2., BLACK);
        r(out, u + 1., v, width - 2., height, BLACK);
        r(out, u + 1., v + 1., width - 2., height - 2., f);
        r(out, u + 1., v + 1., width - 2., 1., WHITE);
        r(out, u + 1., v + 2., 1., height - 4., b);
        r(out, u + width - 2., v + 2., 1., height - 3., d);
        r(out, u + 2., v + height - 2., width - 3., 1., d);
    };
    if who == 4 {
        frame(out, 2., 1., 20., 6., a);
        frame(out, 2., 9., 20., 6., a);
        frame(out, 2., 17., 20., 6., a);
        for j in 0..3 {
            let row = 3. + 8. * j as f32;
            r(out, 4., row, 9., 2., INK);
            r(out, 17., row, 3., 2., LEAF);
        }
    } else if who == 0 {
        frame(out, 3., 1., 18., 21., a);
        r(out, 5., 22., 14., 1., BLACK);
        r(out, 6., 23., 12., 1., BLACK);
        frame(out, 5., 3., 14., 12., d);
        r(out, 7., 5., 10., 8., screen);
        r(out, 9., 7., 1., 2., INK);
        r(out, 14., 7., 1., 2., INK);
        r(out, 10., 11., 4., 1., INK);
        r(out, 9., 10., 1., 1., INK);
        r(out, 14., 10., 1., 1., INK);
        r(out, 12., 17., 6., 1., INK);
        r(out, 5., 17., 2., 2., COMPUTER_LED);
    } else if who == 1 {
        frame(out, 0., 3., 17., 14., a);
        r(out, 2., 5., 13., 10., INK);
        r(out, 3., 6., 11., 8., screen);
        r(out, 4., 7., 9., 2., d);
        r(out, 5., 10., 4., 1., INK);
        r(out, 5., 12., 6., 1., INK);
        r(out, 6., 17., 5., 3., INK);
        frame(out, 2., 19., 14., 4., a);
        frame(out, 17., 1., 7., 22., a);
        for j in [4., 6., 15., 17., 19.] {
            r(out, 19., j, 3., 1., INK);
        }
        r(out, 19., 10., 2., 2., LEAF);
    } else if who == 2 {
        frame(out, 2., 3., 20., 15., a);
        r(out, 4., 5., 16., 11., INK);
        r(out, 5., 6., 14., 9., screen);
        r(out, 7., 8., 5., 1., INK);
        frame(out, 0., 17., 24., 5., a);
        r(out, 5., 19., 14., 1., INK);
    } else {
        for j in 0..3 {
            let shift = 2. * j as f32;
            frame(out, 6. - shift, 1. + 3. * j as f32, 17., 17., a);
            r(out, 9. - shift, 2. + 3. * j as f32, 10., 6., WHITE);
            r(out, 8. - shift, 10. + 3. * j as f32, 12., 6., SILVER);
            r(out, 10. - shift, 12. + 3. * j as f32, 7., 1., INK);
        }
    }
}

/// The Atlas `rawdiskette(x, y, z)`: the five 3½-inch diskette objects.
fn rawdiskette(out: &mut Vec<Shape>, x: f32, y: f32, z: f32, who: u8) {
    match clamped_form(who) {
        0 => {
            rect(out, x - 10. * z, y - 10. * z, 20. * z, 20. * z, INK);
            rect(out, x - 8. * z, y - 9. * z, 16. * z, 8. * z, WHITE);
            rect(out, x - 6. * z, y - 6. * z, 12. * z, 2. * z, INK);
            rect(out, x - 5. * z, y + 4. * z, 10. * z, 6. * z, SILVER);
            rect(out, x + z, y + 5. * z, 2. * z, 4. * z, INK);
        }
        1 => {
            disc(out, (x, y), 10. * z, Some(WHITE), Some((INK, 1.6 * z)));
            disc(out, (x, y), 4. * z, Some(SILVER), Some((INK, 1.4 * z)));
            rule(
                out,
                (x - 6. * z, y - 5. * z),
                (x - 4. * z, y - 7. * z),
                INK,
                1.6 * z,
            );
            rule(
                out,
                (x + 5. * z, y + 5. * z),
                (x + 7. * z, y + 3. * z),
                INK,
                1.6 * z,
            );
        }
        2 => {
            for j in 0..3 {
                let row = -8. + 6. * j as f32;
                rect(out, x - 10. * z, y + row * z, 20. * z, 5. * z, INK);
                rect(out, x - 8. * z, y + (row + 1.) * z, 11. * z, 2. * z, SILVER);
                rect(out, x + 6. * z, y + (row + 1.) * z, 2. * z, 2. * z, WHITE);
            }
        }
        3 => {
            rect(out, x - 8. * z, y - 10. * z, 16. * z, 20. * z, WHITE);
            edge(out, x - 8. * z, y - 10. * z, 16. * z, 20. * z, INK, 2. * z);
            for h in [-4., 0., 4.] {
                rect(out, x - 4. * z, y + h * z, 8. * z, 2. * z, INK);
            }
        }
        _ => {
            rect(out, x - 11. * z, y - 7. * z, 22. * z, 14. * z, INK);
            for dx in [-5., 5.] {
                disc(out, (x + dx * z, y), 3.3 * z, Some(WHITE), None);
            }
            rect(out, x - 8. * z, y + 5. * z, 16. * z, 2. * z, GREY);
        }
    }
}

/// The Atlas `rawprogram(x, y, z)`: the five application objects — a folder, a
/// magnifier, an envelope, a disk with a grid and a clock.
fn rawprogram(out: &mut Vec<Shape>, x: f32, y: f32, z: f32, who: u8) {
    match clamped_form(who) {
        0 => folder(out, x - 10. * z, y - 8. * z, z, YELLOW),
        1 => {
            disc(
                out,
                (x - 2. * z, y - 2. * z),
                7. * z,
                Some(WHITE),
                Some((NAVY, 2. * z)),
            );
            rule(
                out,
                (x + 3. * z, y + 3. * z),
                (x + 10. * z, y + 10. * z),
                INK,
                4. * z,
            );
            disc(out, (x - 4. * z, y - 4. * z), 2. * z, Some(ICE), None);
        }
        2 => {
            rect(out, x - 10. * z, y - 7. * z, 20. * z, 14. * z, WHITE);
            edge(out, x - 10. * z, y - 7. * z, 20. * z, 14. * z, INK, 1.6 * z);
            polyline(
                out,
                vec![
                    (x - 10. * z, y - 7. * z),
                    (x, y + z),
                    (x + 10. * z, y - 7. * z),
                ],
                NAVY,
                1.6 * z,
            );
        }
        3 => {
            rect(out, x - 8. * z, y - 10. * z, 16. * z, 20. * z, SILVER);
            edge(out, x - 8. * z, y - 10. * z, 16. * z, 20. * z, INK, 1.4 * z);
            rect(out, x - 5. * z, y - 7. * z, 10. * z, 4. * z, PROGRAM_GREEN);
            for j in 0..3 {
                for q in 0..3 {
                    rect(
                        out,
                        x + (-5. + 4. * j as f32) * z,
                        y + (-1. + 3. * q as f32) * z,
                        2. * z,
                        2. * z,
                        INK,
                    );
                }
            }
        }
        _ => {
            disc(out, (x, y), 9. * z, Some(WHITE), Some((INK, 2. * z)));
            rule(out, (x, y), (x + 4. * z, y - 5. * z), INK, 2. * z);
            rule(out, (x, y), (x - 6. * z, y - 3. * z), NAVY, 2. * z);
            rect(out, x - 3. * z, y - 12. * z, 6. * z, 3. * z, PROGRAM_NAV);
        }
    }
}

/// The Atlas `rawpalm(x, y, r, col)`: the five pocket-organizer objects.
fn rawpalm(out: &mut Vec<Shape>, x: f32, y: f32, r: f32, col: u32, who: u8) {
    let k = r / 10.;
    match clamped_form(who) {
        0 => {
            edge(out, x - 9. * k, y - 9. * k, 18. * k, 18. * k, col, 2. * k);
            polyline(
                out,
                vec![
                    (x - 7. * k, y - 2. * k),
                    (x - 2. * k, y + 4. * k),
                    (x + 10. * k, y - 9. * k),
                ],
                col,
                3. * k,
            );
        }
        1 => {
            rect(out, x - 9. * k, y - 10. * k, 18. * k, 20. * k, col);
            for j in [-5., 0., 5.] {
                rect(
                    out,
                    x - 6. * k,
                    y + j * k,
                    12. * k,
                    2. * k,
                    if col == WHITE { INK } else { PALM_GREEN },
                );
            }
        }
        2 => {
            disc(out, (x, y), 9. * k, None, Some((col, 2. * k)));
            rule(out, (x, y), (x, y - 6. * k), col, 2. * k);
            rule(out, (x, y), (x + 6. * k, y + 3. * k), col, 2. * k);
        }
        3 => {
            rect(out, x - 2. * k, y - 10. * k, 4. * k, 13. * k, col);
            disc(out, (x, y + 8. * k), 2.4 * k, Some(col), None);
        }
        _ => {
            for j in 0..3 {
                let row = j as f32 * 7. - 7.;
                disc(out, (x - 8. * k, y + row * k), 2. * k, Some(col), None);
                rect(out, x - 3. * k, y + (row - 1.) * k, 13. * k, 3. * k, col);
            }
        }
    }
}

/// The Atlas `desktopIcon(f, x, y, z, who)` for the fixed bank `B = 0`:
/// `kind = (0 + C) % 4` selects the class. The Atlas forwards `who` to
/// `rawcomputer` alone; `rawdiskette`, `rawprogram` and `rawpalm` take no `who`
/// and branch on the session's own `id` (= `F`), so a secondary machine only
/// changes its body when the class is the computer.
fn desktop_icon(out: &mut Vec<Shape>, cut: u8, form: u8, who: u8, x: f32, y: f32, z: f32) {
    let object = icon_object(form);
    match icon_class(cut) {
        0 => rawcomputer(out, x - 10.8 * z, y - 10.8 * z, z * 0.9, who),
        1 => rawdiskette(out, x, y, z, object),
        2 => rawprogram(out, x, y, z, object),
        _ => {
            rect(out, x - 11. * z, y - 11. * z, 22. * z, 22. * z, WHITE);
            rawpalm(out, x, y, z * 10., INK, object);
        }
    }
}

/// The Atlas `computer(x, y, s, who)`: the bank-0 desktop icon centred at
/// `(x + 12s, y + 12s)` and scaled by `s · 1.07`.
fn computer(out: &mut Vec<Shape>, cut: u8, form: u8, who: u8, x: f32, y: f32, s: f32) {
    desktop_icon(out, cut, form, who, x + 12. * s, y + 12. * s, s * 1.07);
}

/// The graduated title rail `rect(3, 3, width − 6, height)`: its two stops run
/// from the rail's own left edge to its right.
fn title_rail(out: &mut Vec<Shape>, width: f32, height: f32) {
    out.push(Shape::TitleRail {
        x: TITLE_LEFT,
        y: TITLE_TOP,
        width: width - TITLE_SIDE,
        height,
    });
}

/// The three separator rules `rect(15, 69 + 3j, 150 + 41j, 1, colour)` under
/// the host.
fn separator_rules(out: &mut Vec<Shape>, text_size: f32, top: f32) {
    let first = top + V_PAD + host_size(text_size) + LINE_GAP;
    for (index, colour) in RULES.iter().enumerate() {
        let step = index as f32;
        rect(
            out,
            RULE_LEFT,
            first + RULE_PITCH * step,
            RULE_WIDTH + RULE_STRETCH * step,
            1.,
            *colour,
        );
    }
}

/// The right-hand icon cluster: the primary machine `F` and the secondary
/// `(F + 1) mod 5` beside it, which never replaces it on collapse.
fn machines(out: &mut Vec<Shape>, form: u8, cut: u8, width: f32, top: f32) {
    computer(
        out,
        cut,
        form,
        form,
        width - PRIMARY_RIGHT,
        top + PRIMARY_TOP,
        PRIMARY_SCALE,
    );
    computer(
        out,
        cut,
        form,
        secondary_form(form),
        width - SECONDARY_RIGHT,
        top + SECONDARY_TOP,
        SECONDARY_SCALE,
    );
}

/// The eight signal bars `rect(216 + 10j, 61 − 3j, 7, 5 + 3j, …)` above the
/// separator rules, lit while `j <= 3 + 3·sin(2t)`.
fn signal_bars(out: &mut Vec<Shape>, top: f32, elapsed: f64) {
    for index in 0..BAR_COUNT {
        let j = index as f32;
        rect(
            out,
            BAR_LEFT + BAR_PITCH * j,
            top + BAR_TOP - BAR_RISE * j,
            BAR_WIDTH,
            BAR_FLOOR + BAR_GROWTH * j,
            if bar_lit(index, elapsed) {
                BAR_LIT
            } else {
                BAR_DARK
            },
        );
    }
}

/// The white document `rect(4, 27, W − 8, 55, L)` with its nav strip, the
/// separator rules, the icon cluster and the signal bars.
fn document(out: &mut Vec<Shape>, form: u8, cut: u8, text_size: f32, width: f32, elapsed: f64) {
    let top = document_top(text_size);
    rect(
        out,
        DOCUMENT_LEFT,
        top,
        width - DOCUMENT_SIDE,
        document_height(text_size),
        WHITE,
    );
    rect(
        out,
        DOCUMENT_LEFT,
        top,
        NAV_WIDTH,
        document_height(text_size),
        NAV,
    );
    separator_rules(out, text_size, top);
    machines(out, form, cut, width, top);
    signal_bars(out, top, elapsed);
}

/// The three-part status rail `bevel(x, 85, w, 22, v, true)` under the
/// document.
fn status_rail(out: &mut Vec<Shape>, text_size: f32) {
    let top = rail_top(text_size);
    let height = rail_height(text_size);
    for (x, width) in STATUS_BOXES {
        bevel(out, x, top, width, height, CHASSIS, true);
    }
}

/// The grip `rule(W − 6 − 4j, H − 5, W − 6, H − 5 − 4j, V)` in the plate's lower
/// right corner.
fn grip(out: &mut Vec<Shape>, width: f32, height: f32) {
    for j in 0..GRIP_COUNT {
        let step = GRIP_PITCH * j as f32;
        rule(
            out,
            (width - GRIP_SIDE - step, height - GRIP_BOTTOM),
            (width - GRIP_SIDE, height - GRIP_BOTTOM - step),
            GREY,
            1.,
        );
    }
}

/// The expanded plate's static shapes for `form`, `cut` at `text_size` on a
/// `width × height` plate: the chassis bevel, the graduated title rail with its
/// icon well, primary machine and window controls, the white document with its
/// nav strip, separator rules, machines and signal bars, the status rail and
/// the grip.
pub(crate) fn expanded_shapes(
    form: u8,
    cut: u8,
    text_size: f32,
    width: f32,
    height: f32,
    elapsed: f64,
) -> Vec<Shape> {
    let form = clamped_form(form);
    let cut = clamped_cut(cut);
    let mut out = Vec::new();
    let title = title_height(text_size);
    let shift = (title - TITLE_BAR) / 2.;
    bevel(&mut out, 0., 0., width, height, CHASSIS, false);
    title_rail(&mut out, width, title);
    rect(
        &mut out,
        WELL_LEFT,
        WELL_TOP + shift,
        WELL_WIDTH,
        WELL_HEIGHT,
        WELL,
    );
    computer(
        &mut out,
        cut,
        form,
        form,
        ICON_LEFT,
        ICON_TOP + shift,
        ICON_SCALE,
    );
    win_controls(&mut out, width - CONTROLS_RIGHT, CONTROLS_TOP + shift);
    document(&mut out, form, cut, text_size, width, elapsed);
    status_rail(&mut out, text_size);
    grip(&mut out, width, height);
    out
}

/// The folded tab's strip shapes on a `width × height` tab: the chassis bevel,
/// the graduated title filling the frame, the light 26 px icon well at the
/// leading inset and the one 18 × 17 control bevel reserved on the trailing
/// side. The icon is the separate [`tab_icon_shapes`] canvas inside the art box.
pub(crate) fn tab_shapes(width: f32, height: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    bevel(&mut out, 0., 0., width, height, CHASSIS, false);
    title_rail(&mut out, width, height - TITLE_SIDE);
    rect(
        &mut out,
        TAB.inset,
        (height - TAB.mark) / 2.,
        TAB.mark,
        TAB.mark,
        WELL,
    );
    let strip_top = (height - MINI_STRIP_HEIGHT) / 2.;
    minimize(
        &mut out,
        width - TAB.inset - TAB_CONTROL_OUTER,
        strip_top + TAB_CONTROL_TOP,
    );
    // The folded tab never reads the clock and draws no signal bars.
    out
}

/// The mini icon's shapes inside the 22-unit well: the Atlas
/// `computer(4, 6, .86)`, rebased from the well's corner `(4, 5)` to the art
/// box's own origin.
pub(crate) fn tab_icon_shapes(form: u8, cut: u8) -> Vec<Shape> {
    let mut out = Vec::new();
    computer(
        &mut out,
        cut,
        form,
        form,
        MINI_ICON.0 - MINI_WELL_ORIGIN.0,
        MINI_ICON.1 - MINI_WELL_ORIGIN.1,
        MINI_ICON_SCALE,
    );
    out
}

/// The drawing operations one expanded plate paints at most, at the standard
/// text size: the branch's chassis bevel, title rail, icon well, primary
/// machine, three window controls, the document with its nav strip, rules,
/// machines and eight bars, the three status bevels and the grip. An explicit
/// bounded proxy, not a frame time — the native frame and GPU cost stays owed on
/// #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 191;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's shapes at the standard plate and text size, or the folded tab's
/// strip shapes plus its mini icon. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => {
            expanded_shapes(form, cut, LINE_SIZE, PLATE_WIDTH, PLATE_HEIGHT, 0.).len()
        }
        Density::Tab => tab_shapes(TAB.width, TAB.height).len() + tab_icon_shapes(form, cut).len(),
    }
}
