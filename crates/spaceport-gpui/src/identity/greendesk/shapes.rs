// ABOUTME: Green Desk's plain geometry: the shape list, the window, hatching, gadgets, track, desktop-object conversion, pixel emitters and folded strip.
// ABOUTME: Raw stops and coordinates only: the inks and GPUI paints live beside this file.

use super::super::workbench;
use super::*;

/// Which ink a Green Desk shape paints: a branch raw stop resolved by
/// [`inks::paint_ink`], or a stop held to the graphic floor over the dyed paper
/// (the object bank's frame and rail strokes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Tone {
    /// A branch raw stop (`DESK`, `PAPER`, `BLACK`, `INK`, an object colour),
    /// mapped by [`inks::paint_ink`].
    Raw(u32),
    /// A branch raw stop held to [`GRAPHIC_CONTRAST`](super::super::palette::GRAPHIC_CONTRAST)
    /// over the dyed paper: the object bank's `Outline` and `OnRail` tokens.
    Held(u32),
}

/// One painted primitive of the Green Desk branch, in sheet pixels: a filled
/// rectangle, a stroked segment or polyline, a filled polygon or a disc. The
/// file window, its hatching, gadgets, rule and stippled track are rectangles;
/// the desktop-object bank brings strokes, discs and polygons with it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Shape {
    /// A filled axis-aligned rectangle.
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        ink: Tone,
    },
    /// A stroked segment `from → to`.
    Line {
        from: (f32, f32),
        to: (f32, f32),
        ink: Tone,
        width: f32,
    },
    /// An open stroked polyline.
    Polyline {
        points: Vec<(f32, f32)>,
        ink: Tone,
        width: f32,
    },
    /// A filled polygon.
    Polygon { points: Vec<(f32, f32)>, ink: Tone },
    /// A disc, filled and/or stroked.
    Disc {
        centre: (f32, f32),
        radius: f32,
        fill: Option<Tone>,
        stroke: Option<(Tone, f32)>,
    },
}

impl Shape {
    /// Every raw stop this shape carries, held or not: the branch inks a
    /// colour-mode test walks.
    #[cfg(test)]
    pub(crate) fn branch_inks(&self) -> Vec<u32> {
        let raw = |ink: Tone| match ink {
            Tone::Raw(raw) | Tone::Held(raw) => raw,
        };
        match self {
            Self::Rect { ink, .. } | Self::Polygon { ink, .. } => vec![raw(*ink)],
            Self::Line { ink, .. } | Self::Polyline { ink, .. } => vec![raw(*ink)],
            Self::Disc { fill, stroke, .. } => fill
                .iter()
                .copied()
                .chain(stroke.map(|(ink, _)| ink))
                .map(raw)
                .collect(),
        }
    }
}

/// A filled rectangle pushed onto `out`.
fn rect(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, ink: Tone) {
    out.push(Shape::Rect {
        x,
        y,
        width,
        height,
        ink,
    });
}

/// The Atlas `edge(x, y, w, h, v, l)`: four `l`-unit rectangles around the box.
fn edge(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, ink: Tone, l: f32) {
    rect(out, x, y, width, l, ink);
    rect(out, x, y + height - l, width, l, ink);
    rect(out, x, y, l, height, ink);
    rect(out, x + width - l, y, l, height, ink);
}

/// The Atlas `hatch(x, y, w, h, v, step = 2)`: one 1 px row every `step` units
/// down the `h`-tall band.
fn hatch(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, ink: Tone) {
    let mut row = 0.;
    while row < height {
        rect(out, x, y + row, width, 1., ink);
        row += HATCH_STEP;
    }
}

/// The Atlas `stip(x, y, w, h, v)`: every other 1 px dot of the field, dot
/// `(a, j)` painted when `(a + j) % 2 == 0`.
fn stip(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, ink: Tone) {
    let rows = height.ceil() as u32;
    let columns = width.ceil() as u32;
    for j in 0..rows {
        for a in 0..columns {
            if (a + j) % 2 == 0 {
                rect(out, x + a as f32, y + j as f32, 1., 1., ink);
            }
        }
    }
}

/// The Atlas `pix` emitter: every set bit of every glyph as one
/// `width + heavy` × `height` rectangle, exactly as `vintageArt` draws it
/// (`Math.round(x + l · w)`, `y + j · h`), left-aligned at `x`. Answers the pen
/// after the run.
pub(crate) fn pix_rects(
    text: &str,
    x: f32,
    y: f32,
    face: PixFace,
    ink: Tone,
    out: &mut Vec<Shape>,
) -> f32 {
    let step = pix_step(face);
    let mut pen = x;
    for character in text.chars() {
        let rows = super::super::pixfont::glyph(character).unwrap_or(super::super::pixfont::SPACE);
        for (row, bits) in rows.iter().enumerate() {
            for column in 0..5u8 {
                if bits & (0x10 >> column) == 0 {
                    continue;
                }
                let cell = pen + f32::from(column) * face.w;
                rect(
                    out,
                    (cell + 0.5).floor(),
                    y + row as f32 * face.h,
                    face.w + face.heavy,
                    face.h,
                    ink,
                );
            }
        }
        pen += step;
    }
    pen
}

/// One desktop-object ink token in this study's tones: Workbench's `Outline`
/// and `OnRail` holds stand over Green Desk's dyed paper, and its `Raw` stops
/// stay raw. Workbench's icon bank emits no text token, which
/// [`object_bank_uses_text_token`] pins; a text token would hold at the graphic
/// floor here.
fn tone_of(ink: workbench::Ink) -> Tone {
    match ink {
        workbench::Ink::Raw(raw) => Tone::Raw(raw),
        workbench::Ink::Outline(raw)
        | workbench::Ink::OnRail(raw)
        | workbench::Ink::TextOnDrawer(raw)
        | workbench::Ink::TextOnRail(raw) => Tone::Held(raw),
    }
}

/// Whether Workbench's bank-1 `desktopIcon` geometry emits a text token for any
/// of the twenty `(F, C)` objects: the pin behind [`tone_of`]'s conversion.
#[cfg(test)]
pub(crate) fn object_bank_uses_text_token() -> bool {
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let mut source = Vec::new();
            workbench::desktop_icon(&mut source, form, cut, 0., 0., 1., false);
            for shape in &source {
                for ink in shape.inks() {
                    if matches!(
                        ink,
                        workbench::Ink::TextOnDrawer(_) | workbench::Ink::TextOnRail(_)
                    ) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// One Workbench shape as a Green Desk shape, its ink tokens converted by
/// [`tone_of`].
fn convert(shape: &workbench::Shape) -> Shape {
    match shape {
        workbench::Shape::Rect {
            x,
            y,
            width,
            height,
            ink,
        } => Shape::Rect {
            x: *x,
            y: *y,
            width: *width,
            height: *height,
            ink: tone_of(*ink),
        },
        workbench::Shape::Line {
            from,
            to,
            ink,
            width,
        } => Shape::Line {
            from: *from,
            to: *to,
            ink: tone_of(*ink),
            width: *width,
        },
        workbench::Shape::Polyline { points, ink, width } => Shape::Polyline {
            points: points.clone(),
            ink: tone_of(*ink),
            width: *width,
        },
        workbench::Shape::Polygon { points, ink } => Shape::Polygon {
            points: points.clone(),
            ink: tone_of(*ink),
        },
        workbench::Shape::Disc {
            centre,
            radius,
            fill,
            stroke,
        } => Shape::Disc {
            centre: *centre,
            radius: *radius,
            fill: fill.map(tone_of),
            stroke: stroke.map(|(ink, width)| (tone_of(ink), width)),
        },
    }
}

/// The Atlas `desktopIcon(f = 1, x, y, z)` bank `B = 1`, where `kind = (1 + C) %
/// 4` selects the class and `who = F` the object. The geometry is Workbench's
/// transcription of the same bank — shared through
/// [`workbench::desktop_icon`] rather than written twice — converted into this
/// study's tones over its dyed paper.
pub(crate) fn object_shapes(form: u8, cut: u8, x: f32, y: f32, z: f32) -> Vec<Shape> {
    let mut source = Vec::new();
    workbench::desktop_icon(&mut source, form, cut, x, y, z, false);
    source.iter().map(convert).collect()
}

/// The expanded plate's art shapes for `form`, `cut` at `text_size` on a
/// `width × height` plate: the desktop dye, the white file window and its edge,
/// the head's hatch, clearing, gadgets and rule, the divider, stippled track and
/// thumb, the desktop object and the drive light at `elapsed`. The words are the
/// separate [`project_shapes`], [`host_shapes`] and [`disk_line_shapes`],
/// painted over this layer.
pub(crate) fn plate_shapes(
    form: u8,
    cut: u8,
    text_size: f32,
    width: f32,
    height: f32,
    elapsed: f64,
) -> Vec<Shape> {
    let mut out = Vec::new();
    rect(&mut out, 0., 0., width, height, Tone::Raw(DESK));
    let (left, top, w, h) = window_rect(width, height);
    rect(&mut out, left, top, w, h, Tone::Raw(PAPER));
    edge(&mut out, left, top, w, h, Tone::Raw(BLACK), WINDOW_EDGE);
    window_head(&mut out, w, text_size);
    window_track(&mut out, h, text_size);
    out.extend(object_shapes(
        form,
        cut,
        OBJECT_X,
        object_centre_y(text_size),
        OBJECT_SCALE,
    ));
    rect(
        &mut out,
        light_x(elapsed),
        light_top(text_size),
        LIGHT_WIDTH,
        LIGHT_HEIGHT,
        Tone::Raw(INK),
    );
    out
}

/// The file window's head on a `w`-wide window at `text_size`: the hatch rows
/// `hatch(2, 3, w − 4, head, Z)`, the pale clearing `rect(w / 2 − 78, 3, 156,
/// head, L)`, the two square gadgets at `[1, w − 22]` and the rule
/// `rect(0, rule_top, w, 2, Z)`.
fn window_head(out: &mut Vec<Shape>, w: f32, text_size: f32) {
    hatch(
        out,
        HATCH_LEAD,
        HATCH_TOP,
        w - 2. * HATCH_LEAD,
        head_height(text_size),
        Tone::Raw(BLACK),
    );
    let (clear_left, clear_top, clear_width, clear_height) = clear_rect(text_size);
    rect(
        out,
        clear_left,
        clear_top,
        clear_width,
        clear_height,
        Tone::Raw(PAPER),
    );
    for x in gadget_lefts(w) {
        rect(
            out,
            x,
            GADGET_TOP,
            GADGET_WIDTH,
            GADGET_HEIGHT,
            Tone::Raw(PAPER),
        );
        edge(
            out,
            x,
            GADGET_TOP,
            GADGET_WIDTH,
            GADGET_HEIGHT,
            Tone::Raw(BLACK),
            1.,
        );
        edge(
            out,
            x + GADGET_INNER_INSET,
            GADGET_INNER_TOP,
            GADGET_INNER_SIZE,
            GADGET_INNER_SIZE,
            Tone::Raw(BLACK),
            GADGET_INNER_EDGE,
        );
    }
    rect(
        out,
        0.,
        rule_top(text_size),
        w,
        RULE_HEIGHT,
        Tone::Raw(BLACK),
    );
}

/// The file window's right-hand scroll furniture on an `h`-tall window at
/// `text_size`: the divider `rect(w − 21, 25, 2, h − 25, K)`, the stippled
/// track `stip(w − 19, 26, 17, h − 27, Z)` and the pale thumb
/// `rect(w − 19, 40, 17, 25, L)` with its 1 px edge.
fn window_track(out: &mut Vec<Shape>, h: f32, text_size: f32) {
    rect(
        out,
        DIVIDER_LEFT,
        divider_top(text_size),
        DIVIDER_WIDTH,
        (h - divider_top(text_size)).max(0.),
        Tone::Raw(INK),
    );
    stip(
        out,
        TRACK_LEFT,
        track_top(text_size),
        TRACK_WIDTH,
        track_height(text_size),
        Tone::Raw(BLACK),
    );
    rect(
        out,
        TRACK_LEFT,
        thumb_top(text_size),
        TRACK_WIDTH,
        THUMB_HEIGHT,
        Tone::Raw(PAPER),
    );
    edge(
        out,
        TRACK_LEFT,
        thumb_top(text_size),
        TRACK_WIDTH,
        THUMB_HEIGHT,
        Tone::Raw(BLACK),
        1.,
    );
}

/// The bitmap title in local coordinates from `(ox, oy)`: the model's own
/// project in its own case at the title face, in the dark `Z`. Empty when the
/// run is not in the pixel table and native shaping draws it.
pub(crate) fn project_shapes(project: &str, text_size: f32, ox: f32, oy: f32) -> Vec<Shape> {
    if !project_bitmap_supports(project) {
        return Vec::new();
    }
    let mut out = Vec::new();
    pix_rects(
        project,
        ox,
        oy,
        title_face(project_size(text_size)),
        Tone::Raw(BLACK),
        &mut out,
    );
    out
}

/// The bitmap oversized host in local coordinates from `(ox, oy)`: the host at
/// the 4 × 4 host face in the dark `K`. Empty when the run is not in the pixel
/// table and native shaping draws it.
pub(crate) fn host_shapes(host: &str, text_size: f32, ox: f32, oy: f32) -> Vec<Shape> {
    let text = strip_isolates(host);
    if !pix_supported(&text) {
        return Vec::new();
    }
    let mut out = Vec::new();
    pix_rects(
        &text,
        ox,
        oy,
        host_face(text_size),
        Tone::Raw(INK),
        &mut out,
    );
    out
}

/// The bitmap `DISK ` line in local coordinates from `(ox, oy)`: the static
/// `DISK ` label and the model's literal ordinal on one advance in the dark
/// `K`. Empty when the run is not in the pixel table.
pub(crate) fn disk_line_shapes(ordinal: &str, text_size: f32, ox: f32, oy: f32) -> Vec<Shape> {
    let text = disk_line_string(ordinal);
    if !pix_supported(&text) {
        return Vec::new();
    }
    let face = title_face(text_size);
    let mut out = Vec::new();
    let pen = pix_rects("DISK ", ox, oy, face, Tone::Raw(INK), &mut out);
    pix_rects(ordinal, pen, oy, face, Tone::Raw(INK), &mut out);
    out
}

/// The folded tab's strip shapes on a `width × height` tab: the desktop dye
/// under the white window paper, the hatch rows down both 3 px margins, the
/// 26 px object box with its 1 px edge centred on the height, the pale
/// clearing across the title column between those margins and — while the tab
/// keeps its preferred width — the trailing gadget, centred on the height too.
/// At the 32 px strip every shape lands on the Atlas mini's own coordinate.
pub(crate) fn tab_shapes(width: f32, height: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    rect(&mut out, 0., 0., width, height, Tone::Raw(DESK));
    rect(&mut out, 0., 0., width, height, Tone::Raw(PAPER));
    hatch(
        &mut out,
        HATCH_LEAD,
        TAB_HATCH_TOP,
        (width - 2. * HATCH_LEAD).max(0.),
        tab_inner_height(height),
        Tone::Raw(BLACK),
    );
    let (left, top, box_width, box_height) = tab_mark_box(height);
    rect(&mut out, left, top, box_width, box_height, Tone::Raw(PAPER));
    edge(
        &mut out,
        left,
        top,
        box_width,
        box_height,
        Tone::Raw(BLACK),
        1.,
    );
    let (clear_left, clear_top, clear_width, clear_height) = tab_clear_box(width, height);
    if clear_width > 0. {
        rect(
            &mut out,
            clear_left,
            clear_top,
            clear_width,
            clear_height,
            Tone::Raw(PAPER),
        );
    }
    if tab_keeps_gadget(width) {
        let (x, y, gadget_width, gadget_height) = tab_gadget_box(width, height);
        rect(
            &mut out,
            x,
            y,
            gadget_width,
            gadget_height,
            Tone::Raw(PAPER),
        );
        edge(
            &mut out,
            x,
            y,
            gadget_width,
            gadget_height,
            Tone::Raw(BLACK),
            1.,
        );
        edge(
            &mut out,
            x + GADGET_INNER_INSET,
            y + TAB_GADGET_INNER_DROP,
            GADGET_INNER_SIZE,
            GADGET_INNER_SIZE,
            Tone::Raw(BLACK),
            GADGET_INNER_EDGE,
        );
    }
    out
}

/// The mini object's shapes inside the 26 px mark box: the same bank-1 object
/// at the Atlas mini's 0.8× scale, centred on the box.
pub(crate) fn tab_icon_shapes(form: u8, cut: u8) -> Vec<Shape> {
    object_shapes(form, cut, TAB_OBJECT.0, TAB_OBJECT.1, MINI_OBJECT_SCALE)
}

/// The full expanded plate's shape list for `form`, `cut` and the display's
/// words at `text_size`: the plate's static art plus every bitmap word the
/// pixel table carries (the fixture-pin and colour proofs read it).
#[cfg(test)]
pub(crate) fn expanded_shapes(
    form: u8,
    cut: u8,
    words: (&str, &str, &str),
    text_size: f32,
    width: f32,
    height: f32,
    elapsed: f64,
) -> Vec<Shape> {
    let (project, host, ordinal) = words;
    let mut out = plate_shapes(form, cut, text_size, width, height, elapsed);
    if project_bitmap_supports(project) {
        let (left, top, _, _) = project_box(project, text_size);
        out.extend(project_shapes(project, text_size, left, top));
    }
    if host_bitmap_supports(host) {
        let (left, top, _, _) = host_box(host, text_size);
        out.extend(host_shapes(host, text_size, left, top));
    }
    if disk_line_bitmap_fits(ordinal, text_size) {
        let (left, top, _, _) = disk_line_box(ordinal, text_size);
        out.extend(disk_line_shapes(ordinal, text_size, left, top));
    }
    out
}

/// The longest fitted bitmap project, host and ordinal the standard plate
/// draws: 25 project characters (the 308-unit column at the 12 px title
/// advance), 9 host characters (the 248-unit room at the 25 px host advance)
/// and a seven-character `DISK ` line (the 246-unit room at the 12 px body
/// advance).
#[cfg(test)]
const SAMPLE_PROJECT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbb";
#[cfg(test)]
const SAMPLE_HOST: &str = "BBBBBBBBB";
#[cfg(test)]
const SAMPLE_ORDINAL: &str = "#99";

/// The drawing operations one expanded plate paints at most, at the standard
/// text size and the longest fitted runs: the desktop dye, the window and its
/// 2 px edge (6), the head's 11 hatch rows, clearing, 18 gadget bars and rule
/// (31), the divider, the stippled track's 621 dots, the 5 thumb bars and the
/// drive light (628), the largest of the twenty desktop objects (the second
/// computer's 33 shapes) and the words — the 400 cells of a 25-character
/// project, the 180 of a 9-character host and the 108 of `DISK #99` — 1386 in
/// all. An explicit bounded proxy, not a frame time — the native frame and GPU
/// cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 1392;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's shapes with the longest fitted words at the standard plate and text
/// size, or the folded tab's strip and object.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => expanded_shapes(
            form,
            cut,
            (SAMPLE_PROJECT, SAMPLE_HOST, SAMPLE_ORDINAL),
            LINE_SIZE,
            PLATE_WIDTH,
            PLATE_HEIGHT,
            0.,
        )
        .len(),
        Density::Tab => tab_shapes(TAB.width, TAB.height).len() + tab_icon_shapes(form, cut).len(),
    }
}
