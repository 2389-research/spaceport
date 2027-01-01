// ABOUTME: Pinstripe's plain geometry: the sheet, the title ramp, the lamps, the bead housing and arrangements, and the barber pole.
// ABOUTME: Raw stops and coordinates only: the inks and GPUI paints live beside this file.

use super::super::palette;
use super::*;

/// A shape's fill: one flat colour, or a vertical gradient from its top edge
/// to its bottom edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fill {
    /// A flat colour.
    Flat(u32),
    /// A top-to-bottom two-stop gradient.
    Vertical(u32, u32),
}

/// One painted primitive of the Pinstripe branch, in sheet pixels. The geometry
/// returns these raw stops; [`inks::paint_ink`] maps them to the session dye,
/// colour mode and AX-02 floor.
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
    /// A vertical n-stop gradient rectangle, each stop at an even share of the
    /// height: the Atlas's three- and four-stop ramps, which GPUI 0.3 paints as
    /// consecutive two-stop bands.
    Bands {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        stops: Vec<u32>,
    },
    /// A rounded rectangle outline, with no fill: the ordinal's glass capsule,
    /// drawn over its own clipped band layer.
    Outline {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        ink: u32,
        line: f32,
    },
    /// A rounded rectangle, filled and optionally stroked.
    Round {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        fill: Fill,
        stroke: Option<(u32, f32)>,
    },
    /// A disc, filled and/or stroked.
    Disc {
        centre: (f32, f32),
        radius: f32,
        fill: Option<Fill>,
        stroke: Option<(u32, f32)>,
    },
    /// A filled ellipse: the bead's white upper glint
    /// (`g.ellipse(x, y − r · .45, r · .69, r · .35, …)`).
    Ellipse {
        centre: (f32, f32),
        rx: f32,
        ry: f32,
        ink: u32,
    },
    /// A filled polygon: one of the barber pole's bars.
    Polygon { points: Vec<(f32, f32)>, ink: u32 },
}

impl Shape {
    /// The raw inks this shape paints, in painting order.
    #[cfg(test)]
    pub(crate) fn inks(&self) -> Vec<u32> {
        match self {
            Self::Rect { ink, .. } | Self::Ellipse { ink, .. } | Self::Outline { ink, .. } => {
                vec![*ink]
            }
            Self::Polygon { ink, .. } => vec![*ink],
            Self::Bands { stops, .. } => stops.clone(),
            Self::Round { fill, stroke, .. } => fill
                .inks()
                .into_iter()
                .chain(stroke.map(|(ink, _)| ink))
                .collect(),
            Self::Disc { fill, stroke, .. } => fill
                .map(Fill::inks)
                .unwrap_or_default()
                .into_iter()
                .chain(stroke.map(|(ink, _)| ink))
                .collect(),
        }
    }
}

impl Fill {
    /// The raw inks this fill paints, in painting order.
    #[cfg(test)]
    pub(crate) fn inks(self) -> Vec<u32> {
        match self {
            Self::Flat(ink) => vec![ink],
            // Both ends of the two-stop gradient, which for a bead is its
            // shadow and its lit face; the Atlas's middle stop is not painted.
            Self::Vertical(from, to) => vec![from, to],
        }
    }
}

/// `F`'s clamped index: past the study's five arrangements the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the study's four housings the bare glass is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The bead colour **F** selects: `['#367edf', '#a461d8', '#d5498b', '#1baebf',
/// '#ef742b'][F]`.
pub(crate) fn bead_ink(form: u8) -> u32 {
    BEAD_INKS[usize::from(clamped_form(form))]
}

/// The bead arrangement **F** selects, as `(x, y, radius)` in bead units.
pub(crate) fn bead_layout(form: u8) -> &'static [(f32, f32, f32)] {
    BEAD_LAYOUTS[usize::from(clamped_form(form))]
}

/// The count of beads the arrangement draws: one, two, three or four. The pole
/// never changes it.
#[cfg(test)]
pub(crate) fn bead_count(form: u8) -> usize {
    bead_layout(form).len()
}

/// The bead housing **C** selects: `0` bare glass, `1` the dark disc, `2` the
/// rounded metal tile, `3` the double circular outline.
pub(crate) fn housing_kind(cut: u8) -> u8 {
    clamped_cut(cut)
}

/// The project line's shaped size: `15 / 14` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The oversized host's shaped size: `27 / 14` times the body.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The title bar's height at `text_size`: the Atlas 27 units, or the project
/// line plus the title box's 3-unit pads when 200% text outgrows it (AX-02).
pub(crate) fn title_height(text_size: f32) -> f32 {
    TITLE_BAR.max(project_size(text_size) + 2. * TITLE_PAD)
}

/// The host's top below the title bar: the Atlas 27-unit bar plus
/// [`HOST_PAD`] (43 on the standard plate).
pub(crate) fn host_top(text_size: f32) -> f32 {
    title_height(text_size) + HOST_PAD
}

/// The ordinal's top: [`ORDINAL_OFFSET`] under the host's own top, so the two
/// Atlas baselines keep their 5-unit drop.
pub(crate) fn ordinal_top(text_size: f32) -> f32 {
    host_top(text_size) + ORDINAL_OFFSET
}

/// The barber pole's top: the host and ordinal column's foot plus
/// [`POLE_GAP`] (80 on the standard plate).
pub(crate) fn pole_top(text_size: f32) -> f32 {
    let foot = host_top(text_size) + host_size(text_size).max(ORDINAL_OFFSET + text_size);
    foot + POLE_GAP
}

/// The expanded plate's height at `text_size`: the 113-unit Atlas plate, or the
/// title bar, the host and ordinal column, the pole and the plate's
/// [`POLE_FOOT`] when larger text outgrows it (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    (pole_top(text_size) + POLE_HEIGHT + POLE_FOOT).max(PLATE_HEIGHT)
}

/// The folded tab's title column for a `width`-wide tab: returns `(x, width)`
/// in tab pixels, centred between the leading bead box (`inset + mark +
/// mark_gap`) and the reserved 7-unit right margin, and capped at the Atlas 119
/// units.
pub(crate) fn tab_title_box(width: f32) -> (f32, f32) {
    let left = TAB.inset + TAB.mark + TAB.mark_gap;
    let right = width - TAB.inset - TAB_TRAIL;
    let available = (right - left).max(0.);
    let title = TAB_TITLE_MAX.min(available);
    (left + (available - title) / 2., title)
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

/// A vertical n-stop gradient rectangle pushed onto `out`: the Atlas
/// `grad(0, y, 0, y + h, …stops)`.
fn bands(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, stops: &[u32]) {
    out.push(Shape::Bands {
        x,
        y,
        width,
        height,
        stops: stops.to_vec(),
    });
}

/// The Atlas `hatch(x, y, w, h, v, step)`: one 1-unit rule at every `step` from
/// the top, while it falls inside `h`.
fn hatch(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, step: f32, ink: u32) {
    let mut row = 0.;
    while row < height {
        rect(out, x, y + row, width, 1., ink);
        row += step;
    }
}

/// A raw bead colour mixed toward `over` at `share` as an `rrggbbaa` stop.
fn mixed(col: u32, over: u32, share: f32) -> u32 {
    (palette::blend(col >> 8, over >> 8, share) << 8) | 0xFF
}

/// The Atlas `jelly(x, y, col, r)`: a disc in the bead colour's own two-stop
/// body with its darkened rim, and the white upper glint on it.
fn jelly(out: &mut Vec<Shape>, x: f32, y: f32, col: u32, r: f32) {
    out.push(Shape::Disc {
        centre: (x, y),
        radius: r,
        fill: Some(Fill::Vertical(
            mixed(col, BLACK, BEAD_SHADOW_SHARE),
            mixed(col, WHITE, BEAD_LIGHT_SHARE),
        )),
        stroke: Some((mixed(col, BLACK, BEAD_RIM_SHARE), BEAD_RIM_WIDTH)),
    });
    out.push(Shape::Ellipse {
        centre: (x, y - r * GLINT_DROP_SHARE),
        rx: r * GLINT_WIDTH_SHARE,
        ry: r * GLINT_HEIGHT_SHARE,
        ink: BEAD_GLINT,
    });
}

/// The bead housing the Atlas draws before its beads: `cut === 1` the 11u dark
/// disc, `cut === 2` the 22u rounded metal tile, `cut === 3` the 12u `K` ring
/// over the 9u `V` ring, and `cut === 0` nothing at all.
fn housing(out: &mut Vec<Shape>, cx: f32, cy: f32, u: f32, cut: u8) {
    match housing_kind(cut) {
        1 => out.push(Shape::Disc {
            centre: (cx, cy),
            radius: HOUSING_RADIUS * u,
            fill: Some(Fill::Flat(INK)),
            stroke: None,
        }),
        2 => out.push(Shape::Round {
            x: cx - HOUSING_RADIUS * u,
            y: cy - HOUSING_RADIUS * u,
            width: HOUSING_RADIUS * 2. * u,
            height: HOUSING_RADIUS * 2. * u,
            radius: HOUSING_TILE_RADIUS,
            fill: Fill::Vertical(WHITE, GREY),
            stroke: Some((INK, 1.)),
        }),
        3 => {
            out.push(Shape::Disc {
                centre: (cx, cy),
                radius: HOUSING_RING * u,
                fill: Some(Fill::Flat(WHITE)),
                stroke: Some((INK, HOUSING_RING_WIDTH * u)),
            });
            out.push(Shape::Disc {
                centre: (cx, cy),
                radius: HOUSING_INNER * u,
                fill: Some(Fill::Flat(WHITE)),
                stroke: Some((RING, 1.)),
            });
        }
        _ => {}
    }
}

/// The Atlas `beads(x, y, u)`: the housing **C** selects and the arrangement
/// **F** selects, all in bead units around `(cx, cy)`.
pub(crate) fn beads(out: &mut Vec<Shape>, cx: f32, cy: f32, u: f32, form: u8, cut: u8) {
    housing(out, cx, cy, u, cut);
    let col = bead_ink(form);
    for &(dx, dy, radius) in bead_layout(form) {
        jelly(out, cx + u * dx, cy + u * dy, col, radius * u);
    }
}

/// The expanded plate's chrome for `form`, `cut` at `text_size` on a
/// `width × height` plate: the pinstriped sheet and its rules, the title ramp
/// and its rules, the three conventional lamps, the glass tab button, the
/// separator, the session beads in their housing and the pole's housing. The
/// ordinal's glass capsule is the separate [`capsule_shapes`] layer. The
/// pole's bars and gloss are the separate [`pole_shapes`] layer, which the
/// painter clips to the pole's rounded box.
pub(crate) fn expanded_shapes(
    form: u8,
    cut: u8,
    text_size: f32,
    width: f32,
    height: f32,
) -> Vec<Shape> {
    let form = clamped_form(form);
    let cut = clamped_cut(cut);
    let mut out = Vec::new();
    let title = title_height(text_size);
    bands(&mut out, 0., 0., width, height, &[WHITE, FIELD_MID, WHITE]);
    hatch(
        &mut out,
        0.,
        0.,
        width,
        height,
        SHEET_RULE_PITCH,
        FIELD_RULE,
    );
    bands(
        &mut out,
        0.,
        0.,
        width,
        title,
        &[RAMP_TOP, RAMP_MID, RAMP_LOW],
    );
    hatch(
        &mut out,
        0.,
        0.,
        width,
        title - TITLE_RULE_SPAN,
        SHEET_RULE_PITCH,
        TITLE_RULE,
    );
    for (lamp, ink) in LAMPS.iter().enumerate() {
        let x = CONTROL_LEAD + CONTROL_PITCH * lamp as f32;
        jelly(&mut out, x, CONTROL_Y, *ink, CONTROL_RADIUS);
    }
    out.push(Shape::Round {
        x: width - GLASS_TRAIL,
        y: GLASS_TOP,
        width: GLASS_WIDTH,
        height: GLASS_HEIGHT,
        radius: GLASS_RADIUS,
        fill: Fill::Vertical(GREY, WHITE),
        stroke: Some((GLASS_STROKE, 1.)),
    });
    rect(
        &mut out,
        0.,
        SEPARATOR_Y,
        width,
        SEPARATOR_HEIGHT,
        SEPARATOR,
    );
    beads(&mut out, BEAD_CENTRE.0, BEAD_CENTRE.1, BEAD_UNIT, form, cut);
    out.push(Shape::Round {
        x: POLE_LEAD,
        y: pole_top(text_size),
        width: POLE_WIDTH,
        height: POLE_HEIGHT,
        radius: POLE_RADIUS,
        fill: Fill::Flat(POLE_FILL),
        stroke: Some((POLE_STROKE, 1.)),
    });
    out
}

/// The barber pole's moving layer at `text_size` and `phase`: the `#60c9ff`
/// bars `shape([[x, foot], [x + 8, head], [x + 17, head], [x + 9, foot]])`
/// stepping by 19 from `62 + phase`, under the four-stop gloss `rect(86, 81,
/// 266, 13, …)`. The painter clips them to the pole's inner rounded box.
pub(crate) fn pole_shapes(text_size: f32, width: f32, phase: f32) -> Vec<Shape> {
    let head = pole_top(text_size) + POLE_INNER_INSET;
    let foot = head + POLE_INNER_HEIGHT;
    let mut out = Vec::new();
    let mut x = POLE_BAR_START + phase;
    while x < width {
        out.push(Shape::Polygon {
            points: vec![
                (x, foot),
                (x + POLE_BAR_SKEW, head),
                (x + POLE_BAR_WIDTH, head),
                (x + POLE_BAR_SKEW + 1., foot),
            ],
            ink: POLE_BAR,
        });
        x += POLE_BAR_PITCH;
    }
    bands(
        &mut out,
        POLE_LEAD,
        pole_top(text_size) + POLE_INNER_INSET,
        POLE_WIDTH,
        POLE_INNER_HEIGHT,
        &[
            POLE_GLOSS_TOP,
            POLE_GLOSS_HIGH,
            POLE_GLOSS_SHADE,
            POLE_GLOSS_LOW,
        ],
    );
    out
}

/// The ordinal's glass capsule `round(279, 40, 75, 27, 14, grad(0, 40, 0, 67,
/// #3392e7, #cdf5ff, #65b9ff, #b4edff), #3f74ab)`: its four-stop ramp and its
/// outline, painted in a layer the painter clips to the capsule's own 14-radius
/// rounded rect — a banded quad cannot carry a 27-unit capsule's arcs on its
/// inner edges, so the ramp is painted square and the clip shapes it.
pub(crate) fn capsule_shapes() -> Vec<Shape> {
    let mut out = Vec::new();
    bands(
        &mut out,
        CAPSULE_LEAD,
        CAPSULE_TOP,
        CAPSULE_WIDTH,
        CAPSULE_HEIGHT,
        &CAPSULE_GLASS,
    );
    out.push(Shape::Outline {
        x: CAPSULE_LEAD,
        y: CAPSULE_TOP,
        width: CAPSULE_WIDTH,
        height: CAPSULE_HEIGHT,
        radius: CAPSULE_RADIUS,
        ink: CAPSULE_STROKE,
        line: 1.,
    });
    out
}

/// The folded tab's strip shapes on a `width × height` tab: the title ramp
/// across the strip and its white rules. The Atlas mini draws the ramp over the
/// whole strip, which covers the field it painted first, so the tab paints the
/// ramp and its rules only. The bead housing and its arrangement are the
/// separate [`tab_beads`] canvas inside the art box.
pub(crate) fn tab_shapes(width: f32, height: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    let ramp = TITLE_BAR.min(height);
    bands(
        &mut out,
        0.,
        0.,
        width,
        ramp,
        &[RAMP_TOP, RAMP_MID, RAMP_LOW],
    );
    if height > TITLE_BAR {
        rect(&mut out, 0., TITLE_BAR, width, height - TITLE_BAR, RAMP_LOW);
    }
    hatch(
        &mut out,
        0.,
        0.,
        width,
        height,
        SHEET_RULE_PITCH,
        TITLE_RULE,
    );
    out
}

/// The mini bead canvas inside the 30 px art box: the same housing and
/// arrangement at `beads(20, 16, 1.24)`, in bead units around the frame's own
/// origin.
pub(crate) fn tab_beads(form: u8, cut: u8) -> Vec<Shape> {
    let mut out = Vec::new();
    beads(&mut out, 0., 0., 1., clamped_form(form), clamped_cut(cut));
    out
}

/// The drawing operations one expanded plate paints at most, at the standard
/// text size and rest phase: the sheet and its 38 rules, the title ramp and its
/// 9, the three lamps, the glass button, the separator, the largest housing
/// with its four beads, the pole's housing, its 17 bars and its gloss, and the
/// ordinal's glass capsule. An
/// explicit bounded proxy, not a frame time — the native frame and GPU cost
/// stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 88;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's chrome and its pole layer at the standard plate, or the folded tab's
/// strip and its little bead canvas. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => {
            expanded_shapes(form, cut, LINE_SIZE, PLATE_WIDTH, PLATE_HEIGHT).len()
                + capsule_shapes().len()
                + pole_shapes(LINE_SIZE, PLATE_WIDTH, 0.).len()
        }
        Density::Tab => tab_shapes(TAB.width, TAB.height).len() + tab_beads(form, cut).len(),
    }
}
