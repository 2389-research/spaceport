// ABOUTME: Bower's painter (Atlas volumeArt ix = 12, PRD §53): the clipped plate, the tile, the label, the medallions and the folded flower.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 28's painted plate (PRD §53, Atlas `volumeArt` `ix = 12`), inside
//! [`super`]'s constants: the clipped `.folio.t27` plate in its dark paper with
//! a 1 px edge, the 60-tile botanical field, the paper label with its double
//! gold border, the centred project and host line, the two medallions whose
//! blossoms the clock swings and, on the folded tab, the Atlas mini `case 12`
//! flower inside the tab's 5 px corners and 2 px gold ring.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s volume-ink
//! helpers, every polygon from [`super`]'s geometry and every size from the
//! supermodule: this module chooses none of them. The tile is cut to the
//! plate's clipped panels ([`super::plate_panels`]), so the `.folio.t27` bites
//! remove it exactly as the CSS clip-path does; the label, its borders and the
//! medallions lie inside the outline and are painted whole; an exhausted
//! workspace (H-06) draws the plate and the words alone. The medallions'
//! blossoms are the only thing that reads a clock, through [`super::scene_swing`],
//! which stands at phase zero where the plate may not animate; the folded tab
//! reads no clock.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, role_colour, selector};
use super::super::palette::Reading;
use super::{
    BORDER, CANVAS_HEIGHT, CANVAS_WIDTH, CENTRE_RING, LABEL_BOX, LABEL_CENTRE, LABEL_INNER,
    LABEL_INNER_STROKE, LABEL_OUTER, LABEL_OUTER_STROKE, MEDALLION_DISC, MEDALLION_FLOWER,
    MEDALLION_RING, MEDALLION_XS, MEDALLION_Y, TAB_DISC_RADIUS, TAB_RING, TEXT_COLUMN_WIDTH,
    TEXT_LEAD, TILE_FLOWER_RADIUS, TILES,
};

/// The plate's clipped region in the sheet's canvas units: three disjoint
/// convex panels that tile the `.folio.t27` octagon — the left column below the
/// top-left bite, the middle band and the right column above the bottom-right
/// bite — so a shape is cut to the plate's own shape.
type Panels = [[(f32, f32); 4]; 3];

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the centre's radius, its ink at `C = 3` and the opening at `C = 2`.
    cut: u8,
    /// `F`: the petal count, their width, the tile's shift and the tile
    /// flower's rotation.
    form: u8,
    /// The medallions' swing in radians: the expanded plate's clock, zero at
    /// rest and never read in the folded tab.
    swing: f32,
}

/// One plate's painted inks, decided once from the reading, the mode and the
/// hue.
#[derive(Clone, Copy, Debug)]
struct Inks {
    /// The plate's 1 px edge.
    edge: u32,
    /// The gold `Y`: the label's borders, the centre discs, the medallions'
    /// rings and the folded tab's ring.
    gold: u32,
    /// The paper `P`/`D`: the plate, the label box and the centre's ring.
    ground: u32,
    /// The companion `B`: the tile's leaf pairs.
    leaf: u32,
    /// The accent `A`: the petals, the blossoms' discs and the tab's outer
    /// discs.
    petal: u32,
    /// The colour mode the stops were mapped in.
    mode: ColorMode,
    /// The hue a tinted plate's stops take.
    hue: u32,
}

impl Inks {
    /// The inks for `reading` in `mode` and `hue`.
    fn of(reading: Reading, mode: ColorMode, hue: u32) -> Self {
        Self {
            edge: reading.edge,
            gold: super::gold_stroke(reading, mode, hue),
            ground: super::deep(reading),
            leaf: super::leaf_fill(reading, mode, hue),
            petal: super::petal_fill(reading, mode, hue),
            mode,
            hue,
        }
    }
}

/// One blossom's painted geometry in the sheet's canvas: its centre, starting
/// rotation and radius.
#[derive(Clone, Copy, Debug)]
struct Blossom {
    /// The blossom's centre.
    centre: (f32, f32),
    /// The rotation its first petal starts at.
    phase: f32,
    /// The blossom's radius: its petals' length.
    radius: f32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and the tile and medallions are not drawn (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        form: inputs.form,
        swing: super::scene_swing(display.density, ink.animates),
    })
}

/// The measured rect's area in the plate's own pixels, as the handoff clips the
/// plate around the anchor.
fn plate_area(placement: &Placement, plate: Rect) -> Rect {
    let rect = placement.rect;
    Rect::new(
        rect.left - plate.left,
        rect.top - plate.top,
        rect.width(),
        rect.height(),
    )
}

/// The Bower body inside `paint::badge`'s plate: the clipped plate and its art,
/// or the folded tab's ring, 26 px flower box and line.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    match placement.display.density {
        Density::Expanded => expanded(placement, metrics, reading, ink, plate),
        Density::Tab => tab(placement, metrics, reading, ink, plate),
    }
}

/// The expanded plate: its own clipped plate and edge, the tile and label
/// canvas, and the centred words.
fn expanded(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let area = plate_area(placement, plate);
    let hue = super::hue(ink.tint, ink.theme.primary());
    let inks = Inks::of(reading, ink.color_mode, hue);
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    layers.push(plate_layer(area, inks));
    if let Some(scene) = scene(placement, ink) {
        layers.push(art_layer(area, scene, reading, inks));
    }
    layers.push(expanded_words(placement, metrics, reading, ink, area));
    div().children(layers).into_any_element()
}

/// The plate itself: its clipped `.folio.t27` octagon filled with the paper and
/// stroked once in its edge.
fn plate_layer(area: Rect, inks: Inks) -> AnyElement {
    div()
        .debug_selector(|| "identity-bower-plate".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_plate(bounds, window, inks),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's art: the botanical tile, the paper label, its double
/// gold border and the two medallions, in the Atlas's painting order.
fn art_layer(area: Rect, scene: Scene, reading: Reading, inks: Inks) -> AnyElement {
    div()
        .debug_selector(|| "identity-bower".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .overflow_hidden()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_art(bounds, window, &scene, reading, inks),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words: the project above the host, ordinal and code
/// line, centred on the label inside the printed room of its inner gold border.
fn expanded_words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    area: Rect,
) -> AnyElement {
    let display = &placement.display;
    let frame = super::Frame::expanded(area);
    let band = super::label_band(area.height());
    let top = LABEL_CENTRE.1 * frame.uy - band / 2.;
    let mut column = div().flex().flex_col().items_center().gap(px(metrics.gap));
    if let Some(project) = &display.project {
        column = column.child(project_line(project, reading, ink));
    }
    if !display.line.is_empty() {
        column = column.child(detail_line(&display.line, metrics, reading, ink));
    }
    div()
        .absolute()
        .left(px(area.left + TEXT_LEAD * frame.ux))
        .top(px(area.top + top))
        .w(px(TEXT_COLUMN_WIDTH * frame.ux))
        .h(px(band))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(column)
        .into_any_element()
}

/// The expanded plate's project line: the configured project face at
/// [`Style::Bower`]'s `34 / 16` scale, semibold, one line high so the fitted
/// room and the painted words agree (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Bower.project_size(ink.text_size);
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// The host, ordinal and code on one centred line under the project, each in
/// the colour its role states and on a 1.0 line box at the body size.
fn detail_line(
    parts: &[super::super::display::Part],
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(metrics.gap))
        .children(parts.iter().map(|part| detail_part(part, reading, ink)))
        .into_any_element()
}

/// One part of the host line at the body's own size and 1.0 line height, in
/// the colour its role states and the face the model shapes it in.
fn detail_part(part: &super::super::display::Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = ink.text_size;
    div()
        .debug_selector(move || selector(part.role).into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(part.role, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&part.shaped()))
        .into_any_element()
}

/// The folded tab: its 2 px gold inset ring, the 26 px flower box and the line
/// in the column the box leaves.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let rect = placement.rect;
    // The badge's 1 px border shifts absolute children inward, so the ring and
    // the art box subtract it to sit on the measured plate.
    let (left, top) = (
        rect.left - plate.left - BORDER,
        rect.top - plate.top - BORDER,
    );
    let ring = div()
        .debug_selector(|| "identity-bower-ring".into())
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(rect.width()))
        .h(px(rect.height()))
        .rounded(px(metrics.corners_left))
        .border(px(TAB_RING))
        .border_color(rgb(Inks::of(
            reading,
            ink.color_mode,
            super::hue(ink.tint, ink.theme.primary()),
        )
        .gold));
    let mask = Rect::new(
        placement.mask.left - plate.left - BORDER,
        placement.mask.top - plate.top - BORDER,
        placement.mask.width(),
        placement.mask.height(),
    );
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left))
        .top(px(mask.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    let box_ = match scene(placement, ink) {
        Some(scene) => box_.child(tab_art(scene, metrics, reading, ink)),
        None => box_,
    };
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        placement
            .display
            .line
            .iter()
            .map(|part| super::super::paint::part_of(part.role, &part.shaped(), reading, ink)),
    );
    let lead = metrics.inset + metrics.mark + metrics.mark_gap;
    div()
        .child(ring)
        .child(box_)
        .child(
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(rect.width()))
                .h(px(rect.height()))
                .flex()
                .items_center()
                .pl(px(lead))
                .pr(px(metrics.inset))
                .child(line),
        )
        .into_any_element()
}

/// The folded tab's mini `case 12` flower, under the `identity-bower-tab`
/// selector so a proof reads one canvas and never the other.
fn tab_art(scene: Scene, metrics: Metrics, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let hue = super::hue(ink.tint, ink.theme.primary());
    let inks = Inks::of(reading, ink.color_mode, hue);
    div()
        .debug_selector(|| "identity-bower-tab".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_tab(bounds, window, &scene, reading, inks, metrics)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// Fills `points` — already in the window's pixels — with `colour`.
fn fill_points(window: &mut Window, points: &[(f32, f32)], colour: u32) {
    if points.len() < 3 {
        return;
    }
    let mut builder = PathBuilder::fill();
    for (index, &(x, y)) in points.iter().enumerate() {
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// Strokes the closed polygon `points` — already in the window's pixels — in
/// `colour` at `width`.
fn stroke_points(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
    if points.len() < 2 || width <= 0. {
        return;
    }
    let mut builder = PathBuilder::stroke(px(width));
    for (index, &(x, y)) in points.iter().enumerate() {
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// `points` kept on the `keep_greater` side of the vertical (`x_axis`) or
/// horizontal line at `bound`, with the edge crossings interpolated.
fn clip_half_plane(
    points: &[(f32, f32)],
    x_axis: bool,
    bound: f32,
    keep_greater: bool,
) -> Vec<(f32, f32)> {
    if points.is_empty() {
        return Vec::new();
    }
    let coord = |p: (f32, f32)| if x_axis { p.0 } else { p.1 };
    let inside = |p: (f32, f32)| {
        let value = coord(p);
        if keep_greater {
            value >= bound
        } else {
            value <= bound
        }
    };
    let mut out = Vec::with_capacity(points.len() + 2);
    for index in 0..points.len() {
        let p = points[index];
        let q = points[(index + 1) % points.len()];
        let (p_in, q_in) = (inside(p), inside(q));
        if p_in {
            out.push(p);
        }
        if p_in != q_in {
            let (p_value, q_value) = (coord(p), coord(q));
            let t = if (q_value - p_value).abs() < f32::EPSILON {
                0.
            } else {
                (bound - p_value) / (q_value - p_value)
            };
            out.push((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t));
        }
    }
    out
}

/// `points` — already in the window's pixels — kept inside `panel`, one of the
/// plate's clipped panels mapped through `frame`: Sutherland–Hodgman, so the
/// tile is painted only where the `.folio.t27` clip keeps it.
fn clip_to_panel(
    points: &[(f32, f32)],
    panel: &[(f32, f32); 4],
    frame: &super::Frame,
) -> Vec<(f32, f32)> {
    let corners = panel.map(|(x, y)| frame.point(x, y));
    let (left, top) = (corners[0].0, corners[0].1);
    let (right, bottom) = (corners[2].0, corners[2].1);
    let kept = clip_half_plane(points, true, left, true);
    let kept = clip_half_plane(&kept, true, right, false);
    let kept = clip_half_plane(&kept, false, top, true);
    clip_half_plane(&kept, false, bottom, false)
}

/// Fills the sheet polygon `points` in `colour`, cut to the plate's clipped
/// panels where `panels` is set.
fn paint_sheet(
    window: &mut Window,
    frame: &super::Frame,
    panels: Option<&Panels>,
    points: &[(f32, f32)],
    colour: u32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    match panels {
        Some(panels) => {
            for panel in panels {
                let kept = clip_to_panel(&placed, panel, frame);
                fill_points(window, &kept, colour);
            }
        }
        None => fill_points(window, &placed, colour),
    }
}

/// Strokes the sheet polygon `points` closed in `colour` at `width`, cut to the
/// plate's clipped panels where `panels` is set.
fn paint_stroke(
    window: &mut Window,
    frame: &super::Frame,
    panels: Option<&Panels>,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    match panels {
        Some(panels) => {
            for panel in panels {
                let kept = clip_to_panel(&placed, panel, frame);
                stroke_points(window, &kept, colour, width);
            }
        }
        None => stroke_points(window, &placed, colour, width),
    }
}

/// Paints one blossom: `3 + F` petals in the accent, the centre disc in the
/// gold or the ink, its deep paper ring and the `C = 2` paper opening.
fn paint_blossom(
    window: &mut Window,
    frame: &super::Frame,
    panels: Option<&Panels>,
    blossom: Blossom,
    scene: &Scene,
    reading: Reading,
    inks: Inks,
) {
    for petal in super::petals(blossom.centre, blossom.radius, blossom.phase, scene.form) {
        paint_sheet(window, frame, panels, &petal, inks.petal);
    }
    let radius = super::centre_radius(blossom.radius, scene.cut);
    let centre = super::centre_fill(reading, inks.mode, inks.hue, scene.cut, inks.petal);
    let disc = super::circle(blossom.centre, radius);
    paint_sheet(window, frame, panels, &disc, centre);
    paint_stroke(
        window,
        frame,
        panels,
        &disc,
        inks.ground,
        CENTRE_RING * frame.ux,
    );
    if let Some(opening) = super::opening_radius(blossom.radius, scene.cut) {
        let colour = super::opening_fill(reading, centre);
        let hole = super::circle(blossom.centre, opening);
        paint_sheet(window, frame, panels, &hole, colour);
    }
}

/// Paints the plate: its clipped `.folio.t27` octagon filled with the paper
/// and stroked once in its edge, inset half a pixel so the 1 px edge lies
/// inside the plate.
fn paint_plate(bounds: Bounds<Pixels>, window: &mut Window, inks: Inks) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let outline: Vec<(f32, f32)> = super::plate_outline(width, height)
        .into_iter()
        .map(|(x, y)| (ox + x, oy + y))
        .collect();
    fill_points(window, &outline, inks.ground);
    let inset = BORDER / 2.;
    let edge: Vec<(f32, f32)> = super::plate_outline(width - 2. * inset, height - 2. * inset)
        .into_iter()
        .map(|(x, y)| (ox + inset + x, oy + inset + y))
        .collect();
    stroke_points(window, &edge, inks.edge, BORDER);
}

/// Paints the expanded plate's art in the Atlas's painting order: the 60-tile
/// field cut to the plate, the paper label laid over it, its double gold border
/// and the two medallions the clock swings.
fn paint_art(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    reading: Reading,
    inks: Inks,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let frame = super::Frame::expanded(Rect::new(ox, oy, width, height));
    let panels = super::plate_panels(CANVAS_WIDTH, CANVAS_HEIGHT);
    for index in 0..TILES {
        let centre = super::tile(index, scene.form);
        for leaf in super::tile_leaves(centre) {
            paint_sheet(window, &frame, Some(&panels), &leaf, inks.leaf);
        }
        let blossom = Blossom {
            centre,
            phase: super::tile_phase(scene.form),
            radius: TILE_FLOWER_RADIUS,
        };
        paint_blossom(window, &frame, Some(&panels), blossom, scene, reading, inks);
    }
    let (x, y, w, h) = LABEL_BOX;
    let label = super::rect_corners(x, y, w, h);
    paint_sheet(window, &frame, None, &label, inks.ground);
    let (x, y, w, h) = LABEL_OUTER;
    let outer = super::rect_corners(x, y, w, h);
    paint_stroke(
        window,
        &frame,
        None,
        &outer,
        inks.gold,
        LABEL_OUTER_STROKE * frame.ux,
    );
    let (x, y, w, h) = LABEL_INNER;
    let inner = super::rect_corners(x, y, w, h);
    paint_stroke(
        window,
        &frame,
        None,
        &inner,
        inks.gold,
        LABEL_INNER_STROKE * frame.ux,
    );
    for x in MEDALLION_XS {
        let centre = (x, MEDALLION_Y);
        let disc = super::circle(centre, MEDALLION_DISC);
        paint_sheet(window, &frame, None, &disc, inks.ground);
        paint_stroke(
            window,
            &frame,
            None,
            &disc,
            inks.gold,
            MEDALLION_RING * frame.ux,
        );
        let blossom = Blossom {
            centre,
            phase: scene.swing,
            radius: MEDALLION_FLOWER,
        };
        paint_blossom(window, &frame, None, blossom, scene, reading, inks);
    }
}

/// Paints the folded tab's mini `case 12` flower: `3 + F` outer discs on radius
/// 9 in the accent, the centre disc in the gold or the ink, and the 4-unit
/// paper opening at `C = 2`.
fn paint_tab(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    reading: Reading,
    inks: Inks,
    metrics: Metrics,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let frame = super::Frame::tab(metrics).at(ox, oy);
    for centre in super::tab_discs(scene.form) {
        let disc = super::circle(centre, TAB_DISC_RADIUS);
        paint_sheet(window, &frame, None, &disc, inks.petal);
    }
    let centre = super::TAB_CENTRE;
    let radius = super::tab_centre_radius(scene.cut);
    let colour = super::centre_fill(reading, inks.mode, inks.hue, scene.cut, inks.petal);
    paint_sheet(window, &frame, None, &super::circle(centre, radius), colour);
    if let Some(opening) = super::tab_opening(scene.cut) {
        let hole = super::opening_fill(reading, colour);
        paint_sheet(window, &frame, None, &super::circle(centre, opening), hole);
    }
}
