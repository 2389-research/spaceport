// ABOUTME: Tracker's plain geometry: the shape list, the dyed tab, the depth squares, the Atlas desktop-icon families and the document.
// ABOUTME: Raw stops and coordinates only: the inks and GPUI paints live beside this file.

use super::super::palette;
use super::*;

/// The GPUI angle of the tab's top-to-bottom gradient: `grad(0, 0, 0, y, …)`.
pub(crate) const VERTICAL: f32 = 180.;
/// The GPUI angle of the depth square's corner-to-corner gradient:
/// `grad(6, l, 21, l + 15, …)`.
pub(crate) const DIAGONAL: f32 = 135.;

/// The Atlas `bevel` inner rail's shade: `#e3e3e3` on the down bevel this
/// branch draws.
pub(crate) const BEVEL_SHADE: u32 = 0x00E3_E3E3;

/// One painted primitive of the Tracker branch, in sheet pixels: a filled
/// rectangle, a linear gradient, a stroked segment or polyline, or a disc. The
/// geometry returns these raw stops; [`inks::paint_ink`] maps them to the
/// session dye, colour mode and AX-02 floor.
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
    /// A filled rectangle with a two-stop linear gradient at `angle` degrees:
    /// [`VERTICAL`] top to bottom, [`DIAGONAL`] top-left to bottom-right.
    Gradient {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        from: u32,
        to: u32,
        angle: f32,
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
            Self::Gradient { from, to, .. } => vec![*from, *to],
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

/// The desktop icon class the Atlas `program(x, y, z)` = `desktopIcon(2, …)`
/// bank selects: `kind = (2 + C) % 4` — `0` computer, `1` diskette, `2`
/// program, `3` the white square with the palm. The PRD's `B = 2` is this
/// fixed program bank.
pub(crate) fn icon_class(cut: u8) -> u8 {
    (PROGRAM_BANK + clamped_cut(cut)) % 4
}

/// The object within the icon class: the Atlas `styleOf` value `F`.
pub(crate) fn icon_object(form: u8) -> u8 {
    clamped_form(form)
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

/// The Atlas `bevel(x, y, w, h, v, down)` as this branch uses it — the one
/// recessed call, `bevel(5, 31, W − 10, H − 36, L, true)`: the fill, the outer
/// `V`/`L` rail and the inner `K`/`#e3e3e3` rail `1` unit in.
fn bevel(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, v: u32) {
    rect(out, x, y, width, height, v);
    rail(out, x, y, width, height, GREY, WHITE);
    rail(
        out,
        x + 1.,
        y + 1.,
        width - 2.,
        height - 2.,
        INK,
        BEVEL_SHADE,
    );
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

/// The Atlas `shape(pts, null, stroke, l)` open polyline pushed onto `out`.
fn polyline(out: &mut Vec<Shape>, points: Vec<(f32, f32)>, ink: u32, width: f32) {
    out.push(Shape::Polyline { points, ink, width });
}

/// The beveled 15-unit depth square built into the tab: `rect(6, l, 15, 15,
/// grad(6, l, 21, l + 15, '#fff69f', '#dc9d05'))` under its `#644507` edge.
fn depth_square(out: &mut Vec<Shape>, top: f32) {
    out.push(Shape::Gradient {
        x: DEPTH_X,
        y: top,
        width: DEPTH_SIZE,
        height: DEPTH_SIZE,
        from: DEPTH_TOP,
        to: DEPTH_BOTTOM,
        angle: DIAGONAL,
    });
    edge(out, DEPTH_X, top, DEPTH_SIZE, DEPTH_SIZE, DEPTH_EDGE, 1.);
}

/// The Atlas stepped depth gadget `edge(stop − 23, l + 2, 13, 11, K)`,
/// `rect(stop − 17, l, 9, 7, yellow)` and `edge(stop − 17, l, 9, 7, K)`: the
/// trailing 23 units of the tab it stands in, at the depth square's own `top`.
fn depth_gadget(out: &mut Vec<Shape>, stop: f32, top: f32) {
    let left = stop - GADGET_TRAIL;
    edge(
        out,
        left,
        top + GADGET_DROP,
        GADGET_WIDTH,
        GADGET_HEIGHT,
        INK,
        1.,
    );
    rect(
        out,
        left + GADGET_INSET,
        top,
        GADGET_BODY_WIDTH,
        GADGET_BODY_HEIGHT,
        YELLOW,
    );
    edge(
        out,
        left + GADGET_INSET,
        top,
        GADGET_BODY_WIDTH,
        GADGET_BODY_HEIGHT,
        INK,
        1.,
    );
}

/// The Atlas `folder(x, y, s, v)`: the 17 × 12 body, its tab, the paper face,
/// the nine ruled lines and their shadows.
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

/// The Atlas `rawcomputer(x, y, s, mono, who)`: the five workstation
/// silhouettes, their frames in `Z`, their fill `a`, highlight `b`, shadow `d`,
/// screen and details, all in the computer's own scale `s`.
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

/// The Atlas `program(x, y, z)` = `desktopIcon(2, x, y, z)`: the bank
/// `B = 2` selects the class `(2 + C) % 4` and `who = F` the object.
fn desktop_icon(out: &mut Vec<Shape>, form: u8, cut: u8, x: f32, y: f32, z: f32) {
    let who = icon_object(form);
    match icon_class(cut) {
        0 => rawcomputer(out, x - 10.8 * z, y - 10.8 * z, z * 0.9, who),
        1 => rawdiskette(out, x, y, z, who),
        2 => rawprogram(out, x, y, z, who),
        _ => {
            rect(out, x - 11. * z, y - 11. * z, 22. * z, 22. * z, WHITE);
            rawpalm(out, x, y, z * 10., INK, who);
        }
    }
}

/// The expanded plate's desktop icon `program(40, 62, 2.12)`: the icon class
/// `C` and object `F` as raw shapes, at the document's own top.
#[cfg(test)]
pub(crate) fn icon_shapes(form: u8, cut: u8, text_size: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    desktop_icon(
        &mut out,
        form,
        cut,
        ICON_ORIGIN.0,
        document_top(text_size) + ICON_DROP,
        ICON_SCALE,
    );
    out
}

/// The expanded plate's static shapes for `form`, `cut` at `text_size` on a
/// `width × height` plate with a `stop`-wide tab: the dyed tab, its rail, the
/// beveled depth square and stepped gadget, the tab's trailing edge, the
/// document's top edge, its inner rail and raised sheet, the desktop icon, the
/// three corner rules and the three activity bars with `lit` lit.
pub(crate) fn expanded_shapes(
    form: u8,
    cut: u8,
    text_size: f32,
    width: f32,
    height: f32,
    stop: f32,
    lit: usize,
) -> Vec<Shape> {
    let form = clamped_form(form);
    let cut = clamped_cut(cut);
    let mut out = Vec::new();
    let tab = tab_height(text_size);
    let document = document_top(text_size);
    out.push(Shape::Gradient {
        x: BORDER,
        y: BORDER,
        width: stop - BORDER,
        height: tab - BORDER,
        from: TAB_TOP,
        to: TAB_BOTTOM,
        angle: VERTICAL,
    });
    rail(
        &mut out,
        BORDER,
        BORDER,
        stop - 2. * BORDER,
        tab - 2. * BORDER,
        RAIL_LIGHT,
        RAIL_SHADE,
    );
    depth_square(&mut out, DEPTH_Y);
    depth_gadget(&mut out, stop, DEPTH_Y);
    rect(&mut out, stop - BORDER, BORDER, BORDER, tab - BORDER, INK);
    rect(&mut out, BORDER, document, width - 2. * BORDER, BORDER, INK);
    rail(
        &mut out,
        BORDER,
        document + BORDER,
        width - 2. * BORDER,
        height - document - 2. * BORDER,
        WHITE,
        GREY,
    );
    bevel(
        &mut out,
        BEVEL_INSET,
        document + BEVEL_INSET,
        width - 2. * BEVEL_INSET,
        height - document - 2. * BEVEL_INSET,
        WHITE,
    );
    desktop_icon(
        &mut out,
        form,
        cut,
        ICON_ORIGIN.0,
        document + ICON_DROP,
        ICON_SCALE,
    );
    for j in 0..CORNER_RULES {
        let lift = CORNER_PITCH * j as f32;
        rule(
            &mut out,
            (CORNER_LEFT - lift, height - CORNER_FOOT),
            (width - CORNER_RIGHT, height - CORNER_HEAD - lift),
            GREY,
            1.,
        );
    }
    for j in 0..MOTION_BARS {
        rect(
            &mut out,
            MOTION_X + MOTION_PITCH * j as f32,
            MOTION_Y,
            MOTION_BAR_WIDTH,
            MOTION_BAR_HEIGHT,
            if j == lit { BAR_LIT } else { BAR_IDLE },
        );
    }
    out
}

/// The folded tab's strip shapes on a `width × height` tab: the dyed gradient,
/// its light/shade rail, the 23 × 26 object well as the 26 px art box and the
/// trailing stepped depth gadget. The icon is the separate
/// [`tab_icon_shapes`] canvas inside the art box, and the Atlas's beveled
/// depth square is covered by the well, so it is not painted.
pub(crate) fn tab_shapes(width: f32, height: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    out.push(Shape::Gradient {
        x: BORDER,
        y: BORDER,
        width: width - 2. * BORDER,
        height: height - 2. * BORDER,
        from: TAB_TOP,
        to: TAB_BOTTOM,
        angle: VERTICAL,
    });
    rail(
        &mut out,
        BORDER,
        BORDER,
        width - 2. * BORDER,
        height - 2. * BORDER,
        RAIL_LIGHT,
        RAIL_SHADE,
    );
    rect(
        &mut out,
        TAB.inset,
        (height - TAB.mark) / 2.,
        TAB.mark,
        TAB.mark,
        YELLOW,
    );
    depth_gadget(&mut out, width, MINI_DEPTH_Y);
    // The folded tab never reads the clock and draws no activity bars.
    out
}

/// The mini icon's shapes inside the 23 × 26 well: `program(14, 16, .94)`.
pub(crate) fn tab_icon_shapes(form: u8, cut: u8) -> Vec<Shape> {
    let mut out = Vec::new();
    desktop_icon(
        &mut out,
        form,
        cut,
        MINI_ICON.0,
        MINI_ICON.1,
        MINI_ICON_SCALE,
    );
    out
}

/// The drawing operations one expanded plate paints at most, at the standard
/// text size and the Atlas stop: the tab's gradient, rail, depth square and
/// gadget, the two edges, the document's rail and bevel, the largest icon
/// family, the three corner rules and the three activity bars. An explicit
/// bounded proxy, not a frame time — the native frame and GPU cost stays owed
/// on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 73;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's shapes at the standard plate, text size and stop, or the folded
/// tab's strip shapes plus its mini icon. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => expanded_shapes(
            form,
            cut,
            LINE_SIZE,
            PLATE_WIDTH,
            PLATE_HEIGHT,
            tab_stop("tinyboi", LINE_SIZE),
            0,
        )
        .len(),
        Density::Tab => tab_shapes(TAB.width, TAB.height).len() + tab_icon_shapes(form, cut).len(),
    }
}
