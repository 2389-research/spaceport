// ABOUTME: The Atlas inkfont pixel face and the PET glyph tables: 75 glyphs, five figures and fifteen ROM rows.
// ABOUTME: Plain tables and geometry shared by the Ready and Border Load studies; no colour, window or clock.

//! The Atlas canvas's bitmap lettering and its 8 × 8 PET glyphs, shared by the
//! two studies that draw in them: Ready (treatment 46, `vintageArt` `i = 10`)
//! and Border Load (treatment 47, `i = 11`).
//!
//! [`GLYPHS`] is the Atlas `inkfont` table transcribed exactly: every glyph is
//! seven rows of five bits (`0x10 >> column`), except the five lowercase
//! descenders `g j p q y`, which carry an eighth row. [`glyph`] reads one row
//! set out of it and [`pix_rects`](super::ready::pix_rects) draws a run as
//! pixels; a run with any character the table lacks keeps native shaping as a
//! whole, so a CJK, emoji or unsupported run is never dropped.
//!
//! [`FIGURES`] and [`ROM`] are the Atlas `pet` tables: the five original
//! figures `figures[F]` for `C = 0` and the fifteen ROM glyphs
//! `rom[5(C − 1) + F]` for `C > 0`, each eight rows of eight bits, bit
//! `0x80 >> column` left to right. [`pet_mask`] addresses them; the treatments
//! differ only in which mask row they read (`F` in Ready, `(F + 3) mod 5` in
//! Border Load's every bank).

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
pub(crate) const SPACE: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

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

/// The Atlas `pix` glyph face at `text_size`: the pixel unit (a 7-row glyph is
/// seven units tall), the column width and the heavy width. Ready draws its
/// title at `w = h = 2, heavy = 0`, its host at `h = 4, w = 3, heavy = 1` and
/// its `TAB ` line at `w = h = 2, heavy = 1`; Border Load draws its project,
/// host and `TAB ` line in the same three faces, which are these at the body's
/// 14 px (`unit = 2`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PixFace {
    /// One pixel cell down.
    pub(crate) h: f32,
    /// One column across.
    pub(crate) w: f32,
    /// Extra width for the bold `heavy` weight.
    pub(crate) heavy: f32,
}

/// The whole pixel unit at `text_size`: one glyph row, rounded to whole pixels
/// so the bitmap stays crisp, never less than one.
pub(crate) fn bitmap_unit(text_size: f32) -> f32 {
    (text_size / 7.).round().max(1.)
}

/// One 7-row line's height at `text_size`, in whole pixel cells.
pub(crate) fn row_height(text_size: f32) -> f32 {
    7. * bitmap_unit(text_size)
}

/// The title's face (`h = w = unit, heavy = 0`): Ready's `pix(…, 17, 2, b, 2,
/// 0, …)` and Border Load's `pix(project, 19, 14, 2, L)`.
pub(crate) fn title_face(text_size: f32) -> PixFace {
    let unit = bitmap_unit(text_size);
    PixFace {
        h: unit,
        w: unit,
        heavy: 0.,
    }
}

/// The body face (`h = w = unit, heavy = unit / 2`): Ready's `pix('TAB ' + code,
/// 239, 51, 2, b, 2, 1)` and Border Load's `pix('TAB ' + code, 241, 55, 2, K,
/// 2, 1)`; Ready's same face with `heavy = 0` draws its READY prompt.
pub(crate) fn body_face(text_size: f32) -> PixFace {
    let unit = bitmap_unit(text_size);
    PixFace {
        h: unit,
        w: unit,
        heavy: (unit / 2.).floor(),
    }
}

/// The host's face (`h = 2 · unit, w = 1.5 · unit, heavy = unit / 2`): Ready's
/// `pix(upper, 65, 43, 4, b, 3, 1)` and Border Load's `pix(upper, 67, 48, 4,
/// K, 3, 1)`.
pub(crate) fn host_face(text_size: f32) -> PixFace {
    let unit = bitmap_unit(text_size);
    PixFace {
        h: 2. * unit,
        w: 1.5 * unit,
        heavy: (unit / 2.).floor(),
    }
}

/// `form` clamped to the five pet masks, as Professional and Workbench clamp
/// their study's finite tables: past the fifth, the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `cut` clamped to the four mask families: `0` the five original figures and
/// `1..=3` the ROM rows; past the fourth, the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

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

/// Strip the bidi isolates the display list wraps a host in: the pixel path
/// draws the glyphs themselves, and no pixel glyph exists for U+2068 or
/// U+2069, so the run's support and advance read the bare text.
pub(crate) fn strip_isolates(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .collect()
}
