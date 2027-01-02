// ABOUTME: Green Desk's art (Atlas vintageArt i = 12, treatment 48): the 361 × 108 Atari ST GEM file window, its hatching, gadgets, stippled track, desktop object and drive light.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the desktop-object bank, the pixel faces, the layout and the folded tab.

//! Treatment 48, Green Desk (PRD §73, issue #2077): a 361 × 108 px plate with
//! square corners (Atlas `.badge.retro { border-radius: 0; overflow: hidden }`),
//! one of the vintage studies the Atlas draws in its own canvas at the plate's
//! own size (`vintageArt`, `vintage[12] = ['Green Desk', 'Atari ST GEM', …,
//! 361, 108]`, `k = treatment − 1 = 47`, so `i = k − 35 = 12`). The treatment's
//! `k` is 47 and its CSS class is `t47`; the page carries no `.retro.t47` rule,
//! so the plate takes `.badge.retro` alone (and `.retro.mini` when folded). The
//! Atlas branch and PRD §73 are the design's source of truth.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **desktop dye** `rect(0, 0, W, H, '#00945c')`, which shows as the 9 px
//!   right and 8 px foot band the file window leaves;
//! - the **white file window** `rect(0, 0, w, h, L)` in `L = #ffffff` with
//!   `w = W − 9 = 352` and `h = H − 8 = 100`, and its **2 px black edge**
//!   `edge(0, 0, w, h, Z, 2)`;
//! - the **title hatch** `hatch(2, 3, w − 4, 21, Z)`: one 1 px row every 2 px
//!   across the window's head, from after `y = 3` down to the rule;
//! - the **title clearing** `rect(w / 2 − 78, 3, 156, 21, L)`: the pale box the
//!   centred title stands in, 156 units wide about the window's centre at
//!   x = 176;
//! - the **centred title** `pix(project, w / 2, 6, 2, Z, 2, 0, true)`: the
//!   model's own project in its own case at 2 × 2 pixel cells in the dark `Z`,
//!   centred on x = w / 2 with the Atlas's `center` flag;
//! - the **two square gadgets** `for (x of [1, w − 22]) { rect(x, 2, 21, 22,
//!   L); edge(x, 2, 21, 22, Z, 1); edge(x + 5, 7, 11, 11, Z, 2) }`: at x = 1 and
//!   x = 330, each a pale 21 × 22 square with a 1 px dark edge and an 11 × 11
//!   inner edge 2 px thick at (x + 5, 7);
//! - the **rule** `rect(0, 24, w, 2, Z)` across the window under the head;
//! - the **divider** `rect(w − 21, 25, 2, h − 25, K)` at x = 331 in the dark `K`,
//!   and the **stippled scroll track** `stip(w − 19, 26, 17, h − 27, Z)` at
//!   (333, 26) — every other 1 px dot of a 17 × 73 field — with its **pale
//!   thumb** `rect(w − 19, 40, 17, 25, L)` and 1 px edge;
//! - the **desktop object** `diskette(41, 61, 2.25)`: the Atlas `desktopIcon`
//!   bank `B = 1` (`kind = (1 + C) % 4`, `who = F`) at 2.25× — **C** selects
//!   the class (`0` the computer, `1` the diskette, `2` the program, `3` the
//!   pale square with the palm) and **F** the object within it;
//! - the **oversized host** `pix(host, 83, 41, 4, K, 4, 1)`: the host in its
//!   own case (the branch is handed `host`, never `upper`) at 4 px rows and 4
//!   px columns with a 1 px heavy weight (25 px a character, 28 px tall);
//! - the **`DISK ` line** `pix('DISK ' + code, 85, 78, 2, K)`: the static
//!   `DISK ` label and the session ordinal at 2 × 2 pixel cells with no heavy
//!   weight;
//! - the **drive light** `rect(28 + floor(t · 6) % 5 · 5, 89, 6, 3, K)`, painted
//!   last, on the window's foot under the object.
//!
//! **F** (`styleOf`) selects the desktop object inside the class **C**
//! (`cutOf`) chooses; **D** places nothing, because the branch draws nothing
//! from the Atlas Park-Miller stream it seeds; **E** is not read either, since
//! the bank is addressed through `F` and `C` directly. The Atlas's `id` is the
//! session's form `F`.
//!
//! Motion: only the drive light moves, and only on the expanded plate. It steps
//! six times a second (`floor(6t) mod 5`), visiting five positions — `x = 28,
//! 33, 38, 43, 48` — and never leaves its 6 × 3 box on the window's foot. The
//! rest frame `t = 0` is `x = 28`, the static light a plate that may not
//! animate (ID-05, MT-02) still draws; the folded tab draws no light and never
//! reads a clock. No other shape moves.
//!
//! The folded tab follows the Atlas's 172 × 32 mini strip: the white window
//! `rect(0, 0, 172, 32, L)` over the desktop dye, the hatch `hatch(2, 3,
//! 168, 26, Z)`, the clearing `rect(22, 3, 128, 26, L)` between the gadgets,
//! the centred pixel key `pix(key, 86, 9, 2, Z, 1, 1, true)` and the left
//! title square `rect(3, 4, 17, 24, L)` with the object at `diskette(11, 16,
//! 0.8)`. PRD §73 asks to insert the object at 0.8× in the left title square,
//! centre the pixel key between the gadgets and retain the black edges at
//! device scale. The app's folded tab is the shared 148 × 32 geometry
//! (112..240 wide), whose mark box always leads on the physical left (D3.36,
//! LY-01), so the study is mapped like Ready's and Border Load's: the white
//! window paper fills the tab over the desktop dye, the Atlas mini's hatch
//! rows paint across it at the strip's own 1 px cells, the 26 px mark box at
//! the 8 px inset carries the same object centred at 0.8×, the Atlas mini's
//! clearing becomes the measured title column so the shared line always stands
//! on pale paper, and the Atlas mini's right-hand gadget is anchored at the
//! trailing inset. The shared line (initials, host, ordinal and code) is
//! painted in the configured mono face, left-aligned in the title column, as
//! Ready and Border Load draw theirs. A pane that squeezes the tab below its
//! 148 px preferred width trims the trailing gadget first: the line takes the
//! whole title column and the gadget is not drawn, so the badge never hides a
//! control. The tab keeps square corners (`.badge.retro`).
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 12`, which is in
//! both special lists:
//!
//! - **Full colour**: `#ffffff` (`L`) is dyed white `mix(dye, white, .83)`, and
//!   every other colour is mixed `strength > 38 ? .84 : .42` (below `i >= 20`,
//!   so `.42` for a flat colour) toward the tone body `v < .5 ? mix(black, dye,
//!   2v) : mix(dye, white, 2v − 1)` where `v = (.28R + .55G + .17B) / 255` and
//!   `strength = max − min`. The desktop green `#00945c` (tone 0.381, strength
//!   148) and the dark ink `K = #101010` (strength 0) both take the `.42`
//!   share, the pure black `Z = #000000` stays black, and the object's pale
//!   parts take the same dyed white as the paper it sits on;
//! - **Mono** and **Tinted**: the Atlas maps each fixed colour's tonal value
//!   through its pivot ramp; this module uses the shared VS-06 ramps
//!   ([`greendesk::inks::mode_stop`](inks::mode_stop)) for every stop, so a
//!   monochrome plate carries no hue and a tinted one stays on its hue.
//!
//! The plate is a pale study: [`Field::Pale`](super::palette::Field::Pale) on
//! the dyed white file window, whose mapped luminance is 0.726 to 0.854 over
//! all twenty dyes in Full colour and white in Mono and Tinted, so it is light
//! in every mode and tint. [`stock`] makes that paper the wash's own ground, so
//! [`Reading`](super::palette::Reading) applies AX-02's backdrop-first floors
//! to the surface every word stands on, and the words hold their inks over it
//! ([`inks::title_ink`], [`inks::word_ink`]). The desktop dye is decoration
//! mapped through the branch ([`inks::paint_ink`]); the black `Z` resolves to
//! black in every mode, so the hatch, the edges, the rule, the stipple and the
//! title clear the paper with no hold of their own. The folded tab's shared
//! line takes the shared role inks held over the paper ([`inks::line_ink`]).
//!
//! Recorded deviations from the Atlas canvas, all for review:
//!
//! - **Field and contrast floors.** The Atlas paints the desktop dye as the
//!   plate's ground and the pale window over it. The app makes the dyed white
//!   window the plate's ground, because that is the surface every word is
//!   painted on, and holds the desktop dye and the track to the branch's
//!   mapping (decoration) rather than to the reading's ground. The dark ink `K`
//!   — the host, the `DISK ` line, the drive light and the divider — is held
//!   to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the paper, and the
//!   object bank's frame and rail strokes hold to
//!   [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over it. Where the
//!   workspace holds every slot and no dye draws the window (H-06) the words
//!   take the reading's own `text` and `muted` over the theme's plate, as
//!   every treatment's fallback does, and no canvas is painted.
//! - **Shared role inks.** The Atlas sets the title in `Z` and the host and
//!   `DISK ` line in `K`. The app keeps both branch inks — black held over the
//!   paper for the title, the held dark ink for the host and the `DISK ` line —
//!   so every word clears AX-02's contrast floors in every mode, tint and
//!   theme; the folded line takes the shared role map held over the paper.
//! - **Centred columns and fitting.** The Atlas centres the title on `w / 2`
//!   with no maximum, sets the host at x = 83 with none either and the `DISK `
//!   line at x = 85. The app keeps every Atlas lead and centres the title on
//!   the window's centre at x = 176. The title is elided to the 308 units
//!   between the gadgets — the Atlas sets no maximum, and the hatching, the
//!   clearing and the gadget boxes stay decoration — so a long project never
//!   reaches a gadget; the host is elided to the 248 units between its lead at
//!   x = 83 and the divider at x = 331, and the `DISK ` line to the 246 units
//!   between its lead at x = 85 and the same divider. The ordinal is measured
//!   whole and never cut; when larger text scales the pixel cells past that
//!   room the `DISK ` line keeps its lead and draws in the configured mono face
//!   at the body size instead of overrunning the stippled track.
//! - **Model ordinal.** The Atlas prints `'DISK ' + code`, where `code` is the
//!   two-digit zero-padded ordinal (`01`), and the mini prints `key` =
//!   `abbr host #n`. The app prints the static `DISK ` label and the model's
//!   literal `#n` ordinal (`Role::Ordinal`), as Ready prints `TAB ` and `#n`.
//!   The expanded plate prints no `Role::Code`; the folded tab prints the whole
//!   shared line including the code.
//! - **Plate growth (AX-02).** At 200% text the plate grows through
//!   [`plate_height`]: the rule, the clearing, the hatch, the divider, the
//!   stippled track and its thumb follow their own computed tops, the desktop
//!   object stays at its Atlas 2.25× cells and its computed centre, and every x
//!   lead stays the Atlas's own (`1, 2, 22, 28, 41, 83, 85, 98, 330, 331, 333`).
//!   The window and the desktop band grow in height; the words scale their
//!   pixel cells with the body.
//! - **Tab mapping.** The Atlas mini is 172 × 32; the app's tab is the shared
//!   148 × 32 geometry (112..240 wide) whose 26 px mark box leads on the
//!   physical left. The strip, mark box, object, clearing, trailing gadget and
//!   shared line sit exactly at the Atlas mini's coordinates on a 32 px tab,
//!   and the gadget's 21 px are reserved in [`TAB_TRAIL`], ending flush with
//!   the title column's trailing inset, while the tab keeps its preferred
//!   width, so the shared measure step fits the line in the column the painter
//!   actually draws. PRD §73's "trim the middle decoration first" is honored
//!   by [`tab_keeps_gadget`]: a pane that squeezes the tab narrower drops the
//!   gadget and gives the line the whole column rather than hiding the badge.
//!   The mini's pixel key text is the shared mono line.
//! - **Tab growth (AX-02).** The shared measure grows the folded tab taller
//!   than its 32 px Atlas strip when the body line does (`body_height + 2 ·
//!   inset`: 36 px at the 14 px body, 56 px at 200% text). The strip paints
//!   the desktop dye and the window paper over the whole height; the object box
//!   and the trailing gadget centre on the actual height, as Ready's and
//!   Border Load's mark boxes do; the hatch rows run down both 3 px margins and
//!   the clearing spans the height between them, so the shared line — centred
//!   on the tab by the painter — always stands on pale paper. At the 32 px
//!   strip every one of those lands on the Atlas mini's own coordinate.
//! - **Plate outline and shadow.** The Atlas's `.badge.retro` carries
//!   `box-shadow: 0 4px 10px #12131d33` and the branch paints the window's own
//!   2 px black edge; as with the other vintage studies that drop shadow is not
//!   painted, and the plate's outer 1 px outline is the shared `Reading::edge`
//!   through `badge.border_1()` rather than a branch colour. The branch paints
//!   no gradients and no alpha suffixes.
//! - **The Atlas detail stream.** `D` seeds the Atlas's Park-Miller stream but
//!   `i = 12` draws nothing from it; no seeded shape is painted, exactly as for
//!   Ready (`i = 10`) and Border Load (`i = 11`).

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The Atlas pixel face and its blank glyph Green Desk draws its three words
/// in: re-exported here so the study reads the shared table as its own.
pub(crate) use super::pixfont::{
    PixFace, bitmap_unit, pix_advance, pix_ink_width, pix_step, pix_supported, row_height,
    strip_isolates, title_face,
};

/// The painted plate — the desktop dye, the file window, its hatching,
/// gadgets, rule, stippled track, object, drive light and folded strip — lives
/// beside this file in `paint.rs`, the branch's inks in `inks.rs` and its plain
/// geometry in `shapes.rs`, so the model here holds no GPUI type.
mod inks;
mod paint;
mod shapes;

pub(crate) use inks::*;
pub(crate) use paint::body;
pub(crate) use shapes::*;

/// The treatment ID Green Desk draws (PRD §73, issue #2077).
pub(crate) const TREATMENT: u8 = 48;

/// The size every body word is shaped at, against the body's `text_size`: the
/// Atlas draws the title and the `DISK ` line at 2 × 2 pixel cells (7 rows =
/// 14 px) and the host at 4 × 4 cells (28 px), so the body's 14 px line is the
/// basic line and the project is `14 / 14 = 1×`.
pub(crate) const LINE_SIZE: f32 = 14.;
pub(crate) const PROJECT_SIZE: f32 = 14.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 28 px against the 14 px basic line, [`HOST_SCALE`] times
/// the body: `pix(host, 83, 41, 4, K, 4, 1)`.
pub(crate) const HOST_SIZE: f32 = 28.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Green Desk's expanded plate: 361 × 108, square corners
/// (`.badge.retro { border-radius: 0 }`), with the centred title column between
/// the two gadgets and no mark beside the text, because the whole canvas is the
/// plate's own art. The width is fixed, so the narrowest and widest plates are
/// one.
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

/// Green Desk's folded tab: 32 px tall, square corners (`.badge.retro`), with
/// the 26 px object box at the leading 8 px inset, the reserved trailing gadget
/// and the shared line in the title column between the box and the trailing
/// 8 px inset.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 4.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 4.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The plate the vintage art draws in: the canvas is the plate's own size
/// (`vintage[12]` has `[361, 108]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 361.;
pub(crate) const PLATE_HEIGHT: f32 = 108.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The desktop dye band the file window leaves at the plate's right and foot:
/// `w = W − 9` and `h = H − 8`.
pub(crate) const DESK_RIGHT: f32 = 9.;
pub(crate) const DESK_BOTTOM: f32 = 8.;
pub(crate) const WINDOW_WIDTH: f32 = PLATE_WIDTH - DESK_RIGHT;
pub(crate) const WINDOW_HEIGHT: f32 = PLATE_HEIGHT - DESK_BOTTOM;

/// The file window's own 2 px black edge `edge(0, 0, w, h, Z, 2)`.
pub(crate) const WINDOW_EDGE: f32 = 2.;

/// The vertical padding the plate carries below its window: the 8 px desktop
/// band at the foot.
pub(crate) const V_PAD: f32 = DESK_BOTTOM;

/// The Atlas `vintageArt` fixed inks for `i = 12`, before the branch's `enamel`
/// or mode mapping: the desktop dye `#00945c`, the pale paper `L = #ffffff`,
/// the black `Z = #000000` and the dark ink `K = #101010`. The desktop
/// object's own stops — its silver, grey, navy, yellow, ice, leaf and computer
/// colours — come with Workbench's transcription of the shared bank.
pub(crate) const DESK: u32 = 0x0000_945C;
pub(crate) const PAPER: u32 = 0x00FF_FFFF;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;

/// How far the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 12` is
/// below the `i >= 20` `.56` branch), and the `.83` dyed white `i = 12` shares
/// with `i = 0, 2` and `14`.
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_THRESHOLD: u32 = 38;
pub(crate) const WHITE_DYE_SHARE: f32 = 0.83;

/// The title hatch `hatch(2, 3, w − 4, 21, Z)`: its lead, its top and one row
/// every [`HATCH_STEP`] units. Its 21-unit height at the standard plate is
/// [`head_height`]'s.
pub(crate) const HATCH_LEAD: f32 = 2.;
pub(crate) const HATCH_TOP: f32 = 3.;
pub(crate) const HATCH_STEP: f32 = 2.;

/// The title clearing `rect(w / 2 − 78, 3, 156, 21, L)`: half its width, its
/// top and its height at the standard plate.
pub(crate) const TITLE_CLEAR_HALF: f32 = 78.;
pub(crate) const TITLE_CLEAR_TOP: f32 = 3.;
pub(crate) const TITLE_CLEAR_HEIGHT: f32 = 21.;

/// The centred title `pix(project, w / 2, 6, 2, Z, 2, 0, true)`: its top on the
/// standard plate, the 4-unit pad between its foot and the rule (`24 − 20`) and
/// the window's centre it is centred on (`w / 2`).
pub(crate) const TITLE_TOP: f32 = 6.;
pub(crate) const TITLE_PAD_BELOW: f32 = 4.;
pub(crate) const TITLE_CENTRE: f32 = WINDOW_WIDTH / 2.;

/// The two square gadgets `for (x of [1, w − 22]) { rect(x, 2, 21, 22, L);
/// edge(x, 2, 21, 22, Z, 1); edge(x + 5, 7, 11, 11, Z, 2) }`: the left one's
/// lead, the right one's inset from the window's right edge, their top, size
/// and inner edge.
pub(crate) const GADGET_LEFT: f32 = 1.;
pub(crate) const GADGET_RIGHT_PAD: f32 = 22.;
pub(crate) const GADGET_TOP: f32 = 2.;
pub(crate) const GADGET_WIDTH: f32 = 21.;
pub(crate) const GADGET_HEIGHT: f32 = 22.;
pub(crate) const GADGET_INNER_INSET: f32 = 5.;
pub(crate) const GADGET_INNER_TOP: f32 = 7.;
pub(crate) const GADGET_INNER_SIZE: f32 = 11.;
pub(crate) const GADGET_INNER_EDGE: f32 = 2.;

/// The rule `rect(0, 24, w, 2, Z)` under the window's head: its top and its
/// 2-unit height.
pub(crate) const RULE_TOP: f32 = 24.;
pub(crate) const RULE_HEIGHT: f32 = 2.;

/// The divider `rect(w − 21, 25, 2, h − 25, K)` at x = 331: its width and the
/// 1-unit drop below the rule's top (`25 = 24 + 1`) the branch sets.
pub(crate) const DIVIDER_WIDTH: f32 = 2.;
pub(crate) const DIVIDER_DROP: f32 = 1.;

/// The stippled scroll track `stip(w − 19, 26, 17, h − 27, Z)` at x = 333: its
/// width, the 1-unit drop below the divider's top (`26 = 25 + 1`) and the 1 px
/// it keeps clear of the window's foot (`h − 27`).
pub(crate) const TRACK_WIDTH: f32 = 17.;
pub(crate) const TRACK_DROP: f32 = 1.;
pub(crate) const TRACK_FOOT_PAD: f32 = 1.;

/// The pale thumb `rect(w − 19, 40, 17, 25, L)` and its 1 px edge: 14 units
/// below the track's top (`40 = 26 + 14`) and 25 units tall.
pub(crate) const THUMB_DROP: f32 = 14.;
pub(crate) const THUMB_HEIGHT: f32 = 25.;

/// The desktop object `diskette(41, 61, 2.25)`: its centre on the standard
/// plate, its 2.25× scale and the 10-unit radius the diskette's boxes keep,
/// which the scale turns into the 22.5-unit half-extent the band is laid out
/// on. The bank's other silhouettes reach past that radius — the palm's and the
/// diskette's 22z boxes reach 11z (24.75 px), the computer's origin sits 10.8z
/// (24.3 px) above the centre and the program clock's crown 12z (27 px) — all
/// still inside the file window at the standard plate, the lowest being the
/// palm's foot at 85.75, well inside the window's 8 px foot pad.
pub(crate) const OBJECT_X: f32 = 41.;
pub(crate) const OBJECT_Y: f32 = 61.;
pub(crate) const OBJECT_SCALE: f32 = 2.25;
pub(crate) const OBJECT_RADIUS: f32 = 10.;
pub(crate) const OBJECT_HALF: f32 = OBJECT_RADIUS * OBJECT_SCALE;

/// The top of the object band at the standard plate: the object's own top
/// (`61 − 22.5 = 38.5`), the 12.5-unit gap below the rule's foot (`38.5 − 26`)
/// and the host's 2.5-unit offset down from it (`41 − 38.5`).
pub(crate) const OBJECT_TOP: f32 = OBJECT_Y - OBJECT_HALF;
pub(crate) const BAND_GAP: f32 = OBJECT_TOP - (RULE_TOP + RULE_HEIGHT);
pub(crate) const HOST_TOP_PAD: f32 = 41. - OBJECT_TOP;

/// The oversized host `pix(host, 83, 41, 4, K, 4, 1)`: its lead, its 39.5-unit
/// offset down from the band's top (`78 − 38.5`), the 9-unit pad between its
/// foot and the `DISK ` line (`78 − 69`) and the 248 units it keeps clear of the
/// divider at x = 331 (`331 − 83`, the Atlas sets no maximum).
pub(crate) const HOST_LEAD: f32 = 83.;
pub(crate) const DISK_TOP_PAD: f32 = 78. - OBJECT_TOP;
pub(crate) const HOST_PAD_BELOW: f32 = 9.;
pub(crate) const HOST_MAX_WIDTH: f32 = DIVIDER_LEFT - HOST_LEAD;

/// The `DISK ` line `pix('DISK ' + code, 85, 78, 2, K)`: its lead and the 246
/// units between it and the divider at x = 331 (`331 − 85`).
pub(crate) const DISK_LEAD: f32 = 85.;
pub(crate) const DISK_MAX_WIDTH: f32 = DIVIDER_LEFT - DISK_LEAD;

/// The divider's lead on the standard plate (`w − 21`).
pub(crate) const DIVIDER_LEFT: f32 = WINDOW_WIDTH - 21.;
/// The stippled track's lead on the standard plate (`w − 19`).
pub(crate) const TRACK_LEFT: f32 = WINDOW_WIDTH - 19.;

/// The drive light `rect(28 + floor(t · 6) % 5 · 5, 89, 6, 3, K)`: its lead and
/// its 11-unit drop below the `DISK ` line's top (`89 − 78`, its foot against
/// the line's own 14 px row), its 6 × 3 box, its 5-unit step, its five
/// positions and its six steps a second.
pub(crate) const LIGHT_LEFT: f32 = 28.;
#[cfg(test)]
pub(crate) const LIGHT_DROP: f32 = 11.;
pub(crate) const LIGHT_WIDTH: f32 = 6.;
pub(crate) const LIGHT_HEIGHT: f32 = 3.;
pub(crate) const LIGHT_STEP: f32 = 5.;
pub(crate) const LIGHT_POSITIONS: u32 = 5;
pub(crate) const LIGHT_RATE: f64 = 6.;

/// The 8-unit pad the window keeps below its lowest word at the standard plate
/// (`100 − 92`), so the window grows with the bands it carries (AX-02).
pub(crate) const WINDOW_PAD: f32 = WINDOW_HEIGHT - 92.;

/// The title column between the two gadgets: the 308 units from x = 22 (the
/// left gadget's right edge) to x = 330 (the right gadget's left edge), centred
/// on the window's centre at x = 176. The lead is the left gadget's 21 px plus
/// its 1 px edge and the trail is the right gadget's 21 px, its 1 px edge and
/// the 9 px desktop band.
pub(crate) const TEXT_LEAD: f32 = GADGET_LEFT + GADGET_WIDTH;
pub(crate) const TITLE_COLUMN: f32 = WINDOW_WIDTH - 2. * TEXT_LEAD;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - TITLE_COLUMN;

/// The Atlas's 172 × 32 rolled-up mini strip and its 128-unit clearing
/// `rect(22, 3, 128, 26, L)` between the gadgets.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
#[cfg(test)]
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;
#[cfg(test)]
pub(crate) const MINI_CLEAR: (f32, f32, f32, f32) = (22., 3., 128., 26.);

/// The mini's hatch `hatch(2, 3, w − 4, 26, Z)`: its rows' 3 px top margin and
/// the 26-unit height they fill on a 32 px strip. A taller tab fills the inner
/// band between the 3 px margins ([`tab_inner_height`]).
pub(crate) const TAB_HATCH_TOP: f32 = 3.;
pub(crate) const TAB_HATCH_HEIGHT: f32 = 26.;

/// The mini's key `pix(key, 86, 9, 2, Z, 1, 1, true)` and its 0.8× object
/// `diskette(11, 16, 0.8)`: the Atlas's condensed pixel key text is mapped to
/// the app's shared line in the configured mono face, so these mini coordinates
/// are recorded for the tests.
#[cfg(test)]
pub(crate) const MINI_KEY: (f32, f32) = (86., 9.);
#[cfg(test)]
pub(crate) const MINI_KEY_FACE: PixFace = PixFace {
    h: 2.,
    w: 1.,
    heavy: 1.,
};
#[cfg(test)]
pub(crate) const MINI_OBJECT: (f32, f32) = (11., 16.);
pub(crate) const MINI_OBJECT_SCALE: f32 = 0.8;

/// The mini's left title square `rect(3, 4, 17, 24, L)`, which the app's 26 px
/// mark box at the 8 px leading inset stands in for: its 3-unit top on the
/// 32 px strip, and the object's local origin inside the box — the Atlas
/// object's centre at `(11, 16)` maps to the box's own centre `(13, 13)`.
#[cfg(test)]
pub(crate) const TAB_MARK_TOP: f32 = 3.;
pub(crate) const TAB_OBJECT: (f32, f32) = (13., 13.);

/// The mini's right gadget `rect(150, 2, 21, 28, L)` and its edges: its 2-unit
/// top and 28-unit height on the 32 px strip, its 21-unit width, and its
/// inner edge `edge(x + 5, 10, 11, 11, Z, 2)` — an absolute `y = 10` in the
/// branch (7 on the expanded plate), which is [`TAB_GADGET_INNER_DROP`] below
/// the gadget's own top. A taller tab centres the gadget and carries its inner
/// edge with it.
pub(crate) const TAB_GADGET_TOP: f32 = 2.;
pub(crate) const TAB_GADGET_HEIGHT: f32 = 28.;
pub(crate) const TAB_GADGET_INNER_TOP: f32 = 10.;
pub(crate) const TAB_GADGET_INNER_DROP: f32 = TAB_GADGET_INNER_TOP - TAB_GADGET_TOP;

/// The folded tab's title column starts after the 26 px object box and the 4 px
/// mark gap at x = 38; the trailing gadget takes the column's last 21 px and
/// the shared line takes the rest.
pub(crate) const TAB_TITLE_LEAD: f32 = TAB.inset + TAB.mark + TAB.mark_gap;
pub(crate) const TAB_TRAIL: f32 = GADGET_WIDTH;

/// The title line's shaped size: `14 / 14` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The oversized host's shaped size: `28 / 14` times the body, the Atlas's
/// double-height host.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The host's pixel face (`h = 2 · unit, w = 2 · unit, heavy = unit / 2`): the
/// branch's `pix(host, 83, 41, 4, K, 4, 1)` sets 4 px rows and 4 px columns with
/// a 1 px heavy weight, where Ready's and Border Load's hosts set 3 px columns.
pub(crate) fn host_face(text_size: f32) -> PixFace {
    let unit = bitmap_unit(text_size);
    PixFace {
        h: 2. * unit,
        w: 2. * unit,
        heavy: (unit / 2.).floor(),
    }
}

/// The drawn height of the body words at `text_size`: the shaped size or one
/// whole seven-row pixel line, whichever is taller (AX-02).
pub(crate) fn body_row_height(text_size: f32) -> f32 {
    text_size.max(row_height(text_size))
}

/// The drawn height of the title at `text_size`.
pub(crate) fn title_row_height(text_size: f32) -> f32 {
    project_size(text_size).max(row_height(text_size))
}

/// The drawn height of the host at `text_size`.
pub(crate) fn host_row_height(text_size: f32) -> f32 {
    host_size(text_size).max(2. * row_height(text_size))
}

/// The rule's top at `text_size`: the Atlas 24, or the title's foot plus its
/// 4 px pad below when larger text pushes the rule down (AX-02).
pub(crate) fn rule_top(text_size: f32) -> f32 {
    RULE_TOP.max(TITLE_TOP + title_row_height(text_size) + TITLE_PAD_BELOW)
}

/// The title clearing's and hatch's height at `text_size`: the Atlas 21, or the
/// head's height down to the rule when the title outgrows it (AX-02).
pub(crate) fn head_height(text_size: f32) -> f32 {
    TITLE_CLEAR_HEIGHT.max(rule_top(text_size) - TITLE_CLEAR_TOP)
}

/// The object band's top at `text_size`: the Atlas 38.5, or the rule's foot
/// plus the 12.5-unit band gap when larger text pushes the band down (AX-02).
pub(crate) fn band_top(text_size: f32) -> f32 {
    OBJECT_TOP.max(rule_top(text_size) + RULE_HEIGHT + BAND_GAP)
}

/// The desktop object's centre at `text_size`: the band's top plus its 22.5-unit
/// half-extent (`61` at the standard plate). The object keeps its Atlas 2.25×
/// cells at every text size.
pub(crate) fn object_centre_y(text_size: f32) -> f32 {
    band_top(text_size) + OBJECT_HALF
}

/// The host's top at `text_size`: the band's top plus the Atlas 2.5-unit offset
/// (`41` at the standard plate).
pub(crate) fn host_top(text_size: f32) -> f32 {
    band_top(text_size) + HOST_TOP_PAD
}

/// The `DISK ` line's top at `text_size`: the Atlas 78, or the host's foot plus
/// its 9 px pad when the host outgrows its band (AX-02).
pub(crate) fn disk_top(text_size: f32) -> f32 {
    (band_top(text_size) + DISK_TOP_PAD)
        .max(host_top(text_size) + host_row_height(text_size) + HOST_PAD_BELOW)
}

/// The drive light's top at `text_size`: the 3-unit light sat on the `DISK `
/// line's foot (`89` at the standard plate).
pub(crate) fn light_top(text_size: f32) -> f32 {
    disk_top(text_size) + body_row_height(text_size) - LIGHT_HEIGHT
}

/// The lowest ink the bands reach at `text_size`: the object band's foot at its
/// 10-unit radius, the host's foot, the `DISK ` line's foot or the drive
/// light's foot, whichever is lowest. (The palm's 11z square reaches 2.25 px
/// lower and still clears the window's 8 px foot pad.)
pub(crate) fn content_bottom(text_size: f32) -> f32 {
    let object = object_centre_y(text_size) + OBJECT_HALF;
    let host = host_top(text_size) + host_row_height(text_size);
    let disk = disk_top(text_size) + body_row_height(text_size);
    let light = light_top(text_size) + LIGHT_HEIGHT;
    object.max(host).max(disk).max(light)
}

/// The file window's height at `text_size`: the Atlas 100, or the bands'
/// content with its 8 px pad below when larger text outgrows the window
/// (AX-02).
pub(crate) fn window_height(text_size: f32) -> f32 {
    WINDOW_HEIGHT.max(content_bottom(text_size) + WINDOW_PAD)
}

/// The expanded plate's height at `text_size`: the 108-unit Atlas plate, or the
/// grown window above its 8 px desktop band when larger text outgrows it
/// (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    PLATE_HEIGHT.max(window_height(text_size) + DESK_BOTTOM)
}

/// The divider's top at `text_size`: the branch's 1-unit drop below the rule's
/// top (`25` at the standard plate).
pub(crate) fn divider_top(text_size: f32) -> f32 {
    rule_top(text_size) + DIVIDER_DROP
}

/// The stippled track's top at `text_size`: the branch's 1-unit drop below the
/// divider's top (`26` at the standard plate).
pub(crate) fn track_top(text_size: f32) -> f32 {
    divider_top(text_size) + TRACK_DROP
}

/// The stippled track's height at `text_size`: from its top down to 1 px inside
/// the window's foot (`73` at the standard plate), so the track follows the
/// window as it grows.
pub(crate) fn track_height(text_size: f32) -> f32 {
    (window_height(text_size) - track_top(text_size) - TRACK_FOOT_PAD).max(0.)
}

/// The thumb's top at `text_size`: the branch's 14-unit drop below the track's
/// top (`40` at the standard plate).
pub(crate) fn thumb_top(text_size: f32) -> f32 {
    track_top(text_size) + THUMB_DROP
}

/// The file window's rectangle on a `width × height` plate: the whole plate
/// less the 9 px right and 8 px foot desktop band, growing only in height as the
/// plate grows.
pub(crate) fn window_rect(width: f32, height: f32) -> (f32, f32, f32, f32) {
    (0., 0., width - DESK_RIGHT, height - DESK_BOTTOM)
}

/// The title clearing's rectangle `rect(w / 2 − 78, 3, 156, 21)` at `text_size`:
/// 156 units wide about the window's centre, growing in height with the head.
pub(crate) fn clear_rect(text_size: f32) -> (f32, f32, f32, f32) {
    (
        TITLE_CENTRE - TITLE_CLEAR_HALF,
        TITLE_CLEAR_TOP,
        2. * TITLE_CLEAR_HALF,
        head_height(text_size),
    )
}

/// The two gadgets' left edges on a `window_width`-wide file window: the left
/// gadget at x = 1 and the right one 22 units inside the window's right edge
/// (x = 330 on the standard 352-unit window).
pub(crate) fn gadget_lefts(window_width: f32) -> [f32; 2] {
    [GADGET_LEFT, window_width - GADGET_RIGHT_PAD]
}

/// The drive light's lead at `elapsed` seconds: `28 + floor(t · 6) % 5 · 5`, so
/// the light visits `28, 33, 38, 43, 48` six times a second and rests at `28`.
pub(crate) fn light_x(elapsed: f64) -> f32 {
    let step = (LIGHT_RATE * elapsed).floor() as u32 % LIGHT_POSITIONS;
    LIGHT_LEFT + step as f32 * LIGHT_STEP
}

/// The bitmap title's support: whether the model's own project is in the pixel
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
    let face = title_face(project_size(text_size));
    Some(pix_advance(project, face))
}

/// The bitmap title's box: centred on the window's centre at x = 176 exactly as
/// the Atlas `center` flag centres it (`x = w / 2 − floor((advance − w) / 2)`),
/// sized to the drawn ink and one seven-row title line tall.
pub(crate) fn project_box(project: &str, text_size: f32) -> (f32, f32, f32, f32) {
    let face = title_face(project_size(text_size));
    let advance = pix_advance(project, face);
    let left = TITLE_CENTRE - ((advance - face.w) / 2.).floor();
    (left, TITLE_TOP, pix_ink_width(project, face), 7. * face.h)
}

/// The native title fallback's box: the 308-unit title column between the
/// gadgets, on the Atlas title top and the title's grown height.
pub(crate) fn project_fallback_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        TEXT_LEAD,
        TITLE_TOP,
        TITLE_COLUMN,
        title_row_height(text_size),
    )
}

/// Whether the host is in the pixel table, in its own case (the branch hands
/// `pix` `host`, never `upper`).
pub(crate) fn host_bitmap_supports(host: &str) -> bool {
    let stripped = strip_isolates(host);
    !stripped.is_empty() && pix_supported(&stripped)
}

/// The pixel advance of `host` at `text_size`, when it draws as pixels; `None`
/// when the run needs native shaping (AX-02).
pub(crate) fn host_bitmap_advance(host: &str, text_size: f32) -> Option<f32> {
    let stripped = strip_isolates(host);
    if stripped.is_empty() || !pix_supported(&stripped) {
        return None;
    }
    let face = host_face(text_size);
    Some(pix_advance(&stripped, face))
}

/// The bitmap host's box: the Atlas host lead and computed top, sized to the
/// drawn ink and one seven-row host line tall.
pub(crate) fn host_box(host: &str, text_size: f32) -> (f32, f32, f32, f32) {
    let face = host_face(text_size);
    let text = strip_isolates(host);
    (
        HOST_LEAD,
        host_top(text_size),
        pix_ink_width(&text, face),
        7. * face.h,
    )
}

/// The native host fallback's box: the host lead and computed top, the 248-unit
/// room clear of the divider and the host's grown height.
pub(crate) fn host_fallback_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        HOST_LEAD,
        host_top(text_size),
        HOST_MAX_WIDTH,
        host_row_height(text_size),
    )
}

/// The Atlas `'DISK ' + code` line the app prints: the static `DISK ` label and
/// the model's literal `#n` ordinal.
pub(crate) fn disk_line_string(ordinal: &str) -> String {
    format!("DISK {ordinal}")
}

/// Whether the `DISK ` line and its ordinal are in the pixel table.
pub(crate) fn disk_line_bitmap_supports(ordinal: &str) -> bool {
    pix_supported(&disk_line_string(ordinal))
}

/// The bitmap `DISK ` line's box: the Atlas lead and computed top, the static
/// label's five-character advance plus the ordinal's ink width, and one
/// seven-row body line tall.
pub(crate) fn disk_line_box(ordinal: &str, text_size: f32) -> (f32, f32, f32, f32) {
    let face = title_face(text_size);
    let step = pix_step(face);
    let width = 5. * step + pix_ink_width(ordinal, face);
    (DISK_LEAD, disk_top(text_size), width, 7. * face.h)
}

/// Whether the `DISK ` line draws as pixels inside its 246-unit room: the run
/// is in the table and the scaled pixel cells fit between the Atlas lead at
/// x = 85 and the divider at x = 331. A larger text size whose pixels would
/// overrun the track keeps the lead and falls back to the configured mono face
/// instead.
pub(crate) fn disk_line_bitmap_fits(ordinal: &str, text_size: f32) -> bool {
    disk_line_bitmap_supports(ordinal)
        && disk_line_box(ordinal, text_size).2 <= DISK_MAX_WIDTH + 0.01
}

/// The native `DISK ` fallback's box: the Atlas lead and computed top, the
/// 246-unit room clear of the divider and one grown body line.
pub(crate) fn disk_line_fallback_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        DISK_LEAD,
        disk_top(text_size),
        DISK_MAX_WIDTH,
        body_row_height(text_size),
    )
}

/// Whether the folded tab keeps its trailing gadget: the Atlas trims the middle
/// decoration first, so the gadget is kept while the tab keeps its preferred
/// 148 px width and dropped when the pane squeezes it narrower, where the line
/// takes the whole title column.
pub(crate) fn tab_keeps_gadget(width: f32) -> bool {
    width >= TAB.width
}

/// The folded tab's line column for a `width`-wide tab: returns `(x, width)` in
/// tab pixels, from the 4 px gap after the object box to the 8 px trailing
/// inset, less the trailing gadget's [`TAB_TRAIL`] while the tab keeps it.
pub(crate) fn tab_column_box(width: f32) -> (f32, f32) {
    let trail = if tab_keeps_gadget(width) {
        TAB_TRAIL
    } else {
        0.
    };
    let right = width - TAB.inset - trail;
    (TAB_TITLE_LEAD, (right - TAB_TITLE_LEAD).max(0.))
}

/// The folded tab's inner band at `height`: the strip less the 3 px hatch
/// margin above and below, and never less than the Atlas mini's 26 units, so a
/// 32 px strip keeps the mini's own hatch and clearing and a taller one grows
/// them.
pub(crate) fn tab_inner_height(height: f32) -> f32 {
    (height - 2. * TAB_HATCH_TOP).max(TAB_HATCH_HEIGHT)
}

/// The folded tab's clearing: the title column the shared line stands on, from
/// the column's lead to its trailing inset, filling the inner band from `y = 3`
/// down (26 units on the 32 px strip, 30 on the 36 px one and 50 at 200%).
pub(crate) fn tab_clear_box(width: f32, height: f32) -> (f32, f32, f32, f32) {
    let (left, column) = tab_column_box(width);
    (left, TAB_HATCH_TOP, column, tab_inner_height(height))
}

/// The folded tab's trailing gadget, anchored at the trailing inset and centred
/// on the actual tab height: the Atlas mini's `rect(w − 22, 2, 21, 28, L)` on
/// the 32 px strip, with its 1 px edge and its 11 × 11 inner edge
/// [`TAB_GADGET_INNER_DROP`] below the gadget's top.
pub(crate) fn tab_gadget_box(width: f32, height: f32) -> (f32, f32, f32, f32) {
    (
        width - TAB.inset - GADGET_WIDTH,
        (height - TAB_GADGET_HEIGHT) / 2.,
        GADGET_WIDTH,
        TAB_GADGET_HEIGHT,
    )
}

/// The folded tab's object box: the 26 px mark box at the leading 8 px inset,
/// centred on the actual tab height (`y = 3` on the 32 px strip), on the
/// physical left in every locale (D3.36).
pub(crate) fn tab_mark_box(height: f32) -> (f32, f32, f32, f32) {
    (TAB.inset, (height - TAB.mark) / 2., TAB.mark, TAB.mark)
}

/// When this process first drew a Green Desk plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The drive light's clock in seconds: zero where the plate may not animate
/// (ID-05, MT-02) or on the folded tab, which draws no light, and the elapsed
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
    /// The expanded plate's frame: the plate's own 361 × 108 sheet at one unit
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

/// The art box in the folded tab: the 26 px object box at the tab's leading
/// inset, centred on the tab's actual height as Ready's and Border Load's are,
/// on the physical left in every locale (D3.36).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The hero reading the production painter hands the plate: the pale window's
/// mapped paper, after the shared contrast pass.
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
