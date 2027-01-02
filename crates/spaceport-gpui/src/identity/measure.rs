// ABOUTME: EN-01's measure step: the plate, the mark's box and the list fitted inside them.
// ABOUTME: Subtracts the anchor insets and other surfaces first, applies the ceilings, measures text.

//! Where one identity may stand, and what it may say there (PRD LY-01, VS-02).
//!
//! The corner is anchored at the usable area's physical upper right — in every
//! locale — 12 px in from the top and the right, or 8 px when the usable width
//! is under 406. The chrome, the scrollbar, the resize handles and any occluding
//! control come off that room first: a plate lying across the anchor lifts the
//! badge below it and a strip standing at its right edge pulls it left, so
//! nothing is painted over a surface that holds the corner. Then the plate's own
//! limits: 40% of the pane's height and 12% of its usable area, which the
//! expanded size is held to, and the tab's 148 × 32, grown to 240 and tightened
//! to 112.
//!
//! Everything is logical pixels at the current display and text scale, and the
//! text is fitted by measuring it, never by assuming a glyph width. The tab's
//! initials go first, then its host is elided between grapheme clusters, then it
//! goes entirely; the ordinal the sidebar shows and the code ID-02 allocated are
//! measured whole and never cut, so the digits that identify the pane survive
//! every elision. A zero-sized pane, one whose room other surfaces have taken,
//! and a list that cannot fit in the narrowest plate all give no placement,
//! which is how the corner stays `Absent`.
//!
//! [`place`] is one request at one size: it takes the preference's starting size
//! and folds it to the tab when the expanded plate is over a limit. The ladder
//! that chooses between the rungs, the restore hysteresis and LY-03's yield are
//! [`fit`](super::fit)'s, which asks [`fit`] for one rung at a time and reads
//! [`room`] for the spare width LY-02 restores on. What comes back is the box
//! the art is clipped to, not the art: the mark's material is B2 (#1374).

use unicode_segmentation::UnicodeSegmentation;

mod mask;
mod rooms;
use mask::placed;
pub(crate) use rooms::isolate_overhead;
use rooms::{expanded_project_room, fit_oversized_host, oversized_host};

use super::afterimage;
use super::borderload;
use super::bower;
use super::breakwater;
use super::broadside;
use super::cassette;
use super::confetti;
use super::contactsheet;
use super::cutpaste;
use super::departures;
use super::display::{Density, Display, Metrics, Part, Role, Style};
use super::exlibris;
use super::fairisle;
use super::filer;
use super::flyback;
use super::goldseam;
use super::greendesk;
use super::gridline;
use super::herbarium;
use super::inspector;
use super::interchange;
use super::international;
use super::networkneighbor;
use super::onebit;
use super::orrery;
use super::palace;
use super::patchbay;
use super::pennant;
use super::phaseportrait;
use super::photon;
use super::pinstripe;
use super::primary;
use super::professional;
use super::punchcard;
use super::rasterrush;
use super::ready;
use super::relief;
use super::rosewindow;
use super::silk;
use super::sprite;
use super::state::Commit;
use super::tracker;
use super::truss;
use super::twopass;
use super::waterfall;
use super::waybill;
use super::windowshade;
use super::workbench;
use super::workplace;

/// The inset from the usable area's top and right edges (PRD LY-01).
pub(crate) const INSET: f32 = 12.;

/// The inset on an area narrower than [`NARROW`].
const TIGHT_INSET: f32 = 8.;

/// The usable width below which the insets tighten: 406 px keeps 12 px and
/// 405 px takes 8 px (PRD LY-01).
const NARROW: f32 = 406.;

/// The share of the pane's height a badge may take at most (PRD LY-01).
const HEIGHT_SHARE: f32 = 0.4;

/// The share of the pane's usable area a badge may take at most (PRD LY-01).
const AREA_SHARE: f32 = 0.12;

/// The mark of a cut, as the app cuts every shown title.
const ELLIPSIS: char = spaceport_truncate::ELLIPSIS;

/// A rectangle in logical pixels, held as its four edges so that clearance is
/// an edge that moves and never a width that has to be reconciled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rect {
    /// The lower edge.
    pub(crate) bottom: f32,
    /// The left edge.
    pub(crate) left: f32,
    /// The right edge.
    pub(crate) right: f32,
    /// The upper edge.
    pub(crate) top: f32,
}

impl Rect {
    /// The rectangle at `left` and `top` that is `width` by `height`.
    pub(crate) fn new(left: f32, top: f32, width: f32, height: f32) -> Self {
        Self {
            bottom: top + height,
            left,
            right: left + width,
            top,
        }
    }

    /// The area the rectangle covers.
    pub(crate) fn area(&self) -> f32 {
        self.width() * self.height()
    }

    /// The height between the upper and lower edges.
    pub(crate) fn height(&self) -> f32 {
        self.bottom - self.top
    }

    /// The width between the left and right edges.
    pub(crate) fn width(&self) -> f32 {
        self.right - self.left
    }
}

/// Everything the measure step reads: the room there is, the text it measures
/// with and the size the reader asked for.
pub(crate) struct Inputs<'a> {
    /// The advance of a run of text at a size, in logical pixels, in the face
    /// its role is drawn in: the window's shaped width in production, a test's
    /// own count in a model test.
    pub(crate) advance: &'a dyn Fn(Role, &str, f32) -> f32,
    /// The rectangles other surfaces hold inside the same area: chrome, the
    /// scrollbar, the resize handles and any occluding control.
    pub(crate) obstacles: &'a [Rect],
    /// Whether the interface reads right to left.
    pub(crate) rtl: bool,
    /// The preference's starting size (PRD PF-01), subject to fit.
    pub(crate) start: Density,
    /// The size every part of the list is shaped at.
    pub(crate) text_size: f32,
    /// The pane's usable content bounds: what the window's chrome leaves.
    pub(crate) usable: Rect,
}

/// Where one identity is drawn: the plate, the box the mark is clipped to and
/// the list fitted inside them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Placement {
    /// The display list, already fitted to the plate.
    pub(crate) display: Display,
    /// The mark's box inside the plate, which the art is clipped to.
    pub(crate) mask: Rect,
    /// The plate: what the painter fills, what a pointer hits, and nothing
    /// else. The hit geometry is the plate itself, so no pointer reaches past
    /// what is drawn.
    pub(crate) rect: Rect,
}

/// The text a reader sees from `placement` after elision, normalized the way
/// ID-02 compares labels: the project line above the parts and the visible
/// words joined, whitespace collapsed and lowercased.
pub(crate) fn visible_text(placement: &Placement) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if let Some(project) = &placement.display.project {
        parts.push(project.as_str());
    }
    parts.extend(placement.display.line.iter().map(|part| part.text.as_str()));
    if let Some(stub) = &placement.display.stub {
        parts.push(stub.text.as_str());
    }
    super::label::normalize(&parts.join(" "))
}

/// Where `commit` is drawn in the room `inputs` describes, at the size it
/// starts from and folded to the tab when that size does not fit; `None` where
/// nothing may be drawn at all.
pub(crate) fn place(commit: &Commit, inputs: &Inputs<'_>) -> Option<Placement> {
    if inputs.start == Density::Expanded
        && let Some(placement) = fit(commit, inputs, Density::Expanded)
    {
        return Some(placement);
    }
    fit(commit, inputs, Density::Tab)
}

/// `commit` at exactly `density`, or `None` when that rung does not fit the room
/// `inputs` describes: the ladder in [`fit`](super::fit) asks for one rung at a
/// time. `inputs.start` is not read, because the caller states the rung.
pub(crate) fn fit(commit: &Commit, inputs: &Inputs<'_>, density: Density) -> Option<Placement> {
    let usable = inputs.usable;
    if usable.width() <= 0. || usable.height() <= 0. {
        return None;
    }
    let free = room(usable, inputs.obstacles);
    if free.width() <= 0. || free.height() <= 0. {
        return None;
    }
    match density {
        Density::Expanded => expanded(commit, inputs, free, usable),
        Density::Tab => tab(commit, inputs, free, usable),
    }
}

/// The room a pane leaves the corner: its usable area less the inset LY-01
/// states for its width, and less the ground other surfaces hold. This is what
/// LY-02 measures a rung's spare width against.
pub(crate) fn room(usable: Rect, obstacles: &[Rect]) -> Rect {
    clear(anchor(usable), obstacles)
}

/// The room at the usable area's physical upper right, less the inset LY-01
/// states for its width.
fn anchor(usable: Rect) -> Rect {
    let inset = if usable.width() < NARROW {
        TIGHT_INSET
    } else {
        INSET
    };
    Rect {
        bottom: usable.bottom,
        left: usable.left,
        right: usable.right - inset,
        top: usable.top + inset,
    }
}

/// `rect` with the ground other surfaces hold taken off: a plate lying across
/// its top edge lifts it below, and a strip standing at its right edge narrows
/// it. An obstacle that reaches both edges leaves the larger of the two rooms:
/// a strip across the whole height narrows and a band across the whole width
/// lifts, because the other choice would leave nothing. Every move only shrinks
/// the rect, so the pass settles.
fn clear(rect: Rect, obstacles: &[Rect]) -> Rect {
    let mut free = rect;
    for _ in 0..=obstacles.len() {
        let before = free;
        for obstacle in obstacles {
            if !overlaps(&free, obstacle) {
                continue;
            }
            free = give(free, obstacle);
        }
        if free == before {
            break;
        }
    }
    free
}

/// `rect` with one `obstacle` taken off: lifted below it, narrowed left of it,
/// or — when it crosses both edges, or neither (a control standing inside the
/// room, away from the anchor) — whichever of the two leaves the larger room.
///
/// Both answers end the overlap: the lifted rect starts at the obstacle's lower
/// edge and the narrowed one ends at its left edge. An obstacle across the top
/// edge lifts the anchor even when it stands at the far side, because the
/// plate's width is not known until it has been measured; that can cost a
/// placement, and never paints over a surface that holds the corner.
fn give(rect: Rect, obstacle: &Rect) -> Rect {
    let below = Rect {
        top: rect.top.max(obstacle.bottom),
        ..rect
    };
    let beside = Rect {
        right: rect.right.min(obstacle.left),
        ..rect
    };
    match (crosses_top(&rect, obstacle), crosses_right(&rect, obstacle)) {
        (true, false) => below,
        (false, true) => beside,
        _ if below.area() >= beside.area() => below,
        _ => beside,
    }
}

/// Whether the two rectangles share any area at all.
pub(crate) fn overlaps(left: &Rect, right: &Rect) -> bool {
    left.left < right.right
        && right.left < left.right
        && left.top < right.bottom
        && right.top < left.bottom
}

/// Whether `obstacle` lies across `rect`'s top edge: it starts at or above the
/// edge, reaches into the rect and overlaps it from the side.
fn crosses_top(rect: &Rect, obstacle: &Rect) -> bool {
    obstacle.top <= rect.top
        && rect.top < obstacle.bottom
        && obstacle.left < rect.right
        && rect.left < obstacle.right
}

/// Whether `obstacle` stands across `rect`'s right edge.
fn crosses_right(rect: &Rect, obstacle: &Rect) -> bool {
    obstacle.left <= rect.right
        && rect.right < obstacle.right
        && obstacle.top < rect.bottom
        && rect.top < obstacle.bottom
}

/// Whether the treatment sets its title in the Atlas `pix` face: Ready, Border
/// Load, Green Desk and One Bit draw the run as pixel cells where the table
/// carries it, so the measure step fits whole cells too.
fn sets_pix_title(style: Style) -> bool {
    matches!(
        style,
        Style::Ready | Style::BorderLoad | Style::GreenDesk | Style::OneBit
    )
}

/// Whether the treatment sets its oversized host in the Atlas `pix` face too:
/// Ready, Border Load and Green Desk draw the host as pixel cells; One Bit sets
/// only its title there and its host in the configured mono face.
fn sets_pix_host(style: Style) -> bool {
    matches!(style, Style::Ready | Style::BorderLoad | Style::GreenDesk)
}

/// The pixel advance of the title `text` at `at` in the treatment's title
/// face; `None` when the run keeps the shared shaped advance.
fn pix_title_advance(style: Style, text: &str, at: f32) -> Option<f32> {
    match style {
        Style::Ready => ready::title_project_advance(text, at),
        Style::BorderLoad => borderload::project_bitmap_advance(text, at),
        Style::GreenDesk => greendesk::project_bitmap_advance(text, at),
        Style::OneBit => onebit::project_bitmap_advance(text, at),
        _ => None,
    }
}

/// The pixel advance of the host `text` at `at` in the treatment's host face;
/// `None` when the run keeps the shared shaped advance.
fn pix_host_advance(style: Style, text: &str, at: f32) -> Option<f32> {
    match style {
        Style::Ready => ready::host_bitmap_advance(text, at),
        Style::BorderLoad => borderload::host_bitmap_advance(text, at),
        Style::GreenDesk => greendesk::host_bitmap_advance(text, at),
        _ => None,
    }
}

/// The host's shaped size against the body's basic line, for the treatments
/// that set their host in the Atlas `pix` face.
fn pix_host_scale(style: Style) -> f32 {
    match style {
        Style::Ready => ready::HOST_SCALE,
        Style::BorderLoad => borderload::HOST_SCALE,
        Style::GreenDesk => greendesk::HOST_SCALE,
        _ => 1.,
    }
}

/// The expanded plate at the anchor: Callsign's 283 × 78 with the project line
/// elided to the column its 49 px mark leaves, Waybill's 376 × 103 ticket whose
/// stub takes 88 px from the right, Orrery's 381 × 118 dark sky whose art zone
/// takes 143 px from the left, Sprite's 368 × 103 stepped chassis with its
/// 100 px art zone on the left, Silk's 405 × 118 frosted plate whose ribbon
/// leaves 22 px ahead of its title, Pennant's 340 × 89 notched plate,
/// Punchcard's 380 × 104 card whose host-code cell leaves 121 px, Relief's
/// 400 × 116 dark plate, Departures' 379 × 92 board whose arrow and lamps
/// leave 131.65 px, Waterfall's 372 × 112 spectrum plate whose meter marks
/// leave 115.52 px, Ex Libris's 344 × 100 bookplate whose 30% lead and
/// hairline-frame margin leave 233.56 px, Gridline's 367 × 92 racing plate
/// whose 35% lead and 12 px trailing margin leave 226.55 px or Truss's
/// 383 × 116 exploded axonometric whose 38% lead and 12 px trailing margin
/// leave 225.46 px, Rose Window's 370 × 111 stained-glass plate whose 33% lead
/// and 12 px trailing margin leave 235.9 px, Cassette's 386 × 114 tape plate
/// whose 5% lead and 154.4 px window strip leave 212.3 px, Broadside's 390 ×
/// 108 plate whose 243 px caption lead and 12 px trailing margin leave 135 px
/// for the caption and whose 219 px title-box maximum is the line's room,
/// Confetti's 366 × 105 Memphis plate whose 219 px centred text column at
/// x = 178 leaves 68.5 px lead and 78.5 px trail, Afterimage's 379 × 108 op-art
/// plate whose 190 px centred text column at x = 132 leaves 37 px lead and
/// 152 px trail, with the 188 px host line above the 190 px project and
/// ordinal line, Interchange's 399 × 101
/// wayfinding plate whose 85 px lead and 86 px ordinal box leave 228 px,
/// Flyback's 370 × 116 chronograph plate whose 128 px text lead and 32 px
/// trailing margin leave 210 px, Phase Portrait's 386 × 108 oscilloscope
/// plate whose 144 px text lead and 34 px trailing margin leave 208 px,
/// Herbarium's 374 × 114 botanical plate whose 18 px text lead and 163 px
/// trailing margin leave 193 px, Breakwater's 392 × 116 woodblock plate whose
/// 17 px text lead and 161 px trailing margin leave the Atlas title's 214 px
/// column, Bower's 393 × 116 Arts and Crafts plate whose 84 px lead and 84 px
/// trailing margin leave 225 px, the project elided to the Atlas name maximum
/// of 208, or Fair Isle's 374 × 108 knitted plate whose 16 px text lead and
/// 170 px trailing margin leave the Atlas title's 188 px column
/// (PRD §26–§55, LY-01).
/// Fit the expanded project row into `project_room`: Sprite measures titles in
/// whole bitmap cells where it can (falling back to the shaped advance),
/// Departures sets the project in fixed cells (PRD §34), and every other style
/// elides with the shared advance. An empty fit clears the row.
fn fit_project(display: &mut Display, style: Style, project_room: f32, inputs: &Inputs<'_>) {
    let Some(project) = &display.project else {
        return;
    };
    let project_size = style.project_size(inputs.text_size);
    let fitted = if style == Style::Sprite {
        // A Sprite title the bitmap font carries is measured in whole
        // glyph cells; one it cannot carry falls back to the shaped width
        // the rest of the app measures.
        let sprite_advance = |role: Role, text: &str, at: f32| -> f32 {
            if role == Role::Project
                && let Some(width) = sprite::bitmap_width(text, at)
            {
                return width;
            }
            (inputs.advance)(role, text, at)
        };
        let sprite_inputs = Inputs {
            advance: &sprite_advance,
            obstacles: inputs.obstacles,
            rtl: inputs.rtl,
            start: inputs.start,
            text_size: inputs.text_size,
            usable: inputs.usable,
        };
        elide(
            project,
            project_room,
            &sprite_inputs,
            Role::Project,
            project_size,
        )
    } else if style == Style::Departures {
        // Departures sets the project in fixed cells, one per uppercased
        // character, so the room it takes is the cells it fills rather than
        // the shaped width the project face gives (PRD §34).
        let flap_advance = |role: Role, text: &str, at: f32| -> f32 {
            if role == Role::Project {
                return departures::project_width(text);
            }
            (inputs.advance)(role, text, at)
        };
        let flap_inputs = Inputs {
            advance: &flap_advance,
            obstacles: inputs.obstacles,
            rtl: inputs.rtl,
            start: inputs.start,
            text_size: inputs.text_size,
            usable: inputs.usable,
        };
        elide(
            project,
            project_room,
            &flap_inputs,
            Role::Project,
            project_size,
        )
    } else if sets_pix_title(style) {
        // Ready, Border Load and Green Desk set the title in their Atlas pixel
        // face where the run is in the glyph table; the run's advance is then
        // whole pixel cells, as Sprite measures its bitmap project.
        let pixel_advance = |role: Role, text: &str, at: f32| -> f32 {
            if role == Role::Project
                && let Some(width) = pix_title_advance(style, text, at)
            {
                return width;
            }
            (inputs.advance)(role, text, at)
        };
        let pixel_inputs = Inputs {
            advance: &pixel_advance,
            obstacles: inputs.obstacles,
            rtl: inputs.rtl,
            start: inputs.start,
            text_size: inputs.text_size,
            usable: inputs.usable,
        };
        elide(
            project,
            project_room,
            &pixel_inputs,
            Role::Project,
            project_size,
        )
    } else {
        elide(project, project_room, inputs, Role::Project, project_size)
    };
    display.project = Some(fitted).filter(|line| !line.is_empty());
}

fn expanded(commit: &Commit, inputs: &Inputs<'_>, free: Rect, usable: Rect) -> Option<Placement> {
    let style = Style::of(commit.art.treatment);
    let mut metrics = style.metrics(Density::Expanded);
    metrics.height = expanded_height(style, inputs.text_size);
    if metrics.width > free.width() || metrics.height > free.height() {
        return None;
    }
    if !within_ceilings(metrics, metrics.width, usable) {
        return None;
    }
    let mut display = Display::of(commit, Density::Expanded, inputs.rtl);
    let room = metrics.width - style.lead() - style.trail();
    let project_room = expanded_project_room(style, metrics, &display, room, inputs)?;
    // Waybill's stub carries the authoritative tab number, so it is measured at
    // the size it is painted at: an ordinal that cannot fit the stub refuses
    // the expanded rung and lets the caller fold to the tab.
    if let Some(stub) = &display.stub {
        let ordinal = (inputs.advance)(
            stub.role,
            &stub.shaped(),
            style.project_size(inputs.text_size),
        );
        if ordinal > style.stub() - waybill::STUB_PADDING {
            return None;
        }
    }
    fit_project(&mut display, style, project_room, inputs);
    // Broadside draws its oversized host in the tilted 244-unit title box,
    // whose Atlas maximum width is 219 units, rather than in the caption column
    // the project and the code share: the line (host, ordinal and code) is
    // fitted to the title box's room, so the host is elided to the box instead
    // of vanishing inside the 135 px caption room (PRD §43, AX-02).
    let line_room = match style {
        Style::Broadside => broadside::TITLE_MAX_WIDTH,
        _ => room,
    };
    if let Some((size, host_room)) = oversized_host(style, inputs, room) {
        if sets_pix_host(style) {
            // The host draws in the Atlas pixel face where its run is in the
            // table, so the fit measures whole pixel cells too; a native
            // fallback carries the bidi isolate pair the shared list wraps a
            // host in, which only `shaped()` counts.
            let overhead = isolate_overhead(Role::Host, inputs, size);
            let scale = pix_host_scale(style);
            let pixel_advance = |role: Role, text: &str, at: f32| -> f32 {
                if role == Role::Host {
                    if let Some(width) = pix_host_advance(style, text, at / scale) {
                        return width;
                    }
                    let width = (inputs.advance)(role, text, at);
                    let wrapped = text.starts_with('\u{2068}') && text.ends_with('\u{2069}');
                    return if wrapped { width } else { width + overhead };
                }
                (inputs.advance)(role, text, at)
            };
            let pixel_inputs = Inputs {
                advance: &pixel_advance,
                obstacles: inputs.obstacles,
                rtl: inputs.rtl,
                start: inputs.start,
                text_size: inputs.text_size,
                usable: inputs.usable,
            };
            if !fit_oversized_host(&mut display, &pixel_inputs, size, host_room) {
                return None;
            }
        } else if !fit_oversized_host(&mut display, inputs, size, host_room) {
            return None;
        }
    } else if style == Style::CutPaste {
        if !cutpaste::fit_host(&mut display, inputs) {
            return None;
        }
    } else if !fit_line(&mut display.line, line_room, metrics, inputs) {
        return None;
    }
    Some(placed(
        display,
        metrics,
        Rect::new(
            free.right - metrics.width,
            free.top,
            metrics.width,
            metrics.height,
        ),
        inputs.text_size,
    ))
}

/// The folded tab at the anchor: 148 × 32, grown to its measured text up to 240
/// and tightened toward 112, with the silhouette in front of the initials (PRD
/// §26, LY-01).
fn tab(commit: &Commit, inputs: &Inputs<'_>, free: Rect, usable: Rect) -> Option<Placement> {
    let style = Style::of(commit.art.treatment);
    let mut metrics = style.metrics(Density::Tab);
    metrics.height = metrics
        .height
        .max(body_height(inputs.text_size) + 2. * metrics.inset);
    let widest = free.width().min(metrics.widest);
    if widest < metrics.narrowest || free.height() < metrics.height {
        return None;
    }
    let (room, trail) = rooms::tab_room(style, metrics, widest);
    let mut display = Display::of(commit, Density::Tab, inputs.rtl);
    if !fit_line(&mut display.line, room, metrics, inputs) {
        return None;
    }
    let text = line_width(&display.line, metrics, inputs);
    let width = (2. * metrics.inset + metrics.mark + metrics.mark_gap + trail + text)
        .max(metrics.width)
        .min(widest);
    if width < metrics.narrowest || !within_ceilings(metrics, width, usable) {
        return None;
    }
    Some(placed(
        display,
        metrics,
        Rect::new(free.right - width, free.top, width, metrics.height),
        inputs.text_size,
    ))
}

/// The line height the app's body text takes at `text_size`: 20/14 of the
/// interface size, as [`spaceport_settings::FontConfig::line_height`] states.
/// AX-02 remeasures at 200% text scale, and a plate never clips its text.
pub(crate) fn body_height(text_size: f32) -> f32 {
    text_size * 20. / 14.
}

/// The height a plate whose oversized host stands above its project line needs:
/// the host at `host_size`, the project line at the body's own scale and the
/// column's gap, with `style.pad()` above and below, and never less than the
/// plate itself (AX-02). Afterimage, International and Gold Seam grow their
/// 108, 96 and 104 px plates this way.
fn oversized_height(style: Style, host_size: f32, text_size: f32) -> f32 {
    let metrics = style.metrics(Density::Expanded);
    let content = host_size + style.project_size(text_size) + metrics.gap;
    metrics.height.max(content + 2. * style.pad())
}

/// The expanded plate's height at `text_size`: the style's own height or the
/// two-line content grown with the text, whichever is taller. The corner band
/// reads this so a grown plate is still protected (LY-01, AX-02). Punchcard's
/// fixed matrix band sits below its title area and Waterfall's reserved lower
/// strip sits below its spectrum, so a grown card or plate adds that band or
/// strip to the content and title height rather than letting the words cross
/// it. Gridline's racing stripe takes the lower 10/108 of its stretched
/// canvas, so a grown plate grows the title area above the stripe by that
/// share. Interchange sets its host at the Atlas's 41 px against the 14 px mono
/// row, both on 1.0 line boxes, and its route takes a band at the plate's foot
/// below every detour the line and its marker reach, so a grown plate keeps the
/// words above that band. Broadside reserves the tilted title's full-room rise
/// below the
/// head line whenever the text outgrows the sheet's body, so a full-room title
/// never reaches the head band (AX-02). Afterimage measures its 40/14 host and
/// the project/ordinal line, so the plate grows once those outgrow the 108 px
/// sheet. Confetti grows its plate until the scaled 70-unit label face holds
/// its centred column with the tilt's rise (AX-02). Breakwater measures its
/// 31/16 project line and body-size host line with the shared body line height,
/// so it grows once those outgrow the 116 px plate at 200% text. Bower grows
/// its plate until the scaled 287 × 74 inner gold border holds its centred
/// column (AX-02). Gold Seam measures its 53/15 host above the body-size
/// project line the same way, so it grows once those outgrow its 104 px plate.
/// Fair Isle measures its 29/15 project line and body-size host line the same
/// way, so it grows once those outgrow the 108 px plate at 200% text. Palace
/// measures its 47/13 host above the body-size project and ordinal line the
/// same way, so it grows once those outgrow its 117 px plate, as Raster Rush (AX-02).
/// Professional grows its title rail, white document and status rail with the
/// title, host and body lines they carry (AX-02). Inspector measures its 15/13
/// project, 28/13 host and 22/13 ordinal lines so its recess, white host plate
/// and 98 px plate grow with them (AX-02). Ready grows its dark screen, title,
/// pet and host band and READY band with the pixel lines they carry, Border
/// Load its paper, header and loading border, Green Desk its file window,
/// rule, stippled track and desktop band, Filer its warm title bar, white
/// directory and plate band, and One Bit its plate, watch column and dotted
/// shadow band (AX-02).
pub(crate) fn expanded_height(style: Style, text_size: f32) -> f32 {
    let metrics = style.metrics(Density::Expanded);
    if let Some(height) = grown_plate(style, text_size) {
        return height;
    }
    if style == Style::Afterimage {
        return oversized_height(style, afterimage::host_size(text_size), text_size);
    }
    if style == Style::Interchange {
        let band = interchange::ART_BAND;
        let content =
            interchange::host_size(text_size) + style.project_size(text_size) + metrics.gap;
        return if content <= metrics.height - band {
            metrics.height
        } else {
            content + 2. * style.pad() + band
        };
    }
    if style == Style::GoldSeam {
        return oversized_height(style, goldseam::host_size(text_size), text_size);
    }
    if style == Style::Palace {
        return oversized_height(style, palace::host_size(text_size), text_size);
    }
    if style == Style::International {
        return oversized_height(style, international::host_size(text_size), text_size);
    }
    let content = body_height(style.project_size(text_size)) + body_height(text_size) + metrics.gap;
    let standard = content + 2. * style.pad();
    if style == Style::Punchcard {
        let band = punchcard::matrix_height(metrics.width);
        return if content <= metrics.height - band {
            metrics.height
        } else {
            standard + band
        };
    }
    if style == Style::Waterfall {
        let strip = waterfall::strip_height(metrics.width);
        return if content <= metrics.height - strip {
            metrics.height
        } else {
            standard + strip
        };
    }
    if style == Style::Gridline {
        let title = gridline::title_height(metrics.height);
        return if content <= title {
            metrics.height
        } else {
            standard * gridline::CANVAS_HEIGHT / gridline::STRIPE_TOP
        };
    }
    if style == Style::Broadside {
        return metrics
            .height
            .max(standard)
            .max(broadside::tilted_height(text_size));
    }
    metrics.height.max(standard)
}

/// The grown height of a treatment that paints its own whole plate and grows
/// it with the lines it carries: Confetti, Bower, Cut & Paste, Raster Rush,
/// WindowShade, Network Neighbor, Workbench, Tracker, Photon, Pinstripe,
/// Professional, Workplace, Inspector, Ready, Border Load, Green Desk, Filer
/// and One Bit. Every other style answers `None` and is measured from its
/// content.
fn grown_plate(style: Style, text_size: f32) -> Option<f32> {
    Some(match style {
        Style::Confetti => confetti::plate_height(text_size),
        Style::Bower => bower::plate_height(text_size),
        Style::CutPaste => cutpaste::plate_height(text_size),
        Style::RasterRush => rasterrush::plate_height(text_size),
        Style::WindowShade => windowshade::plate_height(text_size),
        Style::NetworkNeighbor => networkneighbor::plate_height(text_size),
        Style::Workbench => workbench::plate_height(text_size),
        Style::Tracker => tracker::plate_height(text_size),
        Style::Photon => photon::plate_height(text_size),
        Style::Pinstripe => pinstripe::plate_height(text_size),
        Style::Professional => professional::plate_height(text_size),
        Style::Workplace => workplace::plate_height(text_size),
        Style::Inspector => inspector::plate_height(text_size),
        Style::Ready => ready::plate_height(text_size),
        Style::BorderLoad => borderload::plate_height(text_size),
        Style::GreenDesk => greendesk::plate_height(text_size),
        Style::Filer => filer::plate_height(text_size),
        Style::OneBit => onebit::plate_height(text_size),
        _ => return None,
    })
}

/// The box the badge could occupy at the corner anchor (`right` and `top` in
/// logical pixels) for `plate`, its inset included: what LY-03 and LY-01
/// subtract a surface from only when the corner would draw over it.
pub(crate) fn corner_band(right: f32, top: f32, plate: Metrics) -> Rect {
    Rect::new(
        right - plate.width - INSET,
        top,
        plate.width + INSET,
        plate.height + INSET,
    )
}

/// Whether a `width`-wide plate of `metrics` is inside LY-01's ceilings: 40% of
/// the pane's height and 12% of its usable area.
fn within_ceilings(metrics: Metrics, width: f32, usable: Rect) -> bool {
    metrics.height <= usable.height() * HEIGHT_SHARE
        && width * metrics.height <= usable.area() * AREA_SHARE
}
/// The measured width of one line of parts, gaps included.
fn line_width(line: &[Part], metrics: Metrics, inputs: &Inputs<'_>) -> f32 {
    let text: f32 = line
        .iter()
        .map(|part| (inputs.advance)(part.role, &part.shaped(), inputs.text_size))
        .sum();
    text + metrics.gap * line.len().saturating_sub(1) as f32
}

/// The measured width of `line` without the part at `index`, gaps included.
fn line_width_without(line: &[Part], index: usize, metrics: Metrics, inputs: &Inputs<'_>) -> f32 {
    let mut kept = 0_usize;
    let mut text = 0.;
    for (other, part) in line.iter().enumerate() {
        if other == index {
            continue;
        }
        kept += 1;
        text += (inputs.advance)(part.role, &part.shaped(), inputs.text_size);
    }
    text + metrics.gap * kept.saturating_sub(1) as f32
}

/// The line fitted to `room` by measuring it: the initials go first, then the
/// host is elided, then the host goes entirely. The ordinal and the code are
/// never touched. Answers whether what is left fits.
fn fit_line(line: &mut Vec<Part>, room: f32, metrics: Metrics, inputs: &Inputs<'_>) -> bool {
    if line_width(line, metrics, inputs) <= room {
        return true;
    }
    line.retain(|part| part.role != Role::Initials);
    if line_width(line, metrics, inputs) <= room {
        return true;
    }
    let Some(index) = line.iter().position(|part| part.role == Role::Host) else {
        return false;
    };
    let budget = room
        - line_width_without(line, index, metrics, inputs)
        - metrics.gap
        - isolate_overhead(Role::Host, inputs, inputs.text_size);
    let host = elide(
        &line[index].text,
        budget,
        inputs,
        Role::Host,
        inputs.text_size,
    );
    if host.is_empty() {
        line.remove(index);
    } else {
        line[index].text = host;
    }
    line_width(line, metrics, inputs) <= room
}
/// `text` cut to fit `room`, between grapheme clusters and marked with an
/// ellipsis in the middle when anything was dropped (AX-02: "trim the middle
/// with distinct ends"). The cut point is measured — the longest prefix and
/// suffix that fit with their ellipsis — and the ends are whole grapheme
/// clusters, so neither a glyph width nor a character count is assumed.
pub(crate) fn elide(text: &str, room: f32, inputs: &Inputs<'_>, role: Role, size: f32) -> String {
    if room <= 0. || text.is_empty() {
        return String::new();
    }
    if (inputs.advance)(role, text, size) <= room {
        return text.to_owned();
    }
    let clusters: Vec<&str> = text.graphemes(true).collect();
    if clusters.len() <= 1 {
        return String::new();
    }
    let assembled = |kept: usize| -> String {
        let head = kept.div_ceil(2);
        let tail = kept - head;
        let prefix: String = clusters[..head].concat();
        let suffix: String = clusters[clusters.len() - tail..].concat();
        let prefix = prefix.trim_end();
        if prefix.is_empty() {
            return String::new();
        }
        if suffix.is_empty() {
            format!("{prefix}{ELLIPSIS}")
        } else {
            format!("{prefix}{ELLIPSIS}{suffix}")
        }
    };
    if assembled(2).is_empty() {
        return String::new();
    }
    let (mut low, mut high) = (0, clusters.len() - 1);
    while low < high {
        let middle = low + (high - low).div_ceil(2);
        let candidate = assembled(middle);
        if (inputs.advance)(role, &candidate, size) <= room {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    if low == 0 {
        return String::new();
    }
    let kept = assembled(low);
    if kept.trim_matches(ELLIPSIS).is_empty() {
        return String::new();
    }
    kept
}
