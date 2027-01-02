// ABOUTME: Border Load's plain geometry: the shape list, the rainbow bands, the pixel emitters, the loading border and the folded strip.
// ABOUTME: Raw stops and coordinates only: the inks and GPUI paints live beside this file.

use super::*;

/// Which ink a Border Load shape paints: a branch raw stop for the ground,
/// paper, header, pet, rainbow bands and scanlines, or one of the two held word
/// inks for the pixel lettering.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Tone {
    /// A branch raw stop (`GROUND`, `PAPER`, `INK`, a stripe or a scanline
    /// colour), mapped by [`inks::paint_ink`].
    Raw(u32),
    /// The white project ink held over the black header.
    Project,
    /// The dark ink held over the white paper: the host and the `TAB ` line.
    Word,
}

/// One painted primitive of the Border Load branch, in sheet pixels: every
/// shape in `i = 11` is a filled rectangle (`rect`, the pet bits and the `pix`
/// cells included) or a filled quadrilateral (the four `shape` bands of the
/// rainbow corner).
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
    /// A filled quadrilateral, its corners in the order `shape` gives them.
    Quad { points: [(f32, f32); 4], ink: Tone },
}

impl Shape {
    /// The raw branch stops this shape paints, if it stands on one; the held
    /// word inks are resolved by the shared [`Reading`](super::super::palette::Reading).
    #[cfg(test)]
    pub(crate) fn raw_inks(&self) -> Vec<u32> {
        match self {
            Self::Rect {
                ink: Tone::Raw(raw),
                ..
            }
            | Self::Quad {
                ink: Tone::Raw(raw),
                ..
            } => vec![*raw],
            _ => Vec::new(),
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
        let rows = glyph(character).unwrap_or(SPACE);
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

/// The Atlas `pet(x, y, s, v, kind)`: every set bit of the `(F + 3) % 5` mask
/// as one `s × s` square, `(x + q · s, y + j · s)`.
pub(crate) fn pet_rects(
    form: u8,
    cut: u8,
    x: f32,
    y: f32,
    scale: f32,
    ink: Tone,
    out: &mut Vec<Shape>,
) {
    for (row, bits) in pet_mask_row(form, cut).iter().enumerate() {
        for column in 0..8u8 {
            if bits & (0x80 >> column) == 0 {
                continue;
            }
            rect(
                out,
                x + f32::from(column) * scale,
                y + row as f32 * scale,
                scale,
                scale,
                ink,
            );
        }
    }
}

/// The rainbow corner's four bands at `(x, y)` with unit `v`, as quadrilaterals
/// in the branches' own corner order.
pub(crate) fn rainbow_rects(x: f32, y: f32, v: f32, out: &mut Vec<Shape>) {
    for (points, stripe) in rainbow_bands(x, y, v) {
        out.push(Shape::Quad {
            points,
            ink: Tone::Raw(stripe),
        });
    }
}

/// The loading border's scanline rows on a `width × height` plate at `elapsed`
/// seconds for `form`: every 2-unit row in turn, full width in the 10 px top
/// and bottom bands and the 9 px side strips between them.
pub(crate) fn border_rects(form: u8, width: f32, height: f32, elapsed: f64, out: &mut Vec<Shape>) {
    let bands = (height / SCAN_STEP).ceil() as u32;
    for band in 0..bands {
        let j = band as f32 * SCAN_STEP;
        let ink = Tone::Raw(scan_colour(j, form, elapsed));
        if j < PAPER_TOP || j >= height - PAPER_BOTTOM {
            rect(out, 0., j, width, SCAN_STEP, ink);
        } else {
            rect(out, 0., j, PAPER_SIDE, SCAN_STEP, ink);
            rect(out, width - PAPER_SIDE, j, PAPER_SIDE, SCAN_STEP, ink);
        }
    }
}

/// The expanded plate's static art shapes for `form`, `cut` at `text_size` on a
/// `width × height` plate: the black ground, the white paper, the black header,
/// the rainbow corner, the pet glyph and the loading border at `elapsed`. The
/// words are the separate [`project_shapes`], [`host_shapes`] and
/// [`tab_line_shapes`], painted over this layer.
pub(crate) fn plate_shapes(
    form: u8,
    cut: u8,
    text_size: f32,
    width: f32,
    height: f32,
    elapsed: f64,
) -> Vec<Shape> {
    let mut out = Vec::new();
    rect(&mut out, 0., 0., width, height, Tone::Raw(GROUND));
    let (left, top, width_, height_) = paper_rect(width, height);
    rect(&mut out, left, top, width_, height_, Tone::Raw(PAPER));
    let (left, top, width_, height_) = header_rect(width, text_size);
    rect(&mut out, left, top, width_, height_, Tone::Raw(INK));
    rainbow_rects(RAINBOW_LEFT, RAINBOW_TOP, RAINBOW_UNIT, &mut out);
    pet_rects(
        form,
        cut,
        PET_LEFT,
        band_top(text_size),
        PET_SCALE,
        Tone::Raw(INK),
        &mut out,
    );
    border_rects(form, width, height, elapsed, &mut out);
    out
}

/// The bitmap project in local coordinates from `(ox, oy)`: the model's own
/// project in its own case at the title face. Empty when the run is not in the
/// pixel table and native shaping draws it.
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
        Tone::Project,
        &mut out,
    );
    out
}

/// The bitmap oversized host in local coordinates from `(ox, oy)`: the
/// uppercased host at the host face. Empty when the run is not in the pixel
/// table and native shaping draws it.
pub(crate) fn host_shapes(host: &str, text_size: f32, ox: f32, oy: f32) -> Vec<Shape> {
    let text = strip_isolates(host).to_ascii_uppercase();
    if !pix_supported(&text) {
        return Vec::new();
    }
    let mut out = Vec::new();
    pix_rects(&text, ox, oy, host_face(text_size), Tone::Word, &mut out);
    out
}

/// The bitmap `TAB ` line in local coordinates from `(ox, oy)`: the static
/// `TAB ` label and the model's uppercase ordinal on one advance. Empty when
/// the run is not in the pixel table.
pub(crate) fn tab_line_shapes(ordinal: &str, text_size: f32, ox: f32, oy: f32) -> Vec<Shape> {
    let text = tab_line_string(ordinal).to_ascii_uppercase();
    if !pix_supported(&text) {
        return Vec::new();
    }
    let face = body_face(text_size);
    let mut out = Vec::new();
    let pen = pix_rects("TAB ", ox, oy, face, Tone::Word, &mut out);
    pix_rects(
        &ordinal.to_ascii_uppercase(),
        pen,
        oy,
        face,
        Tone::Word,
        &mut out,
    );
    out
}

/// The folded tab's strip shapes on a `width × height` tab: the black ground
/// the reverse-polarity pet and corner stand on.
pub(crate) fn tab_shapes(width: f32, height: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    rect(&mut out, 0., 0., width, height, Tone::Raw(GROUND));
    out
}

/// The mini pet's shapes inside the 26 px art box: the same eight mask bytes at
/// 2 × 2 cells, at the box's `(5, 5)` in the light `L` the Atlas reverses it to.
pub(crate) fn tab_icon_shapes(form: u8, cut: u8) -> Vec<Shape> {
    let mut out = Vec::new();
    pet_rects(
        form,
        cut,
        TAB_PET.0,
        TAB_PET.1,
        MINI_PET_SCALE,
        Tone::Raw(PAPER),
        &mut out,
    );
    out
}

/// The folded tab's rainbow corner inside its reserved 36 × 12 box: the same
/// four bands at the Atlas mini's `v = 6`.
pub(crate) fn tab_rainbow_shapes() -> Vec<Shape> {
    let mut out = Vec::new();
    rainbow_rects(0., 0., TAB_RAINBOW_UNIT, &mut out);
    out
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
    if tab_line_bitmap_fits(ordinal, text_size) {
        let (left, top, _, _) = tab_line_box(ordinal, text_size);
        out.extend(tab_line_shapes(ordinal, text_size, left, top));
    }
    out
}

/// The longest fitted bitmap project, host and ordinal the standard plate
/// draws: 22 project characters (the 267-unit room at the 12 px title
/// advance), 9 host characters (the 174-unit room at the 19 px host advance)
/// and a seven-character `TAB ` line (the 112-unit room at the 13 px body
/// advance).
#[cfg(test)]
const SAMPLE_PROJECT: &str = "bbbbbbbbbbbbbbbbbbbbbb";
#[cfg(test)]
const SAMPLE_HOST: &str = "BBBBBBBBB";
#[cfg(test)]
const SAMPLE_ORDINAL: &str = "#99";

/// The drawing operations one expanded plate paints at most, at the standard
/// text size and the longest fitted runs: the ground, paper and header, the
/// four rainbow bands, the pet's 40 cells, the loading border's 94 rows (10
/// full-width bands and 42 pairs of side strips), the 352 cells of a
/// 22-character project, the 180 cells of a 9-character host and the TAB
/// line's seven characters at the densest glyphs. An explicit bounded proxy,
/// not a frame time — the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 774;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's shapes with the longest fitted words at the standard plate and text
/// size, or the folded tab's strip, mini pet and rainbow corner.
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
        Density::Tab => {
            tab_shapes(TAB.width, TAB.height).len()
                + tab_icon_shapes(form, cut).len()
                + tab_rainbow_shapes().len()
        }
    }
}
