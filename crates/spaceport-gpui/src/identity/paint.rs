// ABOUTME: Callsign's painter: the washed plate, the shaped mark, the folded tab and the fitted list.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! B2's construction of Callsign (PRD §26, §15): the plate the measure step
//! returned, filled with the session's own ground; the sign the accepted slot
//! indexes, clipped to the box the measure step returned and filled with the
//! session's dye; the mask's opaque stock standing in for the reference's 11 px
//! desaturated blur; and the parts of the list it fitted, through the app's own
//! text path.
//!
//! Every colour arrives from [`palette`](super::palette), every form from the
//! sign table, and every size from [`measure`](super::measure): this module
//! chooses none of them. It reads the colour mode, the tint and the theme's
//! accent to ask for the material, draws it with opaque quads (gpui 0.3 has no
//! backdrop blur, so VS-06's opaque substitute *is* Callsign's plate treatment)
//! and is handed the shape MT-01's handoff has cut the plate to, so the travel
//! moves a clip rather than the list: the words keep the plate's own geometry
//! and the folded tab keeps its silhouette with no pulse. The working bars are a
//! later slice's.
//!
//! A workspace that holds every slot has no accepted slot, so it has no sign and
//! no dye: the plate falls back to the theme's own surface and edge, which is
//! the art H-06 keeps for it.
//!
//! Which field a treatment's plate stands on is the treatment's own: Callsign,
//! Waybill, Silk, Pennant, Ex Libris and Truss keep the polarity of the
//! interface, Orrery always draws its dark sky (PRD §28), Rose Window its dark
//! glass (PRD §39), Flyback its dark chronograph stock (PRD §47), Contact Sheet
//! its dark film stock (PRD §48), Phase Portrait its dark oscilloscope stock
//! (PRD §50), Herbarium its dark cyanotype stock (PRD §51), Interchange its
//! dark wayfinding paper (PRD §46: the Atlas `volumeInk` `k = 20` reads
//! `lum(#101a29) < .32`), Bower its dark paper (PRD §53: the Atlas
//! `volumeInk` `k = 27` reads `lum(#13382b) < .32`), Gold Seam its dark ceramic
//! stock (PRD §54: the Atlas `volumeInk` `k = 28` reads `lum(#163531) < .32`),
//! and Punchcard, Gridline,
//! Cassette, Primary, Broadside, Confetti and Afterimage always draw their
//! pale stock (PRD §32, §37, §40, §41, §43, §44, §45), and Photon its pale
//! console field (PRD §68), so those materials are derived on the field their
//! sheet states whichever theme the window is in.

use gpui::{
    AnyElement, Bounds, BoxShadow, Div, FontWeight, Pixels, Stateful, canvas, div, point,
    prelude::*, px, rgb, rgba,
};
use spaceport_settings::contrast::ink as contrast_ink;
use spaceport_settings::{ColorMode, FontConfig, Theme, Tint};
use spaceport_widgets::fonts::StyledFont;

use super::display::{Density, Metrics, Role, Style};
use super::measure::{Placement, Rect};
use super::palette::{Field, GRAPHIC_CONTRAST, Reading, Wash};
use super::sign;

/// The width of the contour VS-05 puts on a pale field's mark, in logical
/// pixels: one hairline, the same in every colour mode.
const OUTLINE: f32 = 1.;

/// How strong each of the trail's bands is, nearest first, as the alpha byte of
/// the plate's own edge colour: a smear of the edge, never a second picture.
const FADE: [u32; 4] = [0x4a, 0x30, 0x1c, 0x0e];

/// What the painter takes from the window: how the session's material is
/// coloured, the two faces the display list's parts are drawn in, the size every
/// part is shaped at, and the theme its text is drawn from.
pub(crate) struct Ink<'a> {
    /// Whether the treatment carries its own dye, neutral values or one hue
    /// (PRD §15).
    pub(crate) color_mode: ColorMode,
    /// The face the host, the ordinal, the code and the initials are drawn in.
    pub(crate) mono: &'a FontConfig,
    /// The face the project line is drawn in.
    pub(crate) project: &'a FontConfig,
    /// The size every part is shaped at, which the measure step measured at.
    pub(crate) text_size: f32,
    /// The theme the text takes its colours from, and the accent a theme tint
    /// means.
    pub(crate) theme: &'a Theme,
    /// Whether the plate takes the theme's own opaque surface instead of the
    /// session's material: MT-02's last step, when the corner cannot afford the
    /// dye it would have to composite.
    pub(crate) opaque: bool,
    /// Where a tinted treatment's hue comes from.
    pub(crate) tint: Tint,
    /// Whether the treatment's own motion runs: an agent that is working, in
    /// the window the reader is looking at, at a cadence that still animates
    /// (ID-05, MT-02). Orrery's satellite, Silk's ribbon, Sprite's creature,
    /// Pennant's sheen, Punchcard's read head, Relief's ring, Departures'
    /// lamps, Waterfall's playhead, Truss's pitch, Rose Window's facets,
    /// Cassette's teeth, International's knockout, Broadside's paper wedge,
    /// Confetti's motif, Afterimage's checker field, Interchange's marker,
    /// Flyback's sweep hand, Contact Sheet's glint, Patchbay's chasing lamps,
    /// Phase Portrait's moving point, Herbarium's sprig, Breakwater's
    /// foreground sea, Bower's medallions, Gold Seam's diagonal glint, Fair
    /// Isle's bright stitch, Cut & Paste's underline, Palace's chasing bulbs
    /// Raster Rush's scrolling grid and glint, WindowShade's activity light,
    /// Workbench's busy wheel, Tracker's three-bar meter, Professional's signal
    /// bars, Pinstripe's barber pole, Workplace's pointer, Photon's activity
    /// bars, Inspector's status light, Ready's block cursor, Border Load's
    /// loading border, Green Desk's drive light, Filer's scroll thumb and One
    /// Bit's watch hand read it; Callsign, Waybill, Ex Libris and Gridline are
    /// frozen.
    pub(crate) animates: bool,
}

/// The badge, drawn in the box MT-01's handoff cuts the plate to, or in the
/// rectangle the measure step returned when nothing is travelling. It is the one
/// stateful control AX-01 exposes to the accessibility tree; the window gives it
/// its action and its place in the chrome's keyboard stops.
pub(crate) fn badge(
    placement: &Placement,
    clip: Option<Rect>,
    trail: &[Rect],
    ink: &Ink<'_>,
) -> Stateful<Div> {
    let display = &placement.display;
    let style = Style::of(display.commit.art.treatment);
    let metrics = style.metrics(display.density);
    let rect = placement.rect;
    // The box the plate is cut to. The handoff grows and folds the shape around
    // the anchor both plates share, so the words keep the plate's own geometry
    // and are pinned to that anchor: a growing plate reveals the plate around
    // them instead of stretching them, and a shrinking one loses them from the
    // left, where the folded tab's initials never are.
    let plate = clip.unwrap_or(rect);
    let reading = reading(placement, ink);
    let ground = reading.ground;
    let edge = reading.edge;
    let body = match style {
        Style::Callsign => callsign_body(placement, metrics, reading, ink, plate),
        Style::Waybill => super::waybill::body(placement, metrics, reading, ink, plate),
        Style::Orrery => super::orrery::body(placement, metrics, reading, ink, plate),
        Style::Sprite => super::sprite::body(placement, metrics, reading, ink, plate),
        Style::Silk => super::silk::body(placement, metrics, reading, ink, plate),
        Style::Pennant => super::pennant::body(placement, metrics, reading, ink, plate),
        Style::Punchcard => super::punchcard::body(placement, metrics, reading, ink, plate),
        Style::Relief => super::relief::body(placement, metrics, reading, ink, plate),
        Style::Departures => super::departures::body(placement, metrics, reading, ink, plate),
        Style::Waterfall => super::waterfall::body(placement, metrics, reading, ink, plate),
        Style::ExLibris => super::exlibris::body(placement, metrics, reading, ink, plate),
        Style::Gridline => super::gridline::body(placement, metrics, reading, ink, plate),
        Style::Truss => super::truss::body(placement, metrics, reading, ink, plate),
        Style::RoseWindow => super::rosewindow::body(placement, metrics, reading, ink, plate),
        Style::Cassette => super::cassette::body(placement, metrics, reading, ink, plate),
        Style::Primary => super::primary::body(placement, metrics, reading, ink, plate),
        Style::International => super::international::body(placement, metrics, reading, ink, plate),
        Style::Broadside => super::broadside::body(placement, metrics, reading, ink, plate),
        Style::Confetti => super::confetti::body(placement, metrics, reading, ink, plate),
        Style::Afterimage => super::afterimage::body(placement, metrics, reading, ink, plate),
        Style::Interchange => super::interchange::body(placement, metrics, reading, ink, plate),
        Style::Flyback => super::flyback::body(placement, metrics, reading, ink, plate),
        Style::ContactSheet => super::contactsheet::body(placement, metrics, reading, ink, plate),
        Style::Patchbay => super::patchbay::body(placement, metrics, reading, ink, plate),
        Style::PhasePortrait => super::phaseportrait::body(placement, metrics, reading, ink, plate),
        Style::Herbarium => super::herbarium::body(placement, metrics, reading, ink, plate),
        Style::Breakwater => super::breakwater::body(placement, metrics, reading, ink, plate),
        Style::Bower => super::bower::body(placement, metrics, reading, ink, plate),
        Style::GoldSeam => super::goldseam::body(placement, metrics, reading, ink, plate),
        Style::FairIsle => super::fairisle::body(placement, metrics, reading, ink, plate),
        Style::Float => super::float::body(placement, metrics, reading, ink, plate),
        Style::CutPaste => super::cutpaste::body(placement, metrics, reading, ink, plate),
        Style::Palace => super::palace::body(placement, metrics, reading, ink, plate),
        Style::TwoPass => super::twopass::body(placement, metrics, reading, ink, plate),
        Style::RasterRush => super::rasterrush::body(placement, metrics, reading, ink, plate),
        Style::WindowShade => super::windowshade::body(placement, metrics, reading, ink, plate),
        Style::NetworkNeighbor => {
            super::networkneighbor::body(placement, metrics, reading, ink, plate)
        }
        Style::Workbench => super::workbench::body(placement, metrics, reading, ink, plate),
        Style::Tracker => super::tracker::body(placement, metrics, reading, ink, plate),
        Style::Pinstripe => super::pinstripe::body(placement, metrics, reading, ink, plate),
        Style::Professional => super::professional::body(placement, metrics, reading, ink, plate),
        Style::Workplace => super::workplace::body(placement, metrics, reading, ink, plate),
        Style::Photon => super::photon::body(placement, metrics, reading, ink, plate),
        Style::Inspector => super::inspector::body(placement, metrics, reading, ink, plate),
        Style::Ready => super::ready::body(placement, metrics, reading, ink, plate),
        Style::BorderLoad => super::borderload::body(placement, metrics, reading, ink, plate),
        Style::GreenDesk => super::greendesk::body(placement, metrics, reading, ink, plate),
        Style::Filer => super::filer::body(placement, metrics, reading, ink, plate),
        Style::OneBit => super::onebit::body(placement, metrics, reading, ink, plate),
    };
    // A treatment whose plate is not the plain rounded box draws its own
    // outline and fill in its body: Sprite's stepped chassis, Pennant's
    // notched flag plate, Punchcard's cut-corner card, Gridline's cut leading
    // edge, International's square plate, Broadside's clipped `.folio.t17`
    // plate, Bower's clipped `.folio.t27` plate, Gold Seam's clipped
    // `.folio.t28` plate, Cut & Paste's clipped `.folio.t31` plate, Palace's
    // clipped `.folio.t32` plate and Photon's rounded gradient plate in both
    // densities.
    let own_plate = match style {
        Style::Sprite
        | Style::Pennant
        | Style::Punchcard
        | Style::Gridline
        | Style::Broadside
        | Style::International
        | Style::Bower
        | Style::GoldSeam
        | Style::CutPaste
        | Style::Palace => display.density == Density::Expanded,
        Style::Photon => true,
        _ => false,
    };
    let badge = div()
        .id("identity-badge")
        .debug_selector(|| "identity-badge".into())
        .absolute()
        .left(px(plate.left))
        .top(px(plate.top))
        .w(px(plate.width()))
        .h(px(plate.height()))
        .overflow_hidden();
    // The own-plate treatments draw their fill and outline in their body;
    // every other plate is the rounded box the measure step gave it.
    let badge = if own_plate {
        badge
    } else {
        badge
            .rounded_tl(px(metrics.corners_left))
            .rounded_tr(px(metrics.corners_right))
            .rounded_bl(px(metrics.corners_left))
            .rounded_br(px(metrics.corners_bottom_right))
            .border_1()
            .border_color(rgb(edge))
            .bg(rgb(ground))
    };
    badge.children(smeared(trail, plate, edge)).child(body)
}

/// The Callsign body inside the plate: the 24-sign mark in its opaque stock
/// box, leading the column that carries the project line and the fitted list.
fn callsign_body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let mark = mark(
        metrics.mark,
        crate::config::corners::SMALL,
        Mark {
            sign: display.commit.slot.map(|slot| slot.sign),
            stock: reading.stock,
            dye: reading.mark,
            contour: reading.contour,
            outlined: display.density == Density::Expanded
                && !crate::caption::dark(ink.theme)
                && !reading.plain,
            mask: placement.mask,
        },
    );
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| part_of(part.role, &part.shaped(), reading, ink)),
    );
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .child(project_line(project, reading, ink))
            .child(line),
        None => div().flex().child(line),
    };
    let contents = div().flex().items_center().gap(px(metrics.mark_gap));
    let contents = if display.rtl {
        contents.child(column).child(mark)
    } else {
        contents.child(mark).child(column)
    };
    div()
        .absolute()
        .left(px(rect.left - plate.left))
        .top(px(rect.top - plate.top))
        .w(px(rect.width()))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .px(px(metrics.inset))
        .child(contents)
        .into_any_element()
}

/// The moving edge's trail (MT-02's first decoration): the shape's leading edges
/// at the instants just past, drawn faintly inside the plate, nearest first. A
/// sample the plate no longer covers — a fold's larger shape — draws nothing.
fn smeared(trail: &[Rect], plate: Rect, edge: u32) -> Vec<AnyElement> {
    let mut marks = Vec::new();
    for (age, sample) in trail.iter().enumerate() {
        let left = sample.left - plate.left;
        let top = sample.top - plate.top;
        let bottom = sample.bottom - plate.top;
        let right = sample.right - plate.left;
        let spread = FADE.get(age).copied().unwrap_or(0);
        if spread == 0 || left < 0. || top < 0. || right > plate.width() || bottom > plate.height()
        {
            continue;
        }
        marks.push(band(left, top, 0., bottom - top, edge, spread));
        marks.push(band(left, bottom - 1., right - left, 1., edge, spread));
    }
    marks
}

/// One band of the trail: a rectangle `x` and `y` into the plate, `width` by
/// `height`, in `edge` at `alpha`.
fn band(x: f32, y: f32, width: f32, height: f32, edge: u32, alpha: u32) -> AnyElement {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(width))
        .h(px(height))
        .bg(rgba((edge << 8) | alpha))
        .into_any_element()
}

/// The final colours the badge paints with for `placement`, after AX-02's
/// backing-first contrast adjustment.
pub(crate) fn reading(placement: &Placement, ink: &Ink<'_>) -> Reading {
    let field = field(placement, ink);
    Reading::of(wash(placement, ink, field), field, ink.theme)
}

/// The field the treatment's plate stands on: Orrery, Sprite, Relief,
/// Departures, Waterfall, Rose Window, Flyback, Contact Sheet, Interchange,
/// Phase Portrait, Herbarium and Gold Seam always draw their dark plate (PRD
/// §28, §29, §33, §34, §35,
/// §39: the Atlas `newInk` `dark` for `k = 13` is in `[7,8,9,13]`, true in both
/// themes; PRD §47: the Atlas `volumeInk` for `k = 21` reads `lum(#101d29) <
/// .32`, so its stock is dark in both themes; PRD §48: the film stock
/// `#211e20` is dark; PRD §46: the Atlas `volumeInk` for `k = 20` reads
/// `lum(#101a29) < .32`; PRD §50: `lum(#071b18) < .32` for `k = 24`; PRD §51:
/// `lum(#063a8a) < .32` for `k = 25`; PRD §54: `lum(#163531) < .32` for
/// `k = 28`);
/// Punchcard always draws its warm stock card on a pale field (PRD §32);
/// Gridline always draws its off-white stock (PRD §37; the Atlas `newInk`
/// `dark` is false for `k = 11` in both themes); Cassette always draws its
/// pale stock (PRD §40; the Atlas `newInk` `dark` is false for `k = 14` in
/// both themes); Primary always draws its pale study (PRD §41); Broadside
/// always draws its pale printed stock (the Atlas `volumeInk` paper `#f3e8c8`
/// for `k = 17` has luminance 0.63, so `dark` is false in both themes);
/// Confetti draws its light paper field and Full-colour parity pastel in both
/// themes (PRD §44); Afterimage always draws its lightly dyed paper (PRD §45);
/// Patchbay always draws its pale plate (PRD §49); Breakwater always draws its
/// pale woodblock stock (PRD §52; the Atlas `volumeInk` `k = 26` reads
/// `lum(#f4e9cd) > .32`); Fair Isle always draws its dark knitted stock
/// (D3.30; the Atlas `volumeInk` `k = 29` reads `lum(#8a1e32) < .32`);
/// Cut & Paste always draws its pale torn paper (PRD §57; the Atlas
/// `volumeInk` `k = 31` reads `lum(#eeeada) > .32`); Palace always draws its
/// dark marquee stock (D3.33; the Atlas `volumeInk` `k = 32` reads
/// `lum(#211c27) < .32`); Raster Rush always draws its dark demoscene stock
/// (D3.35; the Atlas `volumeInk` `k = 34` reads `lum(#160f37) < .32`);
/// WindowShade always draws its pale dyed platinum field (D3.36; the Atlas
/// `vintageArt` `i = 0` remaps its `#cecece` through a light body in both
/// themes); Workbench always draws its dark dyed drawer (D3.38; the Atlas
/// `vintageArt` `i = 2` remaps its `#0055aa` to a dark body in both themes);
/// Tracker always draws its pale dyed document (D4.39; the Atlas `vintageArt`
/// `i = 3` remaps its `#d8d8d8` through a light body in both themes); Pinstripe
/// always draws its pale pinstriped sheet (D3.40; the Atlas
/// `vintageArt` `i = 4` remaps its `#e7eef5` mid stop through a light body in
/// both themes); Professional always draws its pale dyed warm gray chassis
/// (D4.41; the Atlas `vintageArt` `i = 5` remaps its `#d4d0c8` through a light
/// body in both themes, and the branch keeps the host on a white document);
/// Workplace always draws its pale dyed chassis field (D4.42; the Atlas
/// `vintageArt` `i = 6` remaps its `#cccccc` through a light body in both
/// themes); Photon its pale console field (D4.43; the Atlas `vintageArt`
/// `i = 7` remaps its `#d6d8de` through a light body in both themes); Inspector
/// always draws its black inspector panel (Atlas `vintageArt` `i = 8` paints
/// `#101010` in both themes); Ready always draws its dark BASIC screen (PRD
/// §71; the Atlas `vintageArt` `i = 10` screen `a = #3933a5` maps below 0.5
/// luminance for every dye in every mode and tint); Border Load always draws on
/// its black loading border (PRD §72; the Atlas `vintageArt` `i = 11` ground
/// `Z = #000000` maps to black in every dye, mode and tint); Green Desk always
/// draws on its dyed white file window (PRD §73; the Atlas `vintageArt`
/// `i = 12` dyed white `mix(dye, white, .83)` maps light for every dye in
/// every mode and tint); Filer always draws on its white directory (PRD §74; the
/// Atlas `vintageArt` `i = 13` is in neither special list, so its `L = #ffffff`
/// keeps its own white in every dye, mode and tint); and
/// Callsign, Waybill, Silk, Pennant, Ex Libris and
/// Truss keep the polarity of the interface (PRD §36: Ex Libris draws on book
/// paper in a light theme and on its deep ground in a dark one; PRD §38: the
/// Atlas `newInk` `dark` for `k = 12` is `theme === 1`).
fn field(placement: &Placement, ink: &Ink<'_>) -> Field {
    match Style::of(placement.display.commit.art.treatment) {
        Style::Orrery
        | Style::Sprite
        | Style::Relief
        | Style::Departures
        | Style::Waterfall
        | Style::RoseWindow
        | Style::Flyback
        | Style::ContactSheet
        | Style::Interchange
        | Style::PhasePortrait
        | Style::Herbarium
        | Style::Bower
        | Style::GoldSeam
        | Style::FairIsle
        | Style::Palace
        | Style::RasterRush
        | Style::Workbench
        | Style::Inspector
        | Style::Ready
        | Style::BorderLoad => Field::Deep,
        Style::Punchcard
        | Style::Gridline
        | Style::Cassette
        | Style::Primary
        | Style::International
        | Style::Broadside
        | Style::Confetti
        | Style::Afterimage
        | Style::Patchbay
        | Style::Breakwater
        | Style::CutPaste
        | Style::TwoPass
        | Style::Float
        | Style::WindowShade
        | Style::NetworkNeighbor
        | Style::Tracker
        | Style::Pinstripe
        | Style::Professional
        | Style::Workplace
        | Style::Photon
        | Style::GreenDesk
        | Style::Filer
        | Style::OneBit => Field::Pale,
        Style::Callsign
        | Style::Waybill
        | Style::Silk
        | Style::Pennant
        | Style::ExLibris
        | Style::Truss => Field::of(crate::caption::dark(ink.theme)),
    }
}

/// The session's material for the accepted slot, or `None` when the workspace
/// holds every slot and the badge keeps the theme's own plate.
fn wash(placement: &Placement, ink: &Ink<'_>, field: Field) -> Option<Wash> {
    // MT-02's last step: the session's material goes and the theme's own opaque
    // plate stands in, which is the same substitute VS-06 states for a blur the
    // window cannot draw.
    if ink.opaque {
        return None;
    }
    let slot = placement.display.commit.slot?;
    let wash = Wash::of(
        slot.dye,
        ink.color_mode,
        field,
        ink.tint,
        ink.theme.primary(),
    )?;
    let style = Style::of(placement.display.commit.art.treatment);
    if let Some(stocked) = vintage_stock(style, wash, ink) {
        return Some(stocked);
    }
    Some(match style {
        Style::Punchcard => super::punchcard::stock(wash, ink.color_mode),
        Style::ExLibris => super::exlibris::stock(wash, ink.color_mode, field),
        Style::Gridline => super::gridline::stock(wash, ink.color_mode, field),
        Style::Truss => super::truss::stock(wash, ink.color_mode, field),
        Style::Cassette => super::cassette::stock(wash, ink.color_mode),
        Style::Primary => {
            super::primary::stock(wash, ink.color_mode, field, crate::caption::dark(ink.theme))
        }
        Style::Broadside => super::broadside::stock(wash, ink.color_mode),
        Style::International => {
            super::international::stock(wash, ink.color_mode, crate::caption::dark(ink.theme))
        }
        Style::Confetti => super::confetti::stock(
            wash,
            ink.color_mode,
            super::confetti::hue(ink.tint, ink.theme.primary()),
        ),
        Style::Afterimage => super::afterimage::stock(wash, ink.color_mode),
        Style::Flyback => super::flyback::stock(wash, ink.color_mode, field),
        Style::ContactSheet => super::contactsheet::stock(wash, ink.color_mode),
        Style::Interchange => {
            super::interchange::stock(wash, ink.color_mode, crate::caption::dark(ink.theme))
        }
        Style::Patchbay => super::patchbay::stock(wash, ink.color_mode, field),
        Style::PhasePortrait => super::phaseportrait::stock(
            wash,
            ink.color_mode,
            field,
            crate::caption::dark(ink.theme),
        ),
        Style::Herbarium => super::herbarium::stock(wash, ink.color_mode, field),
        Style::Breakwater => super::breakwater::stock(wash, ink.color_mode, field),
        Style::Bower => super::bower::stock(wash, ink.color_mode),
        Style::GoldSeam => super::goldseam::stock(wash, ink.color_mode, field),
        Style::FairIsle => super::fairisle::stock(wash, ink.color_mode, field),
        Style::Float => {
            super::float::stock(wash, ink.color_mode, field, crate::caption::dark(ink.theme))
        }
        Style::CutPaste => super::cutpaste::stock(wash, ink.color_mode, field),
        Style::Palace => super::palace::stock(wash, ink.color_mode, field),
        Style::TwoPass => super::twopass::stock(wash, ink.color_mode, field),
        Style::RasterRush => super::rasterrush::stock(wash, ink.color_mode, field),
        _ => wash,
    })
}

/// The vintage studies' and the D4 treatments' `stock`: each maps the session's
/// dye through its own branch's `hue` and mode, so a monochrome plate carries
/// no hue and a tinted one stays on its hue (VS-06). Split from [`wash`] so
/// neither match grows past the line ceiling as the treatments land.
fn vintage_stock(style: Style, wash: Wash, ink: &Ink<'_>) -> Option<Wash> {
    Some(match style {
        Style::NetworkNeighbor => super::networkneighbor::stock(
            wash,
            ink.color_mode,
            super::networkneighbor::hue(ink.tint, ink.theme),
        ),
        Style::WindowShade => super::windowshade::stock(
            wash,
            ink.color_mode,
            super::windowshade::hue(ink.tint, ink.theme),
        ),
        Style::Workbench => super::workbench::stock(
            wash,
            ink.color_mode,
            super::workbench::hue(ink.tint, ink.theme),
        ),
        Style::Tracker => super::tracker::stock(
            wash,
            ink.color_mode,
            super::tracker::hue(ink.tint, ink.theme),
        ),
        Style::Pinstripe => super::pinstripe::stock(
            wash,
            ink.color_mode,
            super::pinstripe::hue(ink.tint, ink.theme),
        ),
        Style::Professional => super::professional::stock(
            wash,
            ink.color_mode,
            super::professional::hue(ink.tint, ink.theme),
        ),
        Style::Workplace => super::workplace::stock(
            wash,
            ink.color_mode,
            super::workplace::hue(ink.tint, ink.theme),
        ),
        Style::Photon => super::photon::stock(
            wash,
            ink.color_mode,
            super::photon::hue(ink.tint, ink.theme),
        ),
        Style::Inspector => super::inspector::stock(
            wash,
            ink.color_mode,
            super::inspector::hue(ink.tint, ink.theme),
        ),
        Style::Ready => {
            super::ready::stock(wash, ink.color_mode, super::ready::hue(ink.tint, ink.theme))
        }
        Style::BorderLoad => super::borderload::stock(
            wash,
            ink.color_mode,
            super::borderload::hue(ink.tint, ink.theme),
        ),
        Style::GreenDesk => super::greendesk::stock(
            wash,
            ink.color_mode,
            super::greendesk::hue(ink.tint, ink.theme),
        ),
        Style::Filer => {
            super::filer::stock(wash, ink.color_mode, super::filer::hue(ink.tint, ink.theme))
        }
        Style::OneBit => super::onebit::stock(
            wash,
            ink.color_mode,
            super::onebit::hue(ink.tint, ink.theme),
        ),
        _ => return None,
    })
}

/// What a mark is drawn from: the sign the accepted slot indexes, the colours it
/// takes, whether the pale-field outline is drawn and where the sign's mask sits
/// on screen. Every surface that draws the mark — the corner plate, a toast —
/// fills one in and calls [`mark`], so all of them draw one mark.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mark {
    /// The sign the accepted slot indexes, `None` when the workspace holds every
    /// slot and the caller keeps its static fallback art.
    pub(crate) sign: Option<u8>,
    /// The opaque stock inside the mark box.
    pub(crate) stock: u32,
    /// The session's dye on the silhouette.
    pub(crate) dye: u32,
    /// The outline a pale field draws when [`Mark::outlined`] is set.
    pub(crate) contour: u32,
    /// Whether the pale-field outline is drawn: the expanded mark on a pale
    /// field, never in high contrast (VS-05, AX-02).
    pub(crate) outlined: bool,
    /// Where the sign's mask sits, in the window's own coordinates.
    pub(crate) mask: Rect,
}

/// The mark: `size` pixels square with a `corners` radius — the app's small
/// corner radius rather than a pill, because the box clips the sign and a
/// rounder corner would cut the artwork's own corners — the sign `accent` names
/// in its dye on its stock.
pub(crate) fn mark(size: f32, corners: f32, accent: Mark) -> Div {
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .flex_none()
        .w(px(size))
        .h(px(size))
        .rounded(px(corners))
        .overflow_hidden()
        .bg(rgb(accent.stock));
    let Some(sign) = accent.sign else {
        return box_;
    };
    box_.child(
        div()
            .debug_selector(|| "identity-sign".into())
            .absolute()
            .size_full()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let painter = window.window_handle().window_id().as_u64();
                        let mask = mask_at(bounds, accent.mask);
                        if let Some(path) = sign::filled(painter, sign, mask) {
                            window.paint_path(path, rgb(accent.dye));
                        }
                        if accent.outlined
                            && let Some(path) = sign::outlined(painter, sign, mask, OUTLINE)
                        {
                            window.paint_path(path, rgb(accent.contour));
                        }
                    },
                )
                .absolute()
                .size_full(),
            ),
    )
}

/// The mark's box as the canvas at `bounds` draws it. A GPUI path is painted in
/// the window's own coordinates, and the badge hangs at the focused pane's
/// corner rather than at the window's, so the sign is fitted to the box the
/// canvas actually covers instead of to the pane's corner of the frame (LY-01).
pub(super) fn mask_at(bounds: Bounds<Pixels>, mask: Rect) -> Rect {
    Rect::new(
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        mask.width(),
        mask.height(),
    )
}

/// One part of the display list, in the face its fact is drawn in: the host and
/// the code quieter than the ordinal and the initials, both at AX-02's text
/// contrast over the plate they sit on.
pub(super) fn part_of(role: Role, content: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let colour = role_colour(role, reading);
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(ink.text_size))
        .text_font(ink.mono)
        // `text_font` sets family and fallbacks only; the configured weight is
        // what LY-01 measured this role at.
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(content))
        .into_any_element()
}

/// The ink `role` takes in `reading`: the host and code quieter than the
/// ordinal, the initials and the project line, both at AX-02's text contrast
/// over the plate they sit on. Every painter that draws a part of a display list
/// reads its colour here, so the roles keep one map.
pub(super) fn role_colour(role: Role, reading: Reading) -> u32 {
    match role {
        Role::Code | Role::Host => reading.muted,
        Role::Initials | Role::Ordinal | Role::Project => reading.text,
    }
}

/// The project line the expanded plate draws above its host, semibold in the
/// face the project is configured in (PRD §26).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(ink.text_size))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// The focus outline AX-01 asks for: two bands painted *outside* the plate and
/// every custom mask, both at [`GRAPHIC_CONTRAST`] over the plate's ground and
/// the theme's own background, so the keyboard's place never hides in a fill.
pub(crate) fn focus_ring(theme: &Theme, ground: u32) -> Vec<BoxShadow> {
    let accent = contrast_ink(
        theme.primary(),
        &[ground, theme.background],
        GRAPHIC_CONTRAST,
    );
    let edge = contrast_ink(
        theme.text_on(accent),
        &[accent, ground, theme.background],
        GRAPHIC_CONTRAST,
    );
    [(edge, 4.), (accent, 2.)]
        .into_iter()
        .map(|(color, width)| BoxShadow {
            color: rgb(color).into(),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(width),
            inset: false,
        })
        .collect()
}

/// The debug selector one part of a display list is read back by.
pub(super) fn selector(role: Role) -> &'static str {
    match role {
        Role::Code => "identity-code",
        Role::Host => "identity-host",
        Role::Initials => "identity-initials",
        Role::Ordinal => "identity-ordinal",
        Role::Project => "identity-project",
    }
}
