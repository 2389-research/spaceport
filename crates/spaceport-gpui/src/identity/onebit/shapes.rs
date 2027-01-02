// ABOUTME: One Bit's plain geometry: the shape list, the dotted shadow, the hatch, arrows, title box, watch hand, desktop-object conversion and folded strip.
// ABOUTME: Raw stops and coordinates only: the inks and GPUI paints live beside this file.

use super::super::workbench;
use super::*;

/// Which ink a One Bit shape paints: a branch raw stop resolved by
/// [`inks::paint_ink`], or a stop held to the graphic floor over the paper (the
/// object bank's frame and rail strokes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Tone {
    /// A branch raw stop (`PAPER`, `BLACK`, `INK`, an object colour), mapped by
    /// [`inks::paint_ink`].
    Raw(u32),
    /// A branch raw stop held to [`GRAPHIC_CONTRAST`](super::super::palette::GRAPHIC_CONTRAST)
    /// over the paper: the object bank's `Outline` and `OnRail` tokens.
    Held(u32),
}

/// One painted primitive of the One Bit branch, in sheet pixels: a filled
/// rectangle, a stroked segment or polyline, a filled polygon (the watch hand's
/// turned bars) or a disc (the watch dial). The plate's shadow, edge, hatch,
/// clearing, rule, title box, divider, arrows, edge box and strap are
/// rectangles; the desktop-object bank brings strokes, discs and polygons with
/// it.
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
fn hatch(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, ink: Tone, step: f32) {
    let mut row = 0.;
    while row < height {
        rect(out, x, y + row, width, 1., ink);
        row += step;
    }
}

/// The Atlas `stip(x, y, w, h, v)`: the checkerboard of 1 px dots, dot `(a, j)`
/// painted when `(a + j) % 2 == 0`. Dots wholly inside one of the opaque
/// rectangles in `covered` are skipped, since the painter draws those over this
/// field and the image is the same.
fn stip(
    out: &mut Vec<Shape>,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    covered: &[(f32, f32, f32, f32)],
    ink: Tone,
) {
    let rows = height.ceil() as u32;
    let columns = width.ceil() as u32;
    for j in 0..rows {
        for a in 0..columns {
            if (a + j) % 2 != 0 {
                continue;
            }
            let dot_x = x + a as f32;
            let dot_y = y + j as f32;
            let hidden = covered.iter().any(|&(cx, cy, cw, ch)| {
                dot_x >= cx && dot_x + 1. <= cx + cw && dot_y >= cy && dot_y + 1. <= cy + ch
            });
            if hidden {
                continue;
            }
            rect(out, dot_x, dot_y, 1., 1., ink);
        }
    }
}

/// The Atlas `arrow(x, y, dir, v = K, sz = 4)`: `sz + 1` one-unit rows widening
/// from the apex at `(x, y)` — down for an up arrow and up for a down one.
fn arrow(out: &mut Vec<Shape>, x: f32, y: f32, up: bool, ink: Tone) {
    for row in 0..=ARROW_SPAN {
        let span = row as f32;
        let top = if up { y + span } else { y - span };
        rect(out, x - span, top, 2. * span + 1., 1., ink);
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
/// and `OnRail` holds stand over One Bit's paper, and its `Raw` stops stay raw.
/// Workbench's icon bank emits no text token, which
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

/// Whether Workbench's icon bank emits a text token for any of the twenty
/// `(F, C)` objects: the pin behind [`tone_of`]'s conversion.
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

/// One Workbench shape as a One Bit shape, its ink tokens converted by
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

/// The Atlas `desktopIcon(f = 0, x, y, z, mono, who)` bank `B = 0`, where
/// `kind = C % 4` selects the class and `who = F` the object, with the
/// branch's `mono` two-value case. That is Workbench's bank-1 transcription at
/// the class index advanced by three (`(1 + (C + 3)) % 4 = C % 4`), converted
/// into this study's tones over its paper.
pub(crate) fn object_shapes(form: u8, cut: u8, x: f32, y: f32, z: f32, mono: bool) -> Vec<Shape> {
    let mut source = Vec::new();
    workbench::desktop_icon(&mut source, form, cut.wrapping_add(3) % 4, x, y, z, mono);
    source.iter().map(convert).collect()
}

/// The expanded plate's desktop object `computer(12, 29, 2.38, true)`: the
/// `computer` helper centres it at `(x + 12s, y + 12s)` and scales it by
/// `s · 1.07`, so the centre stands at `(40.56, 57.56)`, moved down with the
/// rule it sits below (AX-02), on the `mono` two-value case.
pub(crate) fn expanded_object_shapes(form: u8, cut: u8, text_size: f32) -> Vec<Shape> {
    object_shapes(
        form,
        cut,
        OBJECT_CENTRE_X,
        object_centre_y(text_size),
        OBJECT_Z,
        true,
    )
}

/// The Watch hand's two bars turned about `(277, 56)` by `angle` radians: each
/// local rectangle `(x, y, width, height)` becomes a four-point polygon.
fn turned_rect(
    origin: (f32, f32),
    angle: f32,
    (x, y, width, height): (f32, f32, f32, f32),
) -> Vec<(f32, f32)> {
    let (sin, cos) = angle.sin_cos();
    let corner = |lx: f32, ly: f32| {
        (
            origin.0 + lx * cos - ly * sin,
            origin.1 + lx * sin + ly * cos,
        )
    };
    vec![
        corner(x, y),
        corner(x + width, y),
        corner(x + width, y + height),
        corner(x, y + height),
    ]
}

/// The watch hand `at(277, 56, floor(t · 4) · TAU / 12, () => { rect(−1, −8, 2,
/// 9, K); rect(−1, 0, 7, 2, K) })` at `elapsed`: the minute bar and the hour
/// bar turned together about the dial's centre.
pub(crate) fn watch_hand(elapsed: f64) -> Vec<Shape> {
    let angle = hand_angle(elapsed);
    let origin = (WATCH_X, WATCH_Y);
    vec![
        Shape::Polygon {
            points: turned_rect(origin, angle, HAND_MINUTE),
            ink: Tone::Raw(INK),
        },
        Shape::Polygon {
            points: turned_rect(origin, angle, HAND_HOUR),
            ink: Tone::Raw(INK),
        },
    ]
}

/// The expanded plate's head: the hatch `hatch(4, 5, w − 8, 14, Z, 3)`, the
/// pale clearing `clear_rect`, the rule `rect(0, rule_top, w, 2, Z)`, the title
/// box `rect(8, 4, 14, 16, L)` and its `edge(9, 5, 12, 12, Z)`.
fn window_head(out: &mut Vec<Shape>, plate_w: f32, text_size: f32) {
    hatch(
        out,
        HATCH_LEAD,
        HATCH_TOP,
        plate_w - 2. * HATCH_LEAD,
        hatch_height(text_size),
        Tone::Raw(BLACK),
        HATCH_STEP,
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
    rect(
        out,
        0.,
        rule_top(text_size),
        plate_w,
        RULE_HEIGHT,
        Tone::Raw(BLACK),
    );
    rect(
        out,
        BOX_LEFT,
        BOX_TOP,
        BOX_WIDTH,
        BOX_HEIGHT,
        Tone::Raw(PAPER),
    );
    edge(
        out,
        BOX_LEFT + BOX_EDGE_INSET,
        BOX_TOP + BOX_EDGE_INSET,
        BOX_EDGE_SIZE,
        BOX_EDGE_SIZE,
        Tone::Raw(BLACK),
        1.,
    );
}

/// The expanded plate's right-hand column: the divider `rect(w − 19, 24, 1,
/// 68, Z)`, the two arrows at `w − 10`, the edge box `edge(w − 18, 40, 18, 30,
/// Z)`, the watch's strap and dial, and the hand at `elapsed`.
fn watch_column(out: &mut Vec<Shape>, plate_w: f32, text_size: f32, elapsed: f64) {
    rect(
        out,
        plate_w - DIVIDER_RIGHT_PAD,
        DIVIDER_TOP,
        DIVIDER_WIDTH,
        divider_height(text_size),
        Tone::Raw(BLACK),
    );
    for (x, y, up) in arrow_apexes(plate_w) {
        arrow(out, x, y, up, Tone::Raw(INK));
    }
    edge(
        out,
        plate_w - EDGE_BOX_RIGHT_PAD,
        EDGE_BOX_TOP,
        EDGE_BOX_WIDTH,
        EDGE_BOX_HEIGHT,
        Tone::Raw(BLACK),
        1.,
    );
    rect(
        out,
        BAND_LEFT,
        BAND_TOP,
        BAND_WIDTH,
        BAND_HEIGHT,
        Tone::Raw(BLACK),
    );
    out.push(Shape::Disc {
        centre: (WATCH_X, WATCH_Y),
        radius: WATCH_RADIUS,
        fill: Some(Tone::Raw(PAPER)),
        stroke: Some((Tone::Raw(BLACK), WATCH_STROKE)),
    });
    out.extend(watch_hand(elapsed));
}

/// The expanded plate's art shapes for `form`, `cut` at `text_size` on a
/// `width × height` plate: the dotted three-unit shadow, the white plate and
/// its 2 px black edge, the head, the desktop object and the watch column at
/// `elapsed`. The project, host and tag are the separate word layers painted
/// over this one.
pub(crate) fn plate_shapes(
    form: u8,
    cut: u8,
    text_size: f32,
    width: f32,
    height: f32,
    elapsed: f64,
) -> Vec<Shape> {
    let mut out = Vec::new();
    let (_, _, plate_w, plate_h) = window_rect(width, height);
    stip(
        &mut out,
        SHADOW,
        SHADOW,
        plate_w,
        plate_h,
        &[(0., 0., plate_w, plate_h)],
        Tone::Raw(INK),
    );
    rect(&mut out, 0., 0., plate_w, plate_h, Tone::Raw(PAPER));
    edge(
        &mut out,
        0.,
        0.,
        plate_w,
        plate_h,
        Tone::Raw(BLACK),
        WINDOW_EDGE,
    );
    window_head(&mut out, plate_w, text_size);
    out.extend(expanded_object_shapes(form, cut, text_size));
    watch_column(&mut out, plate_w, text_size, elapsed);
    out
}

/// The folded tab's strip shapes on a `width × height` tab: the dotted
/// three-unit shadow, the white plate and its 2 px black edge, the hatch rows,
/// the clearing across the measured title column and the 23 px title well at
/// the leading inset, grown with the tab height. The object at 0.84× is the
/// separate [`tab_icon_shapes`] canvas inside the well.
pub(crate) fn tab_shapes(width: f32, height: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    let plate_w = width - SHADOW;
    let plate_h = height - SHADOW;
    stip(
        &mut out,
        SHADOW,
        SHADOW,
        plate_w,
        plate_h,
        &[(0., 0., plate_w, plate_h)],
        Tone::Raw(INK),
    );
    rect(&mut out, 0., 0., plate_w, plate_h, Tone::Raw(PAPER));
    edge(
        &mut out,
        0.,
        0.,
        plate_w,
        plate_h,
        Tone::Raw(BLACK),
        WINDOW_EDGE,
    );
    hatch(
        &mut out,
        HATCH_LEAD,
        TAB_HATCH_TOP,
        (plate_w - 2. * HATCH_LEAD).max(0.),
        tab_hatch_height(height),
        Tone::Raw(BLACK),
        HATCH_STEP,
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
    let (left, top, box_width, box_height) = tab_mark_box(height);
    rect(&mut out, left, top, box_width, box_height, Tone::Raw(PAPER));
    out
}

/// The mini object's shapes inside the 23 px title well: the same bank-0 object
/// at the Atlas mini's 0.84× computer scale (`· 1.07` for `desktopIcon`),
/// centred on the well at `height`.
pub(crate) fn tab_icon_shapes(form: u8, cut: u8, height: f32) -> Vec<Shape> {
    let (cx, cy) = tab_object_centre(height);
    object_shapes(form, cut, cx, cy, MINI_Z, true)
}

/// The bitmap project in local coordinates from `(ox, oy)`: the model's own run
/// in its own case at the title face, centred on the clearing in the dark `Z`.
/// Empty when the run is not in the pixel table and native shaping draws it.
pub(crate) fn project_shapes(project: &str, text_size: f32, ox: f32, oy: f32) -> Vec<Shape> {
    if !project_bitmap_supports(project) {
        return Vec::new();
    }
    let mut out = Vec::new();
    pix_rects(
        project,
        ox,
        oy,
        project_face(text_size),
        Tone::Raw(BLACK),
        &mut out,
    );
    out
}

/// The full expanded plate's shape list for `form`, `cut` and the display's
/// project at `text_size`: the plate's static art plus the bitmap project when
/// the pixel table carries it (the fixture-pin and colour proofs read it).
#[cfg(test)]
pub(crate) fn expanded_shapes(
    form: u8,
    cut: u8,
    project: &str,
    text_size: f32,
    width: f32,
    height: f32,
    elapsed: f64,
) -> Vec<Shape> {
    let mut out = plate_shapes(form, cut, text_size, width, height, elapsed);
    if project_bitmap_supports(project) {
        let (left, top, _, _) = project_box(project, text_size);
        out.extend(project_shapes(project, text_size, left, top));
    }
    out
}

/// The longest fitted bitmap project the standard plate draws: 11 characters
/// in the 146-unit clearing at the 13 px title advance.
#[cfg(test)]
const SAMPLE_PROJECT: &str = "bbbbbbbbbbb";

/// The drawing operations one expanded plate paints at most at the standard
/// text size and the longest fitted project: 621 dotted shadow cells, the
/// plate and its 2 px edge (5), the five hatch rows (5), the clearing (1), the
/// rule (1), the title box and its edge (5), the largest of the twenty desktop
/// objects (the tower's 33 shapes), the divider (1), the two arrows (10), the
/// edge box (4), the watch's strap, dial and two hand bars (4) and the
/// 11-character project's 176 cells — 866 in all. An explicit bounded proxy,
/// not a frame time — the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 866;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's shapes with the longest fitted project at the standard plate and
/// text size, or the folded tab's strip and object.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => expanded_shapes(
            form,
            cut,
            SAMPLE_PROJECT,
            LINE_SIZE,
            PLATE_WIDTH,
            PLATE_HEIGHT,
            0.,
        )
        .len(),
        Density::Tab => {
            tab_shapes(TAB.width, TAB.height).len() + tab_icon_shapes(form, cut, TAB.height).len()
        }
    }
}
