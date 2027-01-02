// ABOUTME: Filer's plain geometry: the shape list, the stipple, the bevels, arrows and xmark, the desktop-object conversion and the folded strip.
// ABOUTME: Raw stops and coordinates only: the inks and GPUI paints live beside this file.

use super::super::workbench;
use super::*;

/// Which ink a Filer shape paints: a branch raw stop resolved by
/// [`inks::paint_ink`], or a stop held to the graphic floor over the white
/// directory (the object bank's frame and rail strokes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Tone {
    /// A branch raw stop (`STONE`, `TITLE`, `PAPER`, `INK`, `BLACK`, an object
    /// colour), mapped by [`inks::paint_ink`].
    Raw(u32),
    /// A branch raw stop held to [`GRAPHIC_CONTRAST`](super::super::palette::GRAPHIC_CONTRAST)
    /// over the white directory: the object bank's `Outline` and `OnRail`
    /// tokens.
    Held(u32),
}

/// One painted primitive of the Filer branch, in sheet pixels: a filled
/// rectangle, a stroked segment or polyline, a filled polygon or a disc. The
/// plate's stone field, stipple, edge, bevels, buttons, glyphs, arrows and
/// directory are rectangles; the desktop-object bank brings strokes, discs and
/// polygons with it.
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

/// The Atlas `rail(x, y, w, h, light, shade)`: the top and left bars in `light`
/// and the right and bottom in `shade`, one unit thick.
fn rail(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, light: Tone, shade: Tone) {
    rect(out, x, y, width, 1., light);
    rect(out, x, y, 1., height, light);
    rect(out, x + width - 1., y, 1., height, shade);
    rect(out, x, y + height - 1., width, 1., shade);
}

/// The Atlas `bevel(x, y, w, h, v)` for the up (default) state every Filer
/// bevel takes: the fill `v`, the white/black outer rail and the
/// `#dfdfdf`/`#808080` inner rail at one unit in.
fn bevel(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, fill: Tone) {
    rect(out, x, y, width, height, fill);
    rail(out, x, y, width, height, Tone::Raw(WHITE), Tone::Raw(BLACK));
    rail(
        out,
        x + 1.,
        y + 1.,
        width - 2.,
        height - 2.,
        Tone::Raw(BEVEL_LIGHT),
        Tone::Raw(GREY),
    );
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

/// The Atlas `xmark(x, y, v = K)`: eight `2 × 1` rows, each two dashes at
/// `x + q` and `x + 7 − q`.
fn xmark(out: &mut Vec<Shape>, x: f32, y: f32, ink: Tone) {
    for row in 0..XMARK_ROWS {
        let q = row as f32;
        rect(out, x + q, y + q, XMARK_ARM, 1., ink);
        rect(
            out,
            x + XMARK_ROWS as f32 - 1. - q,
            y + q,
            XMARK_ARM,
            1.,
            ink,
        );
    }
}

/// Whether the 1 px stipple dot at `(dot_x, dot_y)` sits wholly inside the
/// rectangle `(x, y, width, height)`, so the opaque shape painted after it
/// covers it.
fn covers(x: f32, y: f32, width: f32, height: f32, dot_x: f32, dot_y: f32) -> bool {
    dot_x >= x && dot_x + 1. <= x + width && dot_y >= y && dot_y + 1. <= y + height
}

/// The Atlas stipple `for (j = 0; j < W·H / 3; j++) rect(floor(rnd()·W),
/// floor(rnd()·H), 1, 1, rnd() > .48 ? '#888888' : '#e3e3e3')`, skipping the
/// dots the opaque rectangles in `covered` hide: the same painted image with
/// about a third of the quads.
fn stipple_rects(
    out: &mut Vec<Shape>,
    width: f32,
    height: f32,
    detail: u32,
    covered: &[(f32, f32, f32, f32)],
) {
    for dot in stipple(width, height, detail).iter() {
        if covered
            .iter()
            .any(|&(x, y, w, h)| covers(x, y, w, h, dot.x, dot.y))
        {
            continue;
        }
        let ink = if dot.dark { STIP_DARK } else { STIP_PALE };
        rect(out, dot.x, dot.y, 1., 1., Tone::Raw(ink));
    }
}

/// One desktop-object ink token in this study's tones: Workbench's `Outline`
/// and `OnRail` holds stand over Filer's white directory, and its `Raw` stops
/// stay raw. Workbench's icon bank emits no text token, which
/// [`object_bank_uses_text_token`] pins; a text token would hold over the
/// paper here.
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

/// One Workbench shape as a Filer shape, its ink tokens converted by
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

/// The Atlas `desktopIcon(f = 2, x, y, z)` bank `B = 2`, where `kind = (2 + C) %
/// 4` selects the class and `who = F` the object. That is the bank-1
/// transcription's `(1 + (C + 1)) % 4`, so the geometry is Workbench's shared
/// transcription of the same twenty objects — called with the class index
/// advanced by one — converted into this study's tones over its white directory.
pub(crate) fn object_shapes(form: u8, cut: u8, x: f32, y: f32, z: f32) -> Vec<Shape> {
    let mut source = Vec::new();
    workbench::desktop_icon(&mut source, form, cut.wrapping_add(1) % 4, x, y, z, false);
    source.iter().map(convert).collect()
}

/// The expanded plate's art shapes for `form`, `cut` and the stipple `detail`
/// at `text_size` on a `width × height` plate: the stone field and its stipple,
/// the plate edge, the warm title bar, the four bevel buttons with their glyphs
/// and xmark, the white directory and its edge, the desktop object, and the
/// scroll column with the thumb at `elapsed`. The path header, the project and
/// the tag are native text and painted over this layer.
pub(crate) fn plate_shapes(
    form: u8,
    cut: u8,
    detail: u32,
    text_size: f32,
    width: f32,
    height: f32,
    elapsed: f64,
) -> Vec<Shape> {
    let mut out = Vec::new();
    rect(&mut out, 0., 0., width, height, Tone::Raw(STONE));
    let bar = bar_rect(width, text_size);
    let panel = panel_rect(width, text_size);
    stipple_rects(&mut out, width, height, detail, &[bar, panel]);
    edge(&mut out, 0., 0., width, height, Tone::Raw(INK), 1.);
    bevel(&mut out, bar.0, bar.1, bar.2, bar.3, Tone::Raw(TITLE));
    window_buttons(&mut out, width, text_size);
    rect(
        &mut out,
        panel.0,
        panel.1,
        panel.2,
        panel.3,
        Tone::Raw(PAPER),
    );
    edge(
        &mut out,
        panel.0,
        panel.1,
        panel.2,
        panel.3,
        Tone::Raw(INK),
        1.,
    );
    out.extend(object_shapes(
        form,
        cut,
        OBJECT_X,
        object_centre_y(text_size),
        OBJECT_SCALE,
    ));
    scroll_column(&mut out, width, elapsed);
    out
}

/// The four bevel buttons along the warm bar at `text_size`: the two leading
/// squares at x = 2 and x = 25, the close square carrying the Atlas
/// `xmark(32, 10)` and the other three carrying the `edge(x + 5, 8, 12, 11, K)`
/// glyph with its pale `rect(x + 6, 9, 8, 2, L)` bar.
fn window_buttons(out: &mut Vec<Shape>, width: f32, text_size: f32) {
    let height = title_height(text_size);
    let glyph_top = button_glyph_top(height);
    for (index, x) in button_lefts(width).into_iter().enumerate() {
        bevel(out, x, BAR_TOP, BUTTON_WIDTH, height, Tone::Raw(STONE));
        if index == 1 {
            xmark(out, x + XMARK_INSET, xmark_top(height), Tone::Raw(INK));
        } else {
            edge(
                out,
                x + GLYPH_INSET,
                glyph_top,
                GLYPH_WIDTH,
                GLYPH_HEIGHT,
                Tone::Raw(INK),
                1.,
            );
            rect(
                out,
                x + GLYPH_INSET + GLYPH_BAR_DROP,
                glyph_top + GLYPH_BAR_DROP,
                GLYPH_BAR_WIDTH,
                GLYPH_BAR_HEIGHT,
                Tone::Raw(PAPER),
            );
        }
    }
}

/// The scroll column: the up bevel `bevel(354, 30, 21, 20, G)` with its
/// `arrow(364, 36, true)`, the down bevel `bevel(354, 78, 21, 21, G)` with its
/// `arrow(364, 91, false)` and the moving thumb `bevel(354, 54 + round(3·sin(
/// 1.65·t)), 21, 18, G)` painted last.
fn scroll_column(out: &mut Vec<Shape>, width: f32, elapsed: f64) {
    let [up, down] = arrow_bevels(width);
    bevel(out, up.0, up.1, up.2, up.3, Tone::Raw(STONE));
    arrow(out, ARROW_CENTRE, UP_ARROW_TOP, true, Tone::Raw(INK));
    bevel(out, down.0, down.1, down.2, down.3, Tone::Raw(STONE));
    arrow(out, ARROW_CENTRE, DOWN_ARROW_TOP, false, Tone::Raw(INK));
    let (x, y, w, h) = thumb_rect(width, elapsed);
    bevel(out, x, y, w, h, Tone::Raw(STONE));
}

/// The folded tab's strip shapes on a `width × height` tab: the stone field and
/// its stipple, the plate edge, the warm bar over the whole measured height,
/// the leading 23 px object bevel and — while the tab keeps its preferred
/// width — the trailing depth bevel with its glyph. At the 32 px strip every
/// shape lands on the Atlas mini's own coordinate.
pub(crate) fn tab_shapes(width: f32, height: f32, detail: u32) -> Vec<Shape> {
    let mut out = Vec::new();
    rect(&mut out, 0., 0., width, height, Tone::Raw(STONE));
    let bar = (
        TAB_BEVEL_INSET,
        TAB_BEVEL_TOP,
        width - 2. * TAB_BEVEL_INSET,
        tab_bevel_height(height),
    );
    stipple_rects(&mut out, width, height, detail, &[bar]);
    edge(&mut out, 0., 0., width, height, Tone::Raw(INK), 1.);
    bevel(&mut out, bar.0, bar.1, bar.2, bar.3, Tone::Raw(TITLE));
    let (mark_x, mark_y, mark_w, mark_h) = tab_mark_box(height);
    bevel(&mut out, mark_x, mark_y, mark_w, mark_h, Tone::Raw(STONE));
    if tab_keeps_depth(width) {
        let (x, y, w, h) = tab_depth_box(width, height);
        bevel(&mut out, x, y, w, h, Tone::Raw(STONE));
        let glyph_top = tab_glyph_top(height);
        edge(
            &mut out,
            x + GLYPH_INSET,
            glyph_top,
            GLYPH_WIDTH,
            GLYPH_HEIGHT,
            Tone::Raw(INK),
            1.,
        );
        rect(
            &mut out,
            x + GLYPH_INSET + GLYPH_BAR_DROP,
            glyph_top + GLYPH_BAR_DROP,
            GLYPH_BAR_WIDTH,
            GLYPH_BAR_HEIGHT,
            Tone::Raw(PAPER),
        );
    }
    out
}

/// The mini object's shapes inside the leading bevel box: the same bank-2
/// object at the Atlas mini's 0.91× scale, centred on the bevel at `height`.
pub(crate) fn tab_icon_shapes(form: u8, cut: u8, height: f32) -> Vec<Shape> {
    let (cx, cy) = tab_object_centre(height);
    object_shapes(form, cut, cx, cy, MINI_OBJECT_SCALE)
}

/// The seed the primitive bound counts its stipple from: fixture 01's `D`
/// (PRD §74).
#[cfg(test)]
pub(crate) const SAMPLE_DETAIL: u32 = 2_355_164_898;

/// The drawing operations one expanded plate paints at most, at the basic line
/// and fixture 01's `D`: the stone field (1), its 1458 painted stipple dots,
/// the plate edge (4), the warm bar (9), the four bevel buttons with their
/// twenty-seven glyph bars and sixteen xmark dashes (67), the white directory
/// (5), the largest of the twenty desktop objects (33) and the scroll column
/// with its thumb (37) — 1614 in all. An explicit bounded proxy, not a frame
/// time — the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 1_614;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's shapes at the standard plate and basic line size with fixture 01's
/// stipple seed, or the folded tab's strip and object.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => plate_shapes(
            form,
            cut,
            SAMPLE_DETAIL,
            LINE_SIZE,
            PLATE_WIDTH,
            PLATE_HEIGHT,
            0.,
        )
        .len(),
        Density::Tab => {
            tab_shapes(TAB.width, TAB.height, SAMPLE_DETAIL).len()
                + tab_icon_shapes(form, cut, TAB.height).len()
        }
    }
}
