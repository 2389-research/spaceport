// ABOUTME: WindowShade's plain geometry: the shape list, the Atlas desktop-icon families, the folder, the controls and the strip.
// ABOUTME: Raw stops and coordinates only: the inks and GPUI paints live beside this file.

use super::super::palette;
use super::*;

/// One painted primitive of the WindowShade branch, in sheet pixels: a filled
/// rectangle, a diagonal gradient, a stroked segment or polyline, or a disc.
/// The geometry returns these raw stops; [`inks::paint_ink`] maps them to the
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
    /// A filled rectangle with a top-left to bottom-right two-stop gradient.
    Gradient {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        from: u32,
        to: u32,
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

/// The desktop icon class the Atlas `desktopIcon(0, …)` bank selects:
/// `kind = (0 + C) % 4` — `0` computer, `1` diskette, `2` program, `3` the
/// white square with the palm.
pub(crate) fn icon_class(cut: u8) -> u8 {
    clamped_cut(cut)
}

/// The object within the icon class: the Atlas `styleOf` value `F`.
pub(crate) fn icon_object(form: u8) -> u8 {
    clamped_form(form)
}

/// The folder's raw colour: `id % 2 ? #a1a8ec : #83cbe7`, where `id` is `F`.
pub(crate) fn folder_ink(form: u8) -> u32 {
    if clamped_form(form) % 2 == 1 {
        FOLDER_LILAC
    } else {
        FOLDER_BLUE
    }
}

/// The title bar's height at `text_size`: the Atlas 28 units, or the project
/// line plus the title box's 3-unit pads when 200% text outgrows it (AX-02).
pub(crate) fn title_height(text_size: f32) -> f32 {
    TITLE_BAR.max(project_size(text_size) + 2. * TITLE_PAD)
}

/// The project line's shaped size: `16 / 13` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The oversized host's shaped size: `31 / 13` times the body.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The expanded plate's height at `text_size`: the 102-unit Atlas plate, or
/// the title bar and the sheet's host, gap, ordinal and [`V_PAD`] with the
/// 5-unit bottom margin when larger text outgrows it (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    let content = host_size(text_size) + LINE_GAP + text_size;
    let needed = title_height(text_size) + content + 2. * V_PAD + SHEET_MARGIN;
    PLATE_HEIGHT.max(needed)
}

/// The folded tab's title column for a `width`-wide tab: returns `(x, width)`
/// in tab pixels, centred between the leading icon box (`inset + mark +
/// mark_gap`) and the reserved trailing shade square (`inset + 17 + 5`), and
/// capped at the Atlas 107 units.
pub(crate) fn tab_title_box(width: f32) -> (f32, f32) {
    let left = TAB.inset + TAB.mark + TAB.mark_gap;
    let right = width - TAB.inset - TAB_TRAIL;
    let available = (right - left).max(0.);
    let title = TAB_TITLE_MAX.min(available);
    (left + (available - title) / 2., title)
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

/// The Atlas `titleSquare(x, y, 15)`: white outer edge, `V → #e9e9e9` diagonal
/// gradient, `#444444` inner edge and a `V`/`L` inner rail.
fn title_square(out: &mut Vec<Shape>, x: f32, y: f32, s: f32) {
    edge(out, x - 1., y - 1., s + 2., s + 2., WHITE, 1.);
    out.push(Shape::Gradient {
        x,
        y,
        width: s,
        height: s,
        from: GREY,
        to: TITLE_HI,
    });
    edge(out, x, y, s, s, CONTROL, 1.);
    rail(out, x + 1., y + 1., s - 2., s - 2., GREY, WHITE);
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

/// The Atlas `rawcomputer(x, y, s, mono, who)`: the five workstation
/// silhouettes, their frames in `Z`, their fill `a`, highlight `b`, shadow `d`,
/// screen and details, all in the computer's own scale `s`.
fn rawcomputer(out: &mut Vec<Shape>, x: f32, y: f32, s: f32, mono: bool, who: u8) {
    let who = usize::from(clamped_form(who));
    let a = if mono { INK } else { COMPUTER_BODY[who] };
    let b = if mono {
        WHITE
    } else {
        palette::blend(a, WHITE, COMPUTER_HIGHLIGHT_SHARE)
    };
    let d = if mono {
        INK
    } else {
        palette::blend(a, BLACK, COMPUTER_SHADOW_SHARE)
    };
    let screen = if mono { WHITE } else { COMPUTER_SCREEN[who] };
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
            r(out, 17., row, 3., 2., if mono { INK } else { LEAF });
        }
    } else if who == 0 {
        frame(out, 3., 1., 18., 21., if mono { WHITE } else { a });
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
        r(out, 5., 17., 2., 2., if mono { INK } else { COMPUTER_LED });
    } else if who == 1 {
        frame(out, 0., 3., 17., 14., if mono { WHITE } else { a });
        r(out, 2., 5., 13., 10., INK);
        r(out, 3., 6., 11., 8., screen);
        r(out, 4., 7., 9., 2., if mono { INK } else { d });
        r(out, 5., 10., 4., 1., INK);
        r(out, 5., 12., 6., 1., INK);
        r(out, 6., 17., 5., 3., INK);
        frame(out, 2., 19., 14., 4., if mono { WHITE } else { a });
        frame(out, 17., 1., 7., 22., if mono { WHITE } else { a });
        for j in [4., 6., 15., 17., 19.] {
            r(out, 19., j, 3., 1., INK);
        }
        r(out, 19., 10., 2., 2., if mono { INK } else { LEAF });
    } else if who == 2 {
        frame(out, 2., 3., 20., 15., if mono { WHITE } else { a });
        r(out, 4., 5., 16., 11., INK);
        r(out, 5., 6., 14., 9., screen);
        r(out, 7., 8., 5., 1., INK);
        frame(out, 0., 17., 24., 5., if mono { WHITE } else { a });
        r(out, 5., 19., 14., 1., INK);
    } else {
        for j in 0..3 {
            let shift = 2. * j as f32;
            frame(
                out,
                6. - shift,
                1. + 3. * j as f32,
                17.,
                17.,
                if mono { WHITE } else { a },
            );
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

/// The Atlas `desktopIcon(f, x, y, z, mono, who)` for the fixed bank
/// `B = 0`: `kind = (0 + C) % 4` selects the class and `who = F` the object.
fn desktop_icon(out: &mut Vec<Shape>, cut: u8, form: u8, x: f32, y: f32, z: f32, mono: bool) {
    let who = icon_object(form);
    match icon_class(cut) {
        0 => rawcomputer(out, x - 10.8 * z, y - 10.8 * z, z * 0.9, mono, who),
        1 => rawdiskette(out, x, y, z, who),
        2 => rawprogram(out, x, y, z, who),
        _ => {
            rect(out, x - 11. * z, y - 11. * z, 22. * z, 22. * z, WHITE);
            rawpalm(out, x, y, z * 10., INK, who);
        }
    }
}

/// The Atlas `computer(x, y, s, mono, who)`: the bank-0 desktop icon centred at
/// `(x + 12s, y + 12s)` and scaled by `s · 1.07`.
fn computer(out: &mut Vec<Shape>, cut: u8, form: u8, x: f32, y: f32, s: f32, mono: bool) {
    desktop_icon(out, cut, form, x + 12. * s, y + 12. * s, s * 1.07, mono);
}

/// The expanded plate's desktop icon `computer(14, 35, 2.34)`: the icon class
/// `C` and object `F` as raw shapes.
pub(crate) fn icon_shapes(form: u8, cut: u8) -> Vec<Shape> {
    let mut out = Vec::new();
    computer(
        &mut out,
        cut,
        form,
        ICON_ORIGIN.0,
        ICON_ORIGIN.1,
        ICON_SCALE,
        false,
    );
    out
}

/// The expanded plate's static shapes for `form`, `cut` at `text_size` on a
/// `width × height` plate: the rail, six paired title rules, the title patch,
/// the two window controls and shade bar, the raised sheet, the desktop icon,
/// the right panel and folder, and the activity light.
pub(crate) fn expanded_shapes(
    form: u8,
    cut: u8,
    text_size: f32,
    width: f32,
    height: f32,
    light_on: bool,
) -> Vec<Shape> {
    let form = clamped_form(form);
    let cut = clamped_cut(cut);
    let mut out = Vec::new();
    let title = title_height(text_size);
    let shift = (title - TITLE_BAR) / 2.;
    rail(&mut out, 1., 1., width - 2., height - 2., WHITE, GREY);
    for j in 0..STRIPE_COUNT {
        let y = STRIPE_TOP + shift + STRIPE_PITCH * j as f32;
        rect(&mut out, STRIPE_SIDE, y, width - STRIPE_FULL, 1., WHITE);
        rect(&mut out, STRIPE_SIDE, y + 1., width - STRIPE_FULL, 1., GREY);
    }
    let title_x = (width - TITLE_WIDTH) / 2.;
    rect(
        &mut out,
        title_x,
        TITLE_TOP,
        TITLE_WIDTH,
        title - 4.,
        PLATINUM,
    );
    let control_y = CONTROL_TOP + shift;
    title_square(&mut out, CONTROL_LEFT, control_y, CONTROL_SIZE);
    title_square(
        &mut out,
        width - CONTROL_TRAIL_RIGHT,
        control_y,
        CONTROL_SIZE,
    );
    rect(
        &mut out,
        width - CONTROL_TRAIL_RIGHT + 2.,
        control_y + SHADE_TOP,
        SHADE_WIDTH,
        SHADE_HEIGHT,
        INK,
    );
    let sheet_height = height - title - SHEET_MARGIN;
    bevel(
        &mut out,
        SHEET_MARGIN,
        title,
        width - 2. * SHEET_MARGIN,
        sheet_height,
        WHITE,
        true,
    );
    out.extend(icon_shapes(form, cut));
    bevel(
        &mut out,
        width - PANEL_RIGHT,
        PANEL_TOP,
        PANEL_WIDTH,
        PANEL_HEIGHT,
        PANEL,
        false,
    );
    rect(
        &mut out,
        width - RECESS_RIGHT,
        RECESS_TOP,
        RECESS_WIDTH,
        RECESS_HEIGHT,
        SHEET,
    );
    folder(
        &mut out,
        width - FOLDER_RIGHT,
        FOLDER_TOP,
        FOLDER_SCALE,
        folder_ink(form),
    );
    rect(
        &mut out,
        LIGHT_X,
        LIGHT_Y,
        LIGHT_SIZE,
        LIGHT_SIZE,
        if light_on { LEAF } else { LEAF_OFF },
    );
    out
}

/// The folded tab's strip shapes at `text_size` on a `width × height` tab:
/// its inner rail, six paired rules, title patch, the leading icon's field
/// patch and the trailing shade square and bar. The icon is the separate
/// [`tab_icon_shapes`] canvas inside the art box.
pub(crate) fn tab_shapes(text_size: f32, width: f32, height: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    rail(&mut out, 1., 1., width - 2., height - 2., WHITE, GREY);
    let strip_top = (height - MINI_STRIP_HEIGHT) / 2.;
    for j in 0..STRIPE_COUNT {
        let y = strip_top + STRIPE_TOP + 2. + STRIPE_PITCH * j as f32;
        rect(&mut out, STRIPE_SIDE, y, width - STRIPE_FULL, 1., WHITE);
        rect(&mut out, STRIPE_SIDE, y + 1., width - STRIPE_FULL, 1., GREY);
    }
    let (title_x, title_w) = tab_title_box(width);
    let patch_height = TITLE_BOX_HEIGHT
        .max(crate::identity::measure::body_height(text_size) + 2.)
        .min(height - 2.);
    let patch_y = (height - patch_height) / 2.;
    rect(&mut out, title_x, patch_y, title_w, patch_height, PLATINUM);
    rect(
        &mut out,
        TAB.inset,
        (height - TAB.mark) / 2.,
        TAB.mark,
        TAB.mark,
        PLATINUM,
    );
    let shade_x = width - TAB.inset - TAB_SHADE_OUTER + 1.;
    let shade_y = strip_top + 8.;
    title_square(&mut out, shade_x, shade_y, CONTROL_SIZE);
    rect(
        &mut out,
        shade_x + 2.,
        shade_y + SHADE_TOP,
        SHADE_WIDTH,
        SHADE_HEIGHT,
        INK,
    );
    // The folded tab never reads the clock and draws no activity light.
    out
}

/// The mini icon's shapes inside the 28-unit box: `computer(4, 4, 1, true)`.
pub(crate) fn tab_icon_shapes(form: u8, cut: u8) -> Vec<Shape> {
    let mut out = Vec::new();
    computer(&mut out, cut, form, MINI_ICON.0, MINI_ICON.1, 1., true);
    out
}

/// The drawing operations one expanded plate paints at most, at the standard
/// text size: the branch's fixed rail, rules, title patch, controls, sheet
/// bevel, the largest icon family, panel, recess, folder and the activity
/// light. An explicit bounded proxy, not a frame time — the native frame and
/// GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 119;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's shapes at the standard plate and text size, or the folded tab's
/// strip shapes plus its mini icon. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => {
            expanded_shapes(form, cut, LINE_SIZE, PLATE_WIDTH, PLATE_HEIGHT, false).len()
        }
        Density::Tab => {
            tab_shapes(LINE_SIZE, TAB.width, TAB.height).len() + tab_icon_shapes(form, cut).len()
        }
    }
}
