// ABOUTME: Ready's plain geometry: the shape list, the Atlas pixel glyph table, the pet ROM and masks, the screen, pet, words and folded strip.
// ABOUTME: Raw stops and coordinates only: the inks and GPUI paints live beside this file.

use super::*;

/// Which ink a Ready shape paints: a branch raw stop for the surround, screen,
/// pet and cursor, or one of the shared role inks for the pixel words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Tone {
    /// A branch raw stop (`SCREEN` or `PHOSPHOR`), mapped by [`inks::paint_ink`].
    Raw(u32),
    /// The shared role ink for the project, the ordinal and the READY prompt.
    Text,
    /// The shared role ink for the host and the static `TAB ` label.
    Muted,
}

/// One painted primitive of the Ready branch, in sheet pixels: every shape in
/// `i = 10` is a filled rectangle (`rect`), the pet bits, the cursor and the
/// `pix` cells included.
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
}

impl Shape {
    /// The raw branch stops this shape paints, if it stands on one; the role
    /// inks are resolved by the shared [`Reading`](super::super::palette::Reading).
    #[cfg(test)]
    pub(crate) fn raw_inks(&self) -> Vec<u32> {
        match self {
            Self::Rect {
                ink: Tone::Raw(raw),
                ..
            } => vec![*raw],
            Self::Rect { .. } => Vec::new(),
        }
    }
}

/// The Atlas `inkfont` glyph table, transcribed exactly: each glyph is seven
/// rows of five bits (`0x10 >> column`), except the five lowercase descenders
/// `g j p q y`, which carry an eighth row. One blank column separates
/// characters through the `pix` step.
pub(crate) const GLYPHS: [(char, &[u8]); 75] = [
    ('A', &[0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11]),
    ('B', &[0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E]),
    ('C', &[0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E]),
    ('D', &[0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E]),
    ('E', &[0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F]),
    ('F', &[0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10]),
    ('G', &[0x0F, 0x10, 0x10, 0x17, 0x11, 0x11, 0x0F]),
    ('H', &[0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11]),
    ('I', &[0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E]),
    ('J', &[0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C]),
    ('K', &[0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11]),
    ('L', &[0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F]),
    ('M', &[0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11]),
    ('N', &[0x11, 0x19, 0x19, 0x15, 0x13, 0x13, 0x11]),
    ('O', &[0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E]),
    ('P', &[0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10]),
    ('Q', &[0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D]),
    ('R', &[0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11]),
    ('S', &[0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E]),
    ('T', &[0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04]),
    ('U', &[0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E]),
    ('V', &[0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04]),
    ('W', &[0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A]),
    ('X', &[0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11]),
    ('Y', &[0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04]),
    ('Z', &[0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F]),
    ('a', &[0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F]),
    ('b', &[0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x1E]),
    ('c', &[0x00, 0x00, 0x0E, 0x11, 0x10, 0x11, 0x0E]),
    ('d', &[0x01, 0x01, 0x0D, 0x13, 0x11, 0x11, 0x0F]),
    ('e', &[0x00, 0x00, 0x0E, 0x11, 0x1F, 0x10, 0x0E]),
    ('f', &[0x06, 0x09, 0x08, 0x1C, 0x08, 0x08, 0x08]),
    ('g', &[0x00, 0x00, 0x0F, 0x11, 0x11, 0x0F, 0x01, 0x0E]),
    ('h', &[0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x11]),
    ('i', &[0x04, 0x00, 0x0C, 0x04, 0x04, 0x04, 0x0E]),
    ('j', &[0x02, 0x00, 0x06, 0x02, 0x02, 0x02, 0x12, 0x0C]),
    ('k', &[0x10, 0x10, 0x12, 0x14, 0x18, 0x14, 0x12]),
    ('l', &[0x0C, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E]),
    ('m', &[0x00, 0x00, 0x1A, 0x15, 0x15, 0x15, 0x15]),
    ('n', &[0x00, 0x00, 0x16, 0x19, 0x11, 0x11, 0x11]),
    ('o', &[0x00, 0x00, 0x0E, 0x11, 0x11, 0x11, 0x0E]),
    ('p', &[0x00, 0x00, 0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10]),
    ('q', &[0x00, 0x00, 0x0F, 0x11, 0x11, 0x0F, 0x01, 0x01]),
    ('r', &[0x00, 0x00, 0x16, 0x19, 0x10, 0x10, 0x10]),
    ('s', &[0x00, 0x00, 0x0F, 0x10, 0x0E, 0x01, 0x1E]),
    ('t', &[0x08, 0x08, 0x1E, 0x08, 0x08, 0x09, 0x06]),
    ('u', &[0x00, 0x00, 0x11, 0x11, 0x11, 0x13, 0x0D]),
    ('v', &[0x00, 0x00, 0x11, 0x11, 0x11, 0x0A, 0x04]),
    ('w', &[0x00, 0x00, 0x11, 0x11, 0x15, 0x15, 0x0A]),
    ('x', &[0x00, 0x00, 0x11, 0x0A, 0x04, 0x0A, 0x11]),
    ('y', &[0x00, 0x00, 0x11, 0x11, 0x11, 0x0F, 0x01, 0x0E]),
    ('z', &[0x00, 0x00, 0x1F, 0x02, 0x04, 0x08, 0x1F]),
    ('0', &[0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E]),
    ('1', &[0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E]),
    ('2', &[0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F]),
    ('3', &[0x1F, 0x02, 0x04, 0x06, 0x01, 0x11, 0x0E]),
    ('4', &[0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02]),
    ('5', &[0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E]),
    ('6', &[0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E]),
    ('7', &[0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08]),
    ('8', &[0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E]),
    ('9', &[0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C]),
    ('#', &[0x0A, 0x0A, 0x1F, 0x0A, 0x1F, 0x0A, 0x0A]),
    ('-', &[0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00]),
    ('*', &[0x00, 0x04, 0x15, 0x0E, 0x15, 0x04, 0x00]),
    ('/', &[0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10]),
    ('>', &[0x10, 0x08, 0x04, 0x02, 0x04, 0x08, 0x10]),
    ('<', &[0x01, 0x02, 0x04, 0x08, 0x04, 0x02, 0x01]),
    ('+', &[0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00]),
    ('"', &[0x0A, 0x0A, 0x00, 0x00, 0x00, 0x00, 0x00]),
    ('.', &[0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C]),
    (':', &[0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00]),
    ('=', &[0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00]),
    ('_', &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F]),
    (' ', &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]),
];

/// The Atlas `pet` blank glyph `bitset[' ']`: the fallback for a character the
/// `pix` table lacks.
const SPACE: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

/// The five original pet masks `figures[F]` for `C = 0`, eight rows of eight
/// bits, bit `0x80 >> column` left to right.
pub(crate) const FIGURES: [[u8; 8]; 5] = [
    [24, 60, 126, 255, 255, 126, 60, 24],
    [102, 255, 255, 255, 126, 60, 24, 0],
    [195, 102, 255, 189, 255, 60, 66, 129],
    [204, 204, 51, 51, 204, 204, 51, 51],
    [56, 60, 54, 48, 48, 240, 240, 96],
];

/// The fifteen 8 × 8 ROM glyphs for `C > 0`: row `5(C − 1) + F`, each eight
/// rows of eight bits, bit `0x80 >> column` left to right.
pub(crate) const ROM: [[u8; 8]; 15] = [
    [24, 60, 126, 24, 24, 24, 24, 24],
    [60, 66, 165, 129, 165, 153, 66, 60],
    [255, 129, 189, 165, 165, 189, 129, 255],
    [60, 126, 219, 255, 126, 60, 102, 195],
    [6, 12, 24, 63, 126, 12, 24, 48],
    [0, 24, 24, 126, 126, 24, 24, 0],
    [129, 195, 102, 60, 60, 102, 195, 129],
    [24, 60, 126, 219, 24, 24, 60, 126],
    [129, 165, 231, 255, 126, 60, 126, 0],
    [56, 120, 240, 240, 240, 249, 127, 62],
    [255, 129, 66, 36, 36, 66, 129, 255],
    [24, 24, 60, 126, 255, 24, 24, 60],
    [60, 102, 195, 195, 195, 195, 102, 60],
    [24, 219, 126, 60, 60, 126, 219, 24],
    [24, 60, 102, 195, 231, 36, 36, 60],
];

/// The pet mask bytes for `form` and `cut`: `figures[F]` while `C = 0`, and
/// `rom[5(C − 1) + F]` otherwise (PRD §71).
pub(crate) fn pet_mask(form: u8, cut: u8) -> &'static [u8; 8] {
    let form = usize::from(clamped_form(form));
    let cut = clamped_cut(cut);
    if cut == 0 {
        &FIGURES[form]
    } else {
        &ROM[(usize::from(cut) - 1) * 5 + form]
    }
}

/// The glyph `character` draws from the exact Atlas `inkfont` table, or `None`
/// when the table does not carry it.
pub(crate) fn glyph(character: char) -> Option<&'static [u8]> {
    GLYPHS
        .iter()
        .find(|(glyph, _)| *glyph == character)
        .map(|(_, rows)| *rows)
}

/// Whether every character of `text` is in the pixel table; an empty run is not
/// a run to draw as pixels.
pub(crate) fn pix_supported(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|character| glyph(character).is_some())
}

/// One character's advance in `pix`: `5w + heavy + max(1, round(w))`.
pub(crate) fn pix_step(face: PixFace) -> f32 {
    5. * face.w + face.heavy + face.w.round().max(1.)
}

/// The advance of `text` in `pix`: one step a character.
pub(crate) fn pix_advance(text: &str, face: PixFace) -> f32 {
    text.chars().count() as f32 * pix_step(face)
}

/// The drawn ink width of `text` in `pix`: the last glyph's cells included, its
/// trailing blank column left out.
pub(crate) fn pix_ink_width(text: &str, face: PixFace) -> f32 {
    if text.is_empty() {
        return 0.;
    }
    let count = text.chars().count() as f32;
    (count - 1.) * pix_step(face) + 5. * face.w + face.heavy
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
/// (`Math.round(x + l · w)`, `y + j · h`). Answers the pen after the run.
pub(crate) fn pix_rects(
    text: &str,
    x: f32,
    y: f32,
    face: PixFace,
    ink: Tone,
    center: bool,
    out: &mut Vec<Shape>,
) -> f32 {
    let step = pix_step(face);
    let mut pen = if center {
        x - ((text.chars().count() as f32 * step - face.w) / 2.).floor()
    } else {
        x
    };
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

/// The Atlas `pet(x, y, s, v, kind)`: every set bit of the mask as one `s × s`
/// square, `(x + q · s, y + j · s)`.
pub(crate) fn pet_rects(
    form: u8,
    cut: u8,
    x: f32,
    y: f32,
    scale: f32,
    ink: Tone,
    out: &mut Vec<Shape>,
) {
    for (row, bits) in pet_mask(form, cut).iter().enumerate() {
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

/// The expanded plate's static art shapes for `form`, `cut` at `text_size` on a
/// `width × height` plate: the light surround, the dark screen, the pet glyph
/// and the blinking block cursor at `elapsed`. The words are the separate
/// [`title_shapes`], [`host_shapes`], [`tab_line_shapes`] and [`prompt_shapes`].
pub(crate) fn plate_shapes(
    form: u8,
    cut: u8,
    text_size: f32,
    width: f32,
    height: f32,
    elapsed: f64,
) -> Vec<Shape> {
    let mut out = Vec::new();
    rect(&mut out, 0., 0., width, height, Tone::Raw(PHOSPHOR));
    let (left, top, width_, height_) = screen_rect(width, height);
    rect(&mut out, left, top, width_, height_, Tone::Raw(SCREEN));
    pet_rects(
        form,
        cut,
        PET_LEFT,
        band_top(text_size),
        PET_SCALE,
        Tone::Raw(PHOSPHOR),
        &mut out,
    );
    if cursor_visible(elapsed) {
        let (x, y, width, height) = cursor_rect(text_size);
        rect(&mut out, x, y, width, height, Tone::Raw(PHOSPHOR));
    }
    out
}

/// The centred bitmap title in local coordinates from `(ox, oy)`: the two
/// asterisk runs and the uppercased project at the title face. Empty when the
/// decorated run is not in the pixel table and native shaping draws it.
pub(crate) fn title_shapes(project: &str, text_size: f32, ox: f32, oy: f32) -> Vec<Shape> {
    let text = title_string(project);
    if !pix_supported(&text) {
        return Vec::new();
    }
    let mut out = Vec::new();
    pix_rects(
        &text,
        ox,
        oy,
        title_face(project_size(text_size)),
        Tone::Text,
        false,
        &mut out,
    );
    out
}

/// The bitmap oversized host in local coordinates from `(ox, oy)`. Empty when
/// the uppercased host is not in the pixel table and native shaping draws it.
pub(crate) fn host_shapes(host: &str, text_size: f32, ox: f32, oy: f32) -> Vec<Shape> {
    let text = strip_isolates(host).to_ascii_uppercase();
    if !pix_supported(&text) {
        return Vec::new();
    }
    let mut out = Vec::new();
    pix_rects(
        &text,
        ox,
        oy,
        host_face(text_size),
        Tone::Muted,
        false,
        &mut out,
    );
    out
}

/// The bitmap `TAB ` line in local coordinates from `(ox, oy)`: the static
/// `TAB ` label in the muted role ink and the model's uppercase ordinal in the
/// text ink, on one advance. Empty when the run is not in the pixel table.
pub(crate) fn tab_line_shapes(ordinal: &str, text_size: f32, ox: f32, oy: f32) -> Vec<Shape> {
    let text = tab_line_string(ordinal).to_ascii_uppercase();
    if !pix_supported(&text) {
        return Vec::new();
    }
    let face = body_face(text_size);
    let mut out = Vec::new();
    let pen = pix_rects("TAB ", ox, oy, face, Tone::Muted, false, &mut out);
    pix_rects(
        &ordinal.to_ascii_uppercase(),
        pen,
        oy,
        face,
        Tone::Text,
        false,
        &mut out,
    );
    out
}

/// The bitmap `READY.` prompt in local coordinates from `(ox, oy)`: always in
/// the pixel table, so it never needs a native fallback.
pub(crate) fn prompt_shapes(text_size: f32, ox: f32, oy: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    pix_rects(
        "READY.",
        ox,
        oy,
        prompt_face(text_size),
        Tone::Text,
        false,
        &mut out,
    );
    out
}

/// The folded tab's strip shapes on a `width × height` tab: the light surround
/// and the dark 4 px inset screen.
pub(crate) fn tab_shapes(width: f32, height: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    rect(&mut out, 0., 0., width, height, Tone::Raw(PHOSPHOR));
    rect(
        &mut out,
        TAB_SCREEN_INSET,
        TAB_SCREEN_INSET,
        (width - 2. * TAB_SCREEN_INSET).max(0.),
        (height - 2. * TAB_SCREEN_INSET).max(0.),
        Tone::Raw(SCREEN),
    );
    out
}

/// The mini pet's shapes inside the 26 px art box: the same eight mask bytes at
/// 2 × 2 cells, at the box's `(1, 5)` so the pet sits at the strip's `(9, 8)`.
pub(crate) fn tab_icon_shapes(form: u8, cut: u8) -> Vec<Shape> {
    let mut out = Vec::new();
    pet_rects(
        form,
        cut,
        TAB_PET.0,
        TAB_PET.1,
        MINI_PET_SCALE,
        Tone::Raw(PHOSPHOR),
        &mut out,
    );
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
    if title_bitmap_supports(project) {
        let (left, top, _, _) = title_box(project, text_size, width);
        out.extend(title_shapes(project, text_size, left, top));
    }
    if host_bitmap_supports(host) {
        let (left, top, _, _) = host_box(host, text_size);
        out.extend(host_shapes(host, text_size, left, top));
    }
    if tab_line_bitmap_fits(ordinal, text_size) {
        let (left, top, _, _) = tab_line_box(ordinal, text_size);
        out.extend(tab_line_shapes(ordinal, text_size, left, top));
    }
    let (left, top, _, _) = prompt_box(text_size);
    out.extend(prompt_shapes(text_size, left, top));
    out
}

/// The longest fitted bitmap title, host and ordinal the standard plate draws:
/// 15 project characters (the 331-unit title column less the two asterisk runs
/// at the 12 px pixel advance), 9 host characters (the 174-unit room at the
/// 19 px host advance) and a three-character ordinal (the 100-unit TAB room at
/// the 13 px body advance).
#[cfg(test)]
const SAMPLE_PROJECT: &str = "BBBBBBBBBBBBBBB";
#[cfg(test)]
const SAMPLE_HOST: &str = "BBBBBBBBB";
#[cfg(test)]
const SAMPLE_ORDINAL: &str = "#99";

/// The drawing operations one expanded plate paints at most, at the standard
/// text size and the longest fitted runs: the surround and screen, the pet's
/// 42 cells, the cursor, the 86-cell READY prompt, the 88-cell asterisk runs,
/// 15 project characters, 9 host characters and the TAB line's 7 characters at
/// the 20-cell densest glyph. An explicit bounded proxy, not a frame time — the
/// native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 798;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's shapes with the longest fitted words at the standard plate and text
/// size, or the folded tab's strip shapes plus its mini pet.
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
