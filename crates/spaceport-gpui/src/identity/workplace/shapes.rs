// ABOUTME: Workplace's plain geometry: the shape list, the Atlas desktop-icon families, the notebook furniture and the bobbing pointer.
// ABOUTME: Raw stops and coordinates only: the inks and GPUI paints live beside this file.

use super::super::palette;
use super::*;

/// One painted primitive of the Workplace branch, in sheet pixels: a filled
/// rectangle, a stroked segment or polyline, a disc or a filled polygon. The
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
    /// A filled closed polygon, for the motion pointer.
    Polygon { points: Vec<(f32, f32)>, ink: u32 },
}

impl Shape {
    /// The raw inks this shape paints, in painting order.
    #[cfg(test)]
    pub(crate) fn inks(&self) -> Vec<u32> {
        match self {
            Self::Rect { ink, .. }
            | Self::Line { ink, .. }
            | Self::Polyline { ink, .. }
            | Self::Polygon { ink, .. } => vec![*ink],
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

/// The Atlas `shape(pts, fill)` closed filled polygon pushed onto `out`.
fn polygon(out: &mut Vec<Shape>, points: Vec<(f32, f32)>, ink: u32) {
    out.push(Shape::Polygon { points, ink });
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

/// The Atlas `desktopIcon(f, x, y, z, mono, who)` for the fixed bank `B = 0`:
/// `kind = (0 + C) % 4` selects the class and `who = F` the object.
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
fn computer(out: &mut Vec<Shape>, cut: u8, form: u8, x: f32, y: f32, s: f32) {
    desktop_icon(out, cut, form, x + 12. * s, y + 12. * s, s * 1.07, false);
}

/// The expanded plate's desktop icon `computer(245, page_top + 7, 2.38)`: the
/// icon class `C` and object `F` as raw shapes, moving with the grown paper.
pub(crate) fn icon_shapes(form: u8, cut: u8, text_size: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    computer(
        &mut out,
        cut,
        form,
        ICON_ORIGIN.0,
        page_top(text_size) + ICON_TOP_GAP,
        ICON_SCALE,
    );
    out
}

/// The expanded plate's title bar: the violet bar, the raised left system
/// button and its glyph bar, and the close and square title buttons.
fn title_bar(out: &mut Vec<Shape>, width: f32, tab: f32) {
    rect(
        out,
        BAR_INSET,
        BAR_INSET,
        width - 2. * BAR_INSET,
        tab,
        VIOLET,
    );
    bevel(out, BAR_INSET, BAR_INSET, SYSTEM_WIDTH, tab, CHASSIS, false);
    rect(
        out,
        SYSTEM_GLYPH_X,
        BAR_INSET + (tab - SYSTEM_GLYPH_HEIGHT) / 2.,
        SYSTEM_GLYPH_WIDTH,
        SYSTEM_GLYPH_HEIGHT,
        INK,
    );
    for j in 0..TITLE_BUTTON_COUNT {
        let x = width - TITLE_BUTTON_END - TITLE_BUTTON_PITCH * j as f32;
        bevel(out, x, BAR_INSET, TITLE_BUTTON_WIDTH, tab, CHASSIS, false);
        if j == 0 {
            edge(
                out,
                x + CLOSE_GLYPH_OFFSET,
                BAR_INSET + (tab - CLOSE_GLYPH_SIZE) / 2.,
                CLOSE_GLYPH_SIZE,
                CLOSE_GLYPH_SIZE,
                INK,
                1.,
            );
        } else {
            rect(
                out,
                x + SQUARE_GLYPH_X,
                BAR_INSET + (tab - SQUARE_GLYPH_HEIGHT) / 2.,
                SQUARE_GLYPH_WIDTH,
                SQUARE_GLYPH_HEIGHT,
                INK,
            );
        }
    }
}

/// The notebook: the sunken bevel, the paper and its outline, and the three
/// index tabs that sit beside it.
fn notebook(
    out: &mut Vec<Shape>,
    width: f32,
    nb_top: f32,
    nb_height: f32,
    paper_top: f32,
    paper: f32,
) {
    bevel(
        out,
        NOTEBOOK_SIDE,
        nb_top,
        width - NOTEBOOK_SIDE - NOTEBOOK_RIGHT,
        nb_height,
        CHASSIS,
        true,
    );
    rect(out, PAGE_LEAD, paper_top, PAGE_WIDTH, paper, PAPER);
    edge(out, PAGE_LEAD, paper_top, PAGE_WIDTH, paper, GREY, 1.);
    for (index, ink) in INDEX.iter().enumerate() {
        let q = paper_top + INDEX_TOP_GAP + INDEX_PITCH * index as f32;
        rect(out, INDEX_X, q, INDEX_WIDTH, INDEX_HEIGHT, *ink);
        edge(out, INDEX_X, q, INDEX_WIDTH, INDEX_HEIGHT, GREY, 1.);
    }
}

/// The binding: a punched hole over a ring every 10 units, down to the
/// paper's foot.
fn binding(out: &mut Vec<Shape>, paper_top: f32, paper: f32) {
    let mut y = paper_top + BINDING_TOP_GAP;
    while y < paper_top + paper - BINDING_FOOT {
        rect(
            out,
            BINDING_HOLE_X,
            y,
            BINDING_HOLE_WIDTH,
            BINDING_HOLE_HEIGHT,
            INK,
        );
        bevel(
            out,
            BINDING_RING_X,
            y,
            BINDING_RING_WIDTH,
            BINDING_RING_HEIGHT,
            SILVER,
            false,
        );
        y += BINDING_PITCH;
    }
}

/// The expanded plate's static shapes for `form`, `cut` at `text_size` on a
/// `width × height` plate, in the Atlas branch's painting order: the chassis
/// bevel, the title bar, the notebook and paper, the index tabs, the binding,
/// the desktop icon and the violet pointer.
pub(crate) fn expanded_shapes(
    form: u8,
    cut: u8,
    text_size: f32,
    width: f32,
    height: f32,
    tri_y: f32,
) -> Vec<Shape> {
    let form = clamped_form(form);
    let cut = clamped_cut(cut);
    let mut out = Vec::new();
    let tab = title_height(text_size);
    let paper = page_height(text_size);
    let nb_top = tab + NOTEBOOK_GAP;
    let nb_height = paper + PAGE_TOP_GAP + PAGE_FOOT;
    let paper_top = nb_top + PAGE_TOP_GAP;
    bevel(&mut out, 0., 0., width, height, CHASSIS, false);
    title_bar(&mut out, width, tab);
    notebook(&mut out, width, nb_top, nb_height, paper_top, paper);
    binding(&mut out, paper_top, paper);
    out.extend(icon_shapes(form, cut, text_size));
    polygon(
        &mut out,
        vec![
            (POINTER_X, tri_y),
            (POINTER_TIP_X, tri_y + POINTER_HEIGHT / 2.),
            (POINTER_X, tri_y + POINTER_HEIGHT),
        ],
        VIOLET,
    );
    out
}

/// The folded tab's shapes at `text_size` on a `width × height` tab, `height`
/// the tab's actual height: the field bevel, the violet title bar, the raised
/// left system button and the right title button with its close edge. The icon
/// is the separate [`tab_icon_shapes`] canvas inside the button box, and the
/// folded tab draws no paper, index tabs, binding or pointer.
pub(crate) fn tab_shapes(_text_size: f32, width: f32, height: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    bevel(&mut out, 0., 0., width, height, CHASSIS, false);
    rect(
        &mut out,
        TAB_BAR_INSET,
        TAB_BAR_INSET,
        width - 2. * TAB_BAR_INSET,
        height - 2. * TAB_BAR_INSET,
        VIOLET,
    );
    bevel(
        &mut out,
        TAB.inset,
        TAB_BUTTON_MARGIN,
        TAB_BUTTON_WIDTH,
        height - 2. * TAB_BUTTON_MARGIN,
        CHASSIS,
        false,
    );
    let button_x = width - TAB.inset - TAB_TRAIL;
    let button_h = height - 2. * TAB_BUTTON_MARGIN;
    bevel(
        &mut out,
        button_x,
        TAB_BUTTON_MARGIN,
        TAB_TRAIL,
        button_h,
        CHASSIS,
        false,
    );
    edge(
        &mut out,
        button_x + CLOSE_GLYPH_OFFSET,
        TAB_BUTTON_MARGIN + (button_h - CLOSE_GLYPH_SIZE) / 2.,
        CLOSE_GLYPH_SIZE,
        CLOSE_GLYPH_SIZE,
        INK,
        1.,
    );
    out
}

/// The folded tab's icon inside the raised system button: `computer(5, 6,
/// .87)` in the Atlas mini coordinates [`Frame::tab`] maps onto the button box.
pub(crate) fn tab_icon_shapes(form: u8, cut: u8) -> Vec<Shape> {
    let mut out = Vec::new();
    computer(&mut out, cut, form, TAB_ICON.0, TAB_ICON.1, TAB_ICON_SCALE);
    out
}

/// The drawing operations one expanded plate paints at most, at the standard
/// text size: the branch's fixed chassis, title bar, controls, notebook bevel,
/// paper, three index tabs, seven binding rows and the pointer, plus the
/// largest icon family. An explicit bounded proxy, not a frame time — the
/// native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 176;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's shapes at the standard plate and text size, or the folded tab's
/// strip shapes plus its mini icon. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => expanded_shapes(
            form,
            cut,
            LINE_SIZE,
            PLATE_WIDTH,
            PLATE_HEIGHT,
            triangle_y(0.),
        )
        .len(),
        Density::Tab => {
            tab_shapes(LINE_SIZE, TAB.width, TAB.height).len() + tab_icon_shapes(form, cut).len()
        }
    }
}
