// ABOUTME: One Bit's art (Atlas vintageArt i = 14, treatment 50): the 327 × 96 Macintosh System 1 plate, its dotted three-unit shadow, hatch, centred pixel project, bank-0 object, host, tag, watch and folded strip.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the object bank, the pixel face, the layout and the folded tab.

//! Treatment 50, One Bit (PRD §75, issue #2081): a 327 × 96 px plate with
//! square corners (Atlas `.badge.retro { border-radius: 0; overflow: hidden }`),
//! one of the vintage studies the Atlas draws in its own canvas at the plate's
//! own size (`vintageArt`, `vintage[14] = ['One Bit', 'Macintosh System 1',
//! …, 327, 96]`, `k = treatment − 1 = 49`, so `i = k − 35 = 14`). The
//! treatment's `k` is 49 and its CSS class is `t49`; the page carries no
//! `.retro.t49` rule, so the plate takes `.badge.retro` alone (and
//! `.retro.mini` when folded). The Atlas branch and PRD §75 are the design's
//! source of truth.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **dotted three-unit shadow** `stip(3, 3, w, h, K)` in the dark
//!   `K = #101010`: the checkerboard `(a + j) % 2 == 0` over the `w × h` field
//!   from `(3, 3)`, whose dots show as the 3 px right and foot bands the white
//!   plate leaves (`w = W − 3 = 324`, `h = H − 3 = 93`);
//! - the **white plate** `rect(0, 0, w, h, L)` in `L = #ffffff` and its **2 px
//!   black edge** `edge(0, 0, w, h, Z, 2)`, the PRD's double black outline;
//! - the **title hatch** `hatch(4, 5, w − 8, 14, Z, 3)`: one 1 px row every
//!   3 px across the head, from `y = 5` down;
//! - the **title clearing** `rect(w / 2 − 73, 3, 146, 18, L)`: the pale box the
//!   centred title stands in, 146 units wide about the window's centre at
//!   x = 162;
//! - the **rule** `rect(0, 22, w, 2, Z)` under the head;
//! - the **title box** `rect(8, 4, 14, 16, L)` and its `edge(9, 5, 12, 12, Z)`
//!   at the head's left;
//! - the **desktop object** `computer(12, 29, 2.38, true)`: the Atlas
//!   `desktopIcon` bank `B = 0` (`kind = C % 4`, `who = F`) at 2.38×, with the
//!   branch's `mono = true` two-value case (`K` body and screen frame, `L`
//!   highlight and screen) on the computer class;
//! - the **host** `txt(host, 85, 67, 30, Z)` and the **tag** `txt(tag, 224,
//!   67, 20, Z)`, both dark `Z` on the plate's shared baseline at y = 67, with
//!   the tag's 42-unit room clear of the watch at x = 266;
//! - the **vertical rule** `rect(w − 19, 24, 1, 68, Z)` at x = 305, the two
//!   arrows `arrow(w − 10, 29, true)` and `arrow(w − 10, 83, false)` in `K`,
//!   and the 18 × 30 edge box `edge(w − 18, 40, 18, 30, Z)` at x = 306;
//! - the **watch**: its black strap `rect(272, 40, 10, 32, Z)`, its pale dial
//!   `disk(277, 56, 11, L, Z, 2)` and the hand
//!   `at(277, 56, floor(t · 4) · TAU / 12, () => { rect(−1, −8, 2, 9, K);
//!   rect(−1, 0, 7, 2, K) })` painted last.
//!
//! The centred project `pix(project, w / 2, 5, 2, Z, 2, 1, 0, true)` is drawn
//! between the title clearing and the rule: the model's own project in its own
//! case at 2 × 2 pixel cells with a 1-unit heavy weight, centred on x = 162
//! with the Atlas's `center` flag (`x −= floor((length · step − w) / 2)`).
//!
//! **F** (`styleOf`) selects the object inside the class **C** (`cutOf`)
//! chooses; **D** places nothing, because the branch draws nothing from the
//! Atlas Park-Miller stream it seeds; **E** is not read either, since the bank
//! is addressed through `F` and `C` directly. The Atlas's `id` is the session's
//! form `F`.
//!
//! Motion: only the watch hand moves, and only on the expanded plate. It steps
//! `floor(4t)` twelfths of a turn at four steps a second over the dial's centre
//! at `(277, 56)`, the hand's two `K` bars turning together. The rest frame
//! `t = 0` stands at twelve o'clock with the minute hand upright and the hour
//! hand to the right, the static frame a plate that may not animate (ID-05,
//! MT-02) still draws; the folded tab draws no watch and never reads a clock.
//! No other shape moves.
//!
//! The folded tab follows the Atlas's 172 × 32 mini strip: the dotted shadow
//! `stip(3, 3, 169, 29, K)`, the white plate `rect(0, 0, 169, 29, L)` and its
//! 2 px edge `edge(0, 0, 169, 29, Z, 2)`, the hatch `hatch(4, 5, 161, 20, Z,
//! 3)`, the clearing `rect(18, 3, 136, 23, L)`, the 23 × 20 title well
//! `rect(3, 3, 23, 20, L)` with `computer(4, 3, .84, true)` at 0.84× and the
//! centred pixel key `pix(key, 86, 7, 2, Z, 1, 1, true)`. PRD §75 asks to paint
//! the object at 0.84× in a 23 × 20 interrupted title well, snap rules to pixel
//! boundaries and keep text away from the stippled shadow. The app's folded tab
//! is the shared 148 × 32 geometry (112..240 wide) whose mark box always leads
//! on the physical left (D3.36, LY-01), so the study is mapped like Green
//! Desk's and Filer's: the dotted shadow bands the strip's 3 px right and foot
//! edges, the white plate fills the rest and takes the 2 px black edge and the
//! hatch rows, the 23 px title well at the 4 px leading inset holds the same
//! bank-0 object at 0.84× centred in the well, the Atlas mini's clearing
//! becomes the measured title column so the shared line (initials, host,
//! ordinal and code) always stands on pale paper, and the line is drawn in the
//! configured mono face at the body size in the shared role inks held over the
//! plate. The title well's 20 px height grows with the measured tab height,
//! keeping its Atlas 3 px top margin and carrying the object's centre with it
//! (AX-02); the trailing 3 px shadow is reserved in [`TAB_TRAIL`] so the shared
//! measure step fits the line in the column the painter actually draws. The tab
//! keeps square corners (`.badge.retro`).
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 14`, whose
//! `#ffffff` is in the dyed-white list `[0, 2, 12, 14]`:
//!
//! - **Full colour**: `#ffffff` (`L`) is dyed white `mix(dye, white, .83)` —
//!   the PRD's "In Color, apply a subtle stock tint" — and every other colour
//!   is mixed `strength > 38 ? .84 : .42` (below `i >= 20`, so `.42` for a flat
//!   colour) toward the tone body `v < .5 ? mix(black, dye, 2v) : mix(dye,
//!   white, 2v − 1)` where `v = (.28R + .55G + .17B) / 255` and `strength =
//!   max − min`. `i = 14` is not in the `#000080` list `{1, 5, 15}`, so the
//!   navy object stop is dyed white like the other flat stops; the dark
//!   `K = #101010` takes the `.42` share and the pure black `Z = #000000` stays
//!   black;
//! - **Mono** and **Tinted**: the shared VS-06 ramps
//!   ([`onebit::inks::mode_stop`](inks::mode_stop)) for every stop, so a
//!   monochrome plate carries no hue and a tinted one stays on its hue. The
//!   paper's ramp maps white to plain white in Mono, so "Mono must work on
//!   plain white" (PRD §75).
//!
//! The plate is a pale study: [`Field::Pale`](super::palette::Field::Pale) on
//! the dyed white plate, whose mapped luminance stays light for all twenty dyes
//! in Full colour and is white in Mono and Tinted. [`stock`] makes that paper
//! the wash's own ground, so [`Reading`](super::palette::Reading) applies
//! AX-02's backdrop-first floors to the surface every word stands on. The
//! project's black `Z`, the host's and tag's `Z` and the hand's, arrows' and
//! shadow dots' `K` are held to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over
//! that paper ([`inks::word_ink`]); the object bank's frame and rail strokes
//! hold to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over it
//! ([`inks::held_ink`]). The pure black `Z` resolves to black in every mode, so
//! the edge, hatch, rule, divider, box edges, strap and dial ring clear the
//! paper with no hold of their own. The folded tab's shared line takes the
//! shared role inks held over the paper ([`inks::line_ink`]).
//!
//! Recorded deviations from the Atlas canvas, all for review:
//!
//! - **Field and contrast floors.** The Atlas paints the white plate over the
//!   dotted shadow field and sets the hand, arrows and dots in `K`. The app
//!   makes the dyed white plate the plate's ground, because that is the surface
//!   every word is painted on, and holds `K` to AX-02's text floor over it.
//!   Where the workspace holds every slot and no dye draws the plate (H-06) the
//!   words take the reading's own `text` and `muted` over the theme's plate, as
//!   every treatment's fallback does, and no canvas is painted.
//! - **Shared role inks.** The Atlas sets the project, host and tag in `Z` and
//!   the arrows and hand in `K`. The app keeps the held dark ink for the words
//!   and marks so every one clears AX-02's contrast floors in every mode, tint
//!   and theme; the folded line takes the shared role map held over the plate.
//! - **Centred columns and fitting.** The Atlas centres the project on `w / 2`
//!   with the title clearing's 146-unit gap, sets the 30 px host at x = 85 with
//!   the helper's default 340 maximum and the 20 px tag at x = 224 with the
//!   same. The app keeps every Atlas lead and centres the project on the
//!   clearing's own centre at x = 162, elided to the 146 units the clearing
//!   opens in the hatch ([`TEXT_LEAD`], [`TEXT_TRAIL`]); the host is capped at
//!   the 139 units between its lead and the tag's and the tag scales down inside
//!   the 42 units between its lead at x = 224 and the watch's disc at x = 266
//!   rather than clipping (AX-02). A pixel project whose run is not in the
//!   table (a CJK title, an elided run) draws in the configured project face
//!   centred in the clearing.
//! - **Model ordinal.** The Atlas prints the tag `'#' + n`, the session's tab
//!   number, and the mini prints `key` = `abbr host #n`. The app prints the
//!   model's literal `#n` ordinal (`Role::Ordinal`) in the tag. The expanded
//!   plate prints no `Role::Code`; the folded tab prints the whole shared line
//!   including the code.
//! - **Plate growth (AX-02).** At 200% text the plate grows through
//!   [`plate_height`]: the title's pixel rows grow the clearing, the hatch and
//!   the rule down, the desktop object keeps its Atlas 2.38× cells and follows
//!   the rule's growth down, the host and tag stand on a shared foot below the
//!   rule, the vertical rule reaches the grown window's foot, and every x lead
//!   stays the Atlas's own (`4, 8, 9, 12, 85, 224, 272, 277, 305, 306, 314`).
//!   The watch, its strap, the two arrows and the 18 × 30 edge box stay at their
//!   Atlas coordinates as decoration.
//! - **The dotted shadow.** The Atlas scatters its checkerboard over the whole
//!   plate and covers the interior with the opaque white plate. The app paints
//!   the same field and covers it the same way, so the painted image is the
//!   checkerboard's visible 3 px right and foot bands; the dots are fixed, so
//!   no seed or repaint changes them (PRD §75: "keep text away from the
//!   stippled shadow").
//! - **Tab mapping.** The Atlas mini is 172 × 32; the app's tab is the shared
//!   148 × 32 geometry (112..240 wide) whose mark box leads on the physical
//!   left. The strip, the dotted 3 px shadow bands, the white plate and its
//!   2 px edge, the hatch, the title well and the object at 0.84× take the
//!   Atlas mini's own coordinates; the mini's clearing becomes the measured
//!   title column, and the trailing 3 px shadow is reserved in [`TAB_TRAIL`].
//!   The mini's key text is the shared mono line.
//! - **Tab growth (AX-02).** The shared measure grows the folded tab taller
//!   than its 32 px Atlas strip when the body line does (`body_height + 2 ·
//!   inset`: 32 px at the 14 px body, 48 px at 200% text). The strip paints the
//!   dotted bands, the plate edge, the hatch and the clearing over the whole
//!   height; the title well keeps its Atlas 3 px top margin and grows downward,
//!   and the object centres on the grown well. At the 32 px strip every shape
//!   lands on the Atlas mini's own coordinate.
//! - **Plate outline and shadow.** The Atlas's `.badge.retro` carries
//!   `box-shadow: 0 4px 10px #12131d33` and the branch paints the plate's own
//!   2 px `Z` edge; as with the other vintage studies that drop shadow is not
//!   painted, and the plate's outer 1 px outline is the shared `Reading::edge`
//!   through `badge.border_1()` rather than a branch colour. The branch paints
//!   no gradients and no alpha suffixes.
//! - **The object bank.** The Atlas `computer(x, y, s, mono, who)` is
//!   `desktopIcon(0, x + 12s, y + 12s, s · 1.07, mono, who)`, whose class is
//!   `kind = (0 + C) % 4`. That is the same bank `(1 + (C + 3)) % 4`, so the
//!   study shares Workbench's transcription of the bank rather than writing
//!   the twenty objects twice: [`shapes::object_shapes`] calls it with the
//!   class index advanced by three and the branch's `mono` flag, which draws
//!   the computer class's two-value `K`/`L` case.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The Atlas pixel face and its blank glyph One Bit draws its project in:
/// re-exported here so the study reads the shared table as its own.
pub(crate) use super::pixfont::{
    PixFace, body_face, pix_advance, pix_ink_width, pix_step, pix_supported,
};

/// The painted plate — the dotted shadow, plate, hatch, clearing, rule, title
/// box, object, watch, divider, arrows, host, tag and folded strip — lives
/// beside this file in `paint.rs`, the branch's inks in `inks.rs` and its plain
/// geometry in `shapes.rs`, so the model here holds no GPUI type.
mod inks;
mod paint;
mod shapes;

pub(crate) use inks::*;
pub(crate) use paint::body;
pub(crate) use shapes::*;

/// The treatment ID One Bit draws (PRD §75, issue #2081).
pub(crate) const TREATMENT: u8 = 50;

/// The size every body word is shaped at, against the body's `text_size`: the
/// Atlas draws the project at 2 × 2 pixel cells (7 rows = 14 px) and the folded
/// key at the same 14 px line, so the body's 14 px line is the basic line and
/// the project is `14 / 14 = 1×`.
pub(crate) const LINE_SIZE: f32 = 14.;
pub(crate) const PROJECT_SIZE: f32 = 14.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 30 px and tag's 20 px against the 14 px basic line,
/// [`HOST_SCALE`] and [`ORDINAL_SCALE`] times the body: `txt(host, 85, 67, 30,
/// Z)` and `txt(tag, 224, 67, 20, Z)`.
pub(crate) const HOST_SIZE: f32 = 30.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;
pub(crate) const ORDINAL_SIZE: f32 = 20.;
pub(crate) const ORDINAL_SCALE: f32 = ORDINAL_SIZE / LINE_SIZE;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// One Bit's expanded plate: 327 × 96, square corners (`.badge.retro
/// { border-radius: 0 }`), with the centred project in the hatch's clearing and
/// the host and tag between the object and the watch. The width is fixed, so
/// the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 4.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// One Bit's folded tab: 32 px tall, square corners (`.badge.retro`), with the
/// 23 px title well at the leading 4 px inset and the shared line in the title
/// column after it.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 4.,
    height: 32.,
    inset: 4.,
    mark: 23.,
    mark_gap: 4.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The plate the vintage art draws in: the canvas is the plate's own size
/// (`vintage[14]` has `[327, 96]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 327.;
pub(crate) const PLATE_HEIGHT: f32 = 96.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The dotted shadow band the white plate leaves at the plate's right and foot:
/// `w = W − 3` and `h = H − 3`.
pub(crate) const SHADOW: f32 = 3.;
pub(crate) const WINDOW_WIDTH: f32 = PLATE_WIDTH - SHADOW;
pub(crate) const WINDOW_HEIGHT: f32 = PLATE_HEIGHT - SHADOW;

/// The white plate's own 2 px black edge `edge(0, 0, w, h, Z, 2)`.
pub(crate) const WINDOW_EDGE: f32 = 2.;

/// The vertical padding the plate carries below its plate: the 3 px dotted
/// band at the foot.
pub(crate) const V_PAD: f32 = SHADOW;

/// The Atlas `vintageArt` fixed inks for `i = 14`, before the branch's `enamel`
/// or mode mapping: the dark ink `K = #101010`, the pure black `Z = #000000`
/// and the pale paper `L = #ffffff`. The desktop object's own stops come with
/// Workbench's transcription of the shared bank.
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const PAPER: u32 = 0x00FF_FFFF;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;

/// How far the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 14`
/// is below the `i >= 20` `.56` branch), and the `.83` dyed white `i = 14`
/// shares with `i = 0, 2` and `12`.
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_THRESHOLD: u32 = 38;
pub(crate) const WHITE_DYE_SHARE: f32 = 0.83;

/// The title hatch `hatch(4, 5, w − 8, 14, Z, 3)`: its lead, its top, one row
/// every [`HATCH_STEP`] units and its height at the standard plate.
pub(crate) const HATCH_LEAD: f32 = 4.;
pub(crate) const HATCH_TOP: f32 = 5.;
pub(crate) const HATCH_STEP: f32 = 3.;
pub(crate) const HATCH_HEIGHT: f32 = 14.;

/// The title clearing `rect(w / 2 − 73, 3, 146, 18, L)`: half its width, its
/// top, its width and its height at the standard plate.
pub(crate) const CLEAR_HALF: f32 = 73.;
pub(crate) const CLEAR_TOP: f32 = 3.;
pub(crate) const CLEAR_WIDTH: f32 = 146.;
pub(crate) const CLEAR_HEIGHT: f32 = 18.;

/// The centred project `pix(project, w / 2, 5, 2, Z, 2, 1, 0, true)`: its top
/// on the standard plate, the 3-unit pad between its foot and the rule
/// (`22 − 19`) and the window's centre it is centred on (`w / 2`).
pub(crate) const TITLE_TOP: f32 = 5.;
pub(crate) const TITLE_PAD_BELOW: f32 = 3.;
pub(crate) const TITLE_CENTRE: f32 = WINDOW_WIDTH / 2.;

/// The title's column: the 146-unit clearing about the window's centre, the
/// lead its left edge leaves and the trail the plate keeps past its right edge.
pub(crate) const TEXT_LEAD: f32 = TITLE_CENTRE - CLEAR_HALF;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - CLEAR_WIDTH;

/// The rule `rect(0, 22, w, 2, Z)` under the window's head: its top and its
/// 2-unit height.
pub(crate) const RULE_TOP: f32 = 22.;
pub(crate) const RULE_HEIGHT: f32 = 2.;

/// The title box `rect(8, 4, 14, 16, L)` and its `edge(9, 5, 12, 12, Z)` at the
/// head's left: the box's lead, top and size, and the edge's one-unit inset and
/// 12 × 12 span.
pub(crate) const BOX_LEFT: f32 = 8.;
pub(crate) const BOX_TOP: f32 = 4.;
pub(crate) const BOX_WIDTH: f32 = 14.;
pub(crate) const BOX_HEIGHT: f32 = 16.;
pub(crate) const BOX_EDGE_INSET: f32 = 1.;
pub(crate) const BOX_EDGE_SIZE: f32 = 12.;

/// The baseline the host and the tag stand on in the Atlas branch: `67`, which
/// the app draws as the foot of their line boxes.
pub(crate) const WORDS_BASELINE: f32 = 67.;

/// The host `txt(host, 85, 67, 30, Z)`: its lead, the 13-unit pad it keeps below
/// the rule's foot at the standard plate (`37 − 24`) and the 139 units it keeps
/// clear of the tag's lead at x = 224.
pub(crate) const HOST_LEAD: f32 = 85.;
pub(crate) const HOST_TOP_PAD: f32 = 13.;
pub(crate) const HOST_MAX_WIDTH: f32 = TAG_LEAD - HOST_LEAD;

/// The tag `txt(tag, 224, 67, 20, Z)`: its lead and the 42 units it keeps clear
/// of the watch dial at x = 266 (`X − radius`).
pub(crate) const TAG_LEAD: f32 = 224.;
pub(crate) const TAG_MAX_WIDTH: f32 = WATCH_X - WATCH_RADIUS - TAG_LEAD;

/// The watch: the black strap `rect(272, 40, 10, 32, Z)` and the pale dial
/// `disk(277, 56, 11, L, Z, 2)` at the centre the hand turns about, its 11-unit
/// radius and its 2-unit ring.
pub(crate) const BAND_LEFT: f32 = 272.;
pub(crate) const BAND_TOP: f32 = 40.;
pub(crate) const BAND_WIDTH: f32 = 10.;
pub(crate) const BAND_HEIGHT: f32 = 32.;
pub(crate) const WATCH_X: f32 = 277.;
pub(crate) const WATCH_Y: f32 = 56.;
pub(crate) const WATCH_RADIUS: f32 = 11.;
pub(crate) const WATCH_STROKE: f32 = 2.;

/// The hand `at(277, 56, floor(t · 4) · TAU / 12, …)`: the minute bar
/// `rect(−1, −8, 2, 9)` and the hour bar `rect(−1, 0, 7, 2)` in its own
/// coordinates, the twelve positions and the four steps a second.
pub(crate) const HAND_MINUTE: (f32, f32, f32, f32) = (-1., -8., 2., 9.);
pub(crate) const HAND_HOUR: (f32, f32, f32, f32) = (-1., 0., 7., 2.);
pub(crate) const HAND_POSITIONS: u32 = 12;
pub(crate) const HAND_RATE: f64 = 4.;

/// The vertical rule `rect(w − 19, 24, 1, 68, Z)`: its width, the 19 units it
/// keeps from the plate's right edge, its top and its height at the standard
/// plate.
pub(crate) const DIVIDER_RIGHT_PAD: f32 = 19.;
pub(crate) const DIVIDER_TOP: f32 = 24.;
pub(crate) const DIVIDER_WIDTH: f32 = 1.;
pub(crate) const DIVIDER_HEIGHT: f32 = 68.;

/// The two arrows `arrow(w − 10, 29, true)` and `arrow(w − 10, 83, false)`: the
/// 10 units they keep from the plate's right edge, the two apexes, the `sz = 4`
/// span either side and the `2 · sz + 1` width their rows reach.
pub(crate) const ARROW_RIGHT_PAD: f32 = 10.;
pub(crate) const ARROW_UP_Y: f32 = 29.;
pub(crate) const ARROW_DOWN_Y: f32 = 83.;
pub(crate) const ARROW_SPAN: u32 = 4;

/// The edge box `edge(w − 18, 40, 18, 30, Z)`: the 18 units it keeps from the
/// plate's right edge, its top, its 18 × 30 size.
pub(crate) const EDGE_BOX_RIGHT_PAD: f32 = 18.;
pub(crate) const EDGE_BOX_TOP: f32 = 40.;
pub(crate) const EDGE_BOX_WIDTH: f32 = 18.;
pub(crate) const EDGE_BOX_HEIGHT: f32 = 30.;

/// The desktop object `computer(12, 29, 2.38, true)`: its origin, its 2.38×
/// scale, the `s · 1.07` `desktopIcon` scale and the 12s offset the `computer`
/// helper centres it on. The bank's silhouettes reach 11z from the centre (the
/// palm's and the diskette's 22z boxes, the computer's 24 · 0.9z frame and the
/// clock's 12z crown), the 28.01-unit half-extent the band is laid out on.
pub(crate) const OBJECT_X: f32 = 12.;
pub(crate) const OBJECT_Y: f32 = 29.;
pub(crate) const OBJECT_SCALE: f32 = 2.38;
pub(crate) const OBJECT_CENTRE_OFFSET: f32 = 12. * OBJECT_SCALE;
pub(crate) const OBJECT_Z: f32 = OBJECT_SCALE * 1.07;
pub(crate) const OBJECT_REACH: f32 = 11. * OBJECT_Z;
pub(crate) const OBJECT_CENTRE_X: f32 = OBJECT_X + OBJECT_CENTRE_OFFSET;
pub(crate) const OBJECT_CENTRE_Y: f32 = OBJECT_Y + OBJECT_CENTRE_OFFSET;

/// The 7-unit pad the window keeps below its content at the standard plate, so
/// the plate grows with the bands it carries (AX-02): the object reaches 85.57
/// and the 93-unit window keeps 7 above it.
pub(crate) const WINDOW_PAD: f32 = 7.;

/// The Atlas's 172 × 32 rolled-up mini strip and its compact key
/// `pix(key, 86, 7, 2, Z, 1, 1, true)`.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
#[cfg(test)]
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;
#[cfg(test)]
pub(crate) const MINI_KEY: (f32, f32) = (86., 7.);
#[cfg(test)]
pub(crate) const MINI_KEY_FACE: PixFace = PixFace {
    h: 2.,
    w: 1.,
    heavy: 1.,
};

/// The mini's 23 × 20 title well `rect(3, 3, 23, 20, L)` and the object
/// `computer(4, 3, .84, true)` inside it: the well's 3-unit top margin, the
/// 0.84× computer scale, the 0.84 · 1.07 `desktopIcon` scale the object is
/// drawn at, and the object's centre on the 32 px strip (`(14.08, 13.08)` in
/// the branch, `(11.08, 10.08)` inside the well).
pub(crate) const TAB_MARK_TOP: f32 = 3.;
pub(crate) const TAB_MARK_HEIGHT: f32 = 20.;
#[cfg(test)]
pub(crate) const MINI_OBJECT: (f32, f32) = (14.08, 13.08);
pub(crate) const MINI_SCALE: f32 = 0.84;
pub(crate) const MINI_Z: f32 = MINI_SCALE * 1.07;

/// The mini's hatch `hatch(4, 5, 161, 20, Z, 3)`: its rows' 5 px top margin and
/// the 20-unit height they fill on a 32 px strip. A taller tab fills the inner
/// band between the 3 px margins ([`tab_hatch_height`]).
pub(crate) const TAB_HATCH_TOP: f32 = 5.;
pub(crate) const TAB_HATCH_HEIGHT: f32 = 20.;

/// The mini's clearing `rect(18, 3, 136, 23, L)`: its 3-unit top margin and the
/// 23-unit height it fills on a 32 px strip. The app maps it onto the measured
/// title column, filling the inner band ([`tab_inner_height`]).
pub(crate) const TAB_CLEAR_TOP: f32 = 3.;
pub(crate) const TAB_CLEAR_HEIGHT: f32 = 23.;

/// The folded tab's title column starts after the 23 px title well and the 4 px
/// mark gap at x = 31; the trailing 3 px dotted shadow and 4 px inset take the
/// column's last 7 px, so [`TAB_TRAIL`] is the shadow past the shared
/// reservations.
pub(crate) const TAB_TITLE_LEAD: f32 = TAB.inset + TAB.mark + TAB.mark_gap;
pub(crate) const TAB_TRAIL: f32 = SHADOW;

/// The title line's shaped size: `14 / 14` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The host's shaped size: `30 / 14` times the body, the Atlas's 30 px host.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The tag's shaped size: `20 / 14` times the body, the Atlas's 20 px tag.
pub(crate) fn ordinal_size(text_size: f32) -> f32 {
    text_size * ORDINAL_SCALE
}

/// The title's pixel face: the Atlas `pix(project, w / 2, 5, 2, Z, 2, 1, …)`
/// sets `h = w = 2` and `heavy = 1`, which is the shared table's body face at
/// the 14 px basic line.
pub(crate) fn project_face(text_size: f32) -> PixFace {
    body_face(project_size(text_size))
}

/// The drawn height of the project's pixel line at `text_size`: seven whole
/// rows of the title face.
pub(crate) fn title_row_height(text_size: f32) -> f32 {
    7. * project_face(text_size).h
}

/// The rule's top at `text_size`: the Atlas 22, or the title's foot plus its
/// 3 px pad below when larger text pushes the rule down (AX-02).
pub(crate) fn rule_top(text_size: f32) -> f32 {
    RULE_TOP.max(TITLE_TOP + title_row_height(text_size) + TITLE_PAD_BELOW)
}

/// How far the rule and the bands below it have moved down at `text_size`:
/// `0` at the standard plate.
pub(crate) fn shift(text_size: f32) -> f32 {
    rule_top(text_size) - RULE_TOP
}

/// The title clearing's height at `text_size`: the Atlas 18, or the head's
/// height down to one unit short of the rule when the title outgrows it (AX-02).
pub(crate) fn clear_height(text_size: f32) -> f32 {
    (rule_top(text_size) - 1. - CLEAR_TOP).max(CLEAR_HEIGHT)
}

/// The hatch's height at `text_size`: the Atlas 14, or the title's pixel line
/// when the title outgrows it (AX-02).
pub(crate) fn hatch_height(text_size: f32) -> f32 {
    HATCH_HEIGHT.max(title_row_height(text_size))
}

/// The title clearing's rectangle `rect(w / 2 − 73, 3, 146, 18)` at
/// `text_size`: 146 units wide about the window's centre, growing in height
/// with the head.
pub(crate) fn clear_rect(text_size: f32) -> (f32, f32, f32, f32) {
    (
        TITLE_CENTRE - CLEAR_HALF,
        CLEAR_TOP,
        CLEAR_WIDTH,
        clear_height(text_size),
    )
}

/// The baseline the host and the tag stand on at `text_size`: the Atlas 67, or
/// the rule's foot plus the host's 13-unit pad plus the host's own height when
/// larger text pushes it down (AX-02). At the standard plate both agree at 67.
pub(crate) fn words_foot(text_size: f32) -> f32 {
    WORDS_BASELINE.max(rule_top(text_size) + RULE_HEIGHT + HOST_TOP_PAD + host_size(text_size))
}

/// The host's box at `text_size`: the Atlas lead at x = 85, the words' foot and
/// the 139 units clear of the tag.
pub(crate) fn host_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        HOST_LEAD,
        words_foot(text_size) - host_size(text_size),
        HOST_MAX_WIDTH,
        host_size(text_size),
    )
}

/// The tag's box at `text_size`: the Atlas lead at x = 224, the words' foot and
/// the 42 units clear of the watch.
pub(crate) fn tag_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        TAG_LEAD,
        words_foot(text_size) - ordinal_size(text_size),
        TAG_MAX_WIDTH,
        ordinal_size(text_size),
    )
}

/// The largest scale in `0..=1` at which a tag shaped `width` wide fits its
/// [`TAG_MAX_WIDTH`] box, as the Atlas `fillText` maximum width fits it (AX-02:
/// a wide glyph or long ordinal scales rather than clipping).
pub(crate) fn tag_fit(width: f32) -> f32 {
    if width <= 0. || TAG_MAX_WIDTH <= 0. {
        return 0.;
    }
    (TAG_MAX_WIDTH / width).min(1.)
}

/// The desktop object's centre at `text_size`: the Atlas centre at 57.56, moved
/// down with the rule it sits below (AX-02). The object keeps its Atlas 2.38×
/// cells at every text size.
pub(crate) fn object_centre_y(text_size: f32) -> f32 {
    OBJECT_CENTRE_Y + shift(text_size)
}

/// The lowest ink the bands reach at `text_size`: the object's 11z reach, the
/// watch's strap foot at 72 or the host's and tag's foot, whichever is lowest.
pub(crate) fn content_bottom(text_size: f32) -> f32 {
    let object = object_centre_y(text_size) + OBJECT_REACH;
    let watch = BAND_TOP + BAND_HEIGHT;
    let words = words_foot(text_size);
    object.max(watch).max(words)
}

/// The white plate's height at `text_size`: the Atlas 93, or the bands' content
/// with its 7-unit pad below when larger text outgrows the plate (AX-02).
pub(crate) fn window_height(text_size: f32) -> f32 {
    WINDOW_HEIGHT.max(content_bottom(text_size) + WINDOW_PAD)
}

/// The expanded plate's height at `text_size`: the 96-unit Atlas plate, or the
/// grown white plate above its 3 px dotted shadow when larger text outgrows it
/// (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    PLATE_HEIGHT.max(window_height(text_size) + SHADOW)
}

/// The white plate's rectangle on a `width × height` plate: the whole plate
/// less the 3 px dotted shadow band at its right and foot, growing only in
/// height as the plate grows.
pub(crate) fn window_rect(width: f32, height: f32) -> (f32, f32, f32, f32) {
    (0., 0., width - SHADOW, height - SHADOW)
}

/// The vertical rule's height at `text_size`: the Atlas 68, reaching to one
/// unit above the window's foot as the window grows (AX-02).
pub(crate) fn divider_height(text_size: f32) -> f32 {
    DIVIDER_HEIGHT.max(window_height(text_size) - DIVIDER_TOP - 1.)
}

/// The two arrows' apexes on a `window_width`-wide window: the up arrow at
/// `(w − 10, 29)` and the down one at `(w − 10, 83)`, each with whether it
/// points up.
pub(crate) fn arrow_apexes(window_width: f32) -> [(f32, f32, bool); 2] {
    let x = window_width - ARROW_RIGHT_PAD;
    [(x, ARROW_UP_Y, true), (x, ARROW_DOWN_Y, false)]
}

/// The title's pixel support: whether the model's own project is in the pixel
/// table, in its own case (the branch hands `pix` `project`, never `prj`), so
/// the run draws as pixels.
pub(crate) fn project_bitmap_supports(project: &str) -> bool {
    pix_supported(project)
}

/// The pixel advance of `project` at `text_size`, when the run is in the table;
/// `None` when it needs native shaping (AX-02).
pub(crate) fn project_bitmap_advance(project: &str, text_size: f32) -> Option<f32> {
    if !project_bitmap_supports(project) {
        return None;
    }
    let face = project_face(text_size);
    Some(pix_advance(project, face))
}

/// The bitmap title's box: centred on the window's centre at x = 162 exactly as
/// the Atlas `center` flag centres it (`x = w / 2 − floor((advance − w) / 2)`),
/// sized to the drawn ink and one seven-row title line tall.
pub(crate) fn project_box(project: &str, text_size: f32) -> (f32, f32, f32, f32) {
    let face = project_face(text_size);
    let advance = pix_advance(project, face);
    let left = TITLE_CENTRE - ((advance - face.w) / 2.).floor();
    (left, TITLE_TOP, pix_ink_width(project, face), 7. * face.h)
}

/// The native title fallback's box: the 146-unit title clearing, on the Atlas
/// title top and the title's grown height.
pub(crate) fn project_fallback_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        TEXT_LEAD,
        TITLE_TOP,
        CLEAR_WIDTH,
        title_row_height(text_size),
    )
}

/// The watch hand's angle at `elapsed` seconds:
/// `floor(t · 4) · TAU / 12`, so the hand visits twelve positions at four
/// steps a second and rests at angle zero.
pub(crate) fn hand_angle(elapsed: f64) -> f32 {
    let step = (HAND_RATE * elapsed).floor() as u32 % HAND_POSITIONS;
    step as f32 * std::f32::consts::TAU / HAND_POSITIONS as f32
}

/// The folded tab's growth past its 32 px Atlas strip: `0` at the standard tab
/// and the bodys' extra height at 200% text (AX-02).
pub(crate) fn tab_growth(height: f32) -> f32 {
    (height - TAB.height).max(0.)
}

/// The title well's height at `height`: the Atlas mini's 20, grown with the tab
/// so the object keeps its top margin and its centre while the strip grows
/// (AX-02).
pub(crate) fn tab_well_height(height: f32) -> f32 {
    TAB_MARK_HEIGHT + tab_growth(height)
}

/// The folded tab's hatch height at `height`: the Atlas mini's 20, grown with
/// the tab (AX-02).
pub(crate) fn tab_hatch_height(height: f32) -> f32 {
    TAB_HATCH_HEIGHT + tab_growth(height)
}

/// The folded tab's clearing height at `height`: the Atlas mini's 23, grown
/// with the tab (AX-02).
pub(crate) fn tab_inner_height(height: f32) -> f32 {
    TAB_CLEAR_HEIGHT + tab_growth(height)
}

/// The folded tab's line column for a `width`-wide tab: returns `(x, width)` in
/// tab pixels, from the 4 px gap after the 23 px title well to the trailing
/// inset and the 3 px dotted shadow band.
pub(crate) fn tab_column_box(width: f32) -> (f32, f32) {
    let right = width - SHADOW - TAB.inset;
    (TAB_TITLE_LEAD, (right - TAB_TITLE_LEAD).max(0.))
}

/// The folded tab's clearing: the title column the shared line stands on, from
/// the column's lead to its trailing end, filling the inner band from `y = 3`
/// down.
pub(crate) fn tab_clear_box(width: f32, height: f32) -> (f32, f32, f32, f32) {
    let (left, column) = tab_column_box(width);
    (left, TAB_CLEAR_TOP, column, tab_inner_height(height))
}

/// The folded tab's title well box: the 23 px mark at the leading 4 px inset,
/// keeping its Atlas 3 px top margin and growing downward with the measured
/// height (AX-02).
pub(crate) fn tab_mark_box(height: f32) -> (f32, f32, f32, f32) {
    (TAB.inset, TAB_MARK_TOP, TAB.mark, tab_well_height(height))
}

/// The mini object's centre in the title well's own coordinates at `height`:
/// the well's own centre across and down — `(11.5, 10)` on the 32 px strip,
/// which is the Atlas mini's `computer(4, 3, .84, true)` centre at window
/// `(14.08, 13.08)` about the well at `(3, 3)`.
pub(crate) fn tab_object_centre(height: f32) -> (f32, f32) {
    (TAB.mark / 2., tab_well_height(height) / 2.)
}

/// When this process first drew a One Bit plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The watch hand's clock in seconds: zero where the plate may not animate
/// (ID-05, MT-02) or on the folded tab, which draws no watch, and the elapsed
/// seconds otherwise.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// Where one plate's sheet stands, in the plate's own pixels: the canvas origin
/// and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The canvas origin across the plate.
    pub(crate) x: f32,
    /// The canvas origin down the plate.
    pub(crate) y: f32,
    /// One sheet unit across, in logical pixels.
    pub(crate) ux: f32,
    /// One sheet unit down, in logical pixels.
    pub(crate) uy: f32,
}

impl Frame {
    /// The expanded plate's frame: the plate's own 327 × 96 sheet at one unit
    /// per plate pixel, with the plate's dynamic height when it has grown for
    /// larger text (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: 1.,
            uy: 1.,
        }
    }

    /// The folded tab's frame: the tab's own pixels at one unit per pixel.
    pub(crate) fn tab(_metrics: Metrics) -> Self {
        Self {
            x: 0.,
            y: 0.,
            ux: 1.,
            uy: 1.,
        }
    }

    /// This frame moved to the canvas origin `(ox, oy)`.
    pub(crate) fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            ..self
        }
    }

    /// A point of the sheet's canvas in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.ux, self.y + y * self.uy)
    }
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px border
/// (D3.36).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 23 px title well at the leading inset,
/// keeping its Atlas 3 px top margin and growing with the measured height, on
/// the physical left in every locale (D3.36).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + TAB_MARK_TOP,
        metrics.mark,
        tab_well_height(rect.height()),
    )
}

/// The hero reading the production painter hands the plate: the dyed white
/// plate's mapped paper, after the shared contrast pass.
#[cfg(test)]
pub(crate) fn reading_of(
    dye: u8,
    mode: spaceport_settings::ColorMode,
    tint: spaceport_settings::Tint,
    theme: &spaceport_settings::Theme,
) -> Reading {
    let field = Field::Pale;
    let stocked = Wash::of(dye, mode, field, tint, theme.primary())
        .map(|wash| stock(wash, mode, hue(tint, theme)));
    Reading::of(stocked, field, theme)
}
