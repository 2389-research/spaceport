// ABOUTME: The mark box each treatment's art is clipped to, and the placement that carries it.
// ABOUTME: Moved verbatim from measure.rs so the module stays under the 1000-line limit.

//! Which box each style's art is clipped to at each density ([`mask_of`]), and
//! the [`Placement`] that carries the fitted list, the plate and that box. Every
//! function here is the one `measure.rs` carried before the split, moved without
//! change; the fitting and the placement ladder stay in [`super`].

use super::*;

/// The placement of `display` on `rect`: Callsign's mark box centered on the
/// side the interface reads from, Waybill's punched symbol box placed in the
/// expanded ticket's host row, Orrery's globe and its folded tab's orb box,
/// Sprite's creature zone and its folded tab's art box, Silk's ribbon canvas
/// and the tab's 22 px art box, Pennant's flag box and its 26 px tab flag,
/// Punchcard's own card and its tab's 26 px hole patch, Relief's map box and
/// its tab's 23 px map box, Departures' board and its tab's 26 px departure
/// box, Waterfall's spectrum plate and its tab's 26 px spectrum box, Ex
/// Libris's bookplate and its tab's 26 px seal box, Gridline's racing plate
/// and its tab's 26 px grid box, Truss's exploded axonometric and its tab's
/// 26 px diamond box, Rose Window's stained-glass plate and its tab's 26 px
/// rosette box, Cassette's tape plate and its tab's 26 px reel box, Primary's
/// plate and its tab's 26 px study box, Broadside's Constructivist plate and
/// its tab's 26 px shard box, Confetti's Memphis plate and its tab's 26 px
/// motif box, Afterimage's op-art plate and its tab's 28 px checker box,
/// Interchange's wayfinding plate and its tab's 26 px sign box on the 28-unit
/// mini canvas, Flyback's chronograph plate and its tab's 26 px watch box,
/// Contact Sheet's film plate and its tab's 26 px landscape box, Patchbay's
/// modular plate and its tab's 26 px socket box, Phase Portrait's
/// oscilloscope plate and its tab's 26 px scope box, Herbarium's botanical
/// plate and its tab's 26 px botanical box, Breakwater's woodblock plate and
/// its tab's 26 px canvas box, Bower's Arts and Crafts plate and its tab's
/// 26 px flower box, Fair Isle's knitted plate and its tab's 26 px canvas box,
/// Inspector's 345 × 98 plate and 25 × 26 tile box, Border Load's 366 × 104
/// plate inside its 1 px outline and 26 px pet box, Green Desk's 361 × 108
/// plate inside its 1 px outline and 26 px object box, Filer's 377 × 103 plate
/// inside its 1 px outline and 23 × 28 object bevel, or One Bit's 327 × 96 plate
/// inside its 1 px outline and 23 × 20 title well, which stay on the physical
/// left in every locale (PRD §27–§55, §71–§75).
pub(super) fn placed(display: Display, metrics: Metrics, rect: Rect, text_size: f32) -> Placement {
    let mask = mask_of(&display, metrics, rect, text_size);
    Placement {
        display,
        mask,
        rect,
    }
}

/// The box the badge's art is clipped to for `display` on `rect`: the same
/// per-treatment choices [`placed`] documents, split out so neither function
/// grows past the line ceiling as the treatments land.
fn mask_of(display: &Display, metrics: Metrics, rect: Rect, text_size: f32) -> Rect {
    match (Style::of(display.commit.art.treatment), display.density) {
        (Style::Waybill, Density::Expanded) => waybill_box(display, metrics, rect, text_size),
        (Style::Orrery, Density::Expanded) => orrery_box(display, rect),
        (Style::Orrery, Density::Tab) => orrery::tab_orb_box(rect, metrics),
        (Style::Sprite, Density::Expanded) => sprite::art_box(rect),
        (Style::Sprite, Density::Tab) => sprite::tab_art_box(rect, metrics),
        (Style::Silk, Density::Expanded) => silk::ribbon_box(rect),
        (Style::Silk, Density::Tab) => silk::tab_ribbon_box(rect, metrics),
        (Style::Pennant, Density::Expanded) => pennant::flag_box(rect),
        (Style::Pennant, Density::Tab) => pennant::tab_flag_box(rect, metrics),
        (Style::Punchcard, Density::Expanded) => punchcard::card_box(rect),
        (Style::Punchcard, Density::Tab) => punchcard::tab_box(rect, metrics),
        (Style::Relief, Density::Expanded) => relief::map_box(rect),
        (Style::Relief, Density::Tab) => relief::tab_map_box(rect, metrics),
        (Style::Departures, Density::Expanded) => departures::art_box(rect),
        (Style::Departures, Density::Tab) => departures::tab_box(rect, metrics),
        (Style::Waterfall, Density::Expanded) => waterfall::art_box(rect),
        (Style::Waterfall, Density::Tab) => waterfall::tab_box(rect, metrics),
        (Style::ExLibris, Density::Expanded) => exlibris::art_box(rect),
        (Style::ExLibris, Density::Tab) => exlibris::tab_box(rect, metrics),
        (Style::Gridline, Density::Expanded) => gridline::art_box(rect),
        (Style::Gridline, Density::Tab) => gridline::tab_box(rect, metrics),
        (Style::Truss, Density::Expanded) => truss::art_box(rect),
        (Style::Truss, Density::Tab) => truss::tab_box(rect, metrics),
        (Style::RoseWindow, Density::Expanded) => rosewindow::art_box(rect),
        (Style::RoseWindow, Density::Tab) => rosewindow::tab_box(rect, metrics),
        (Style::Cassette, Density::Expanded) => cassette::art_box(rect),
        (Style::Cassette, Density::Tab) => cassette::tab_box(rect, metrics),
        (Style::Primary, Density::Expanded) => primary::art_box(rect),
        (Style::Primary, Density::Tab) => primary::tab_box(rect, metrics),
        (Style::Broadside, Density::Expanded) => broadside::art_box(rect),
        (Style::Broadside, Density::Tab) => broadside::tab_box(rect, metrics),
        (Style::Confetti, Density::Expanded) => confetti::art_box(rect),
        (Style::Confetti, Density::Tab) => confetti::tab_box(rect, metrics),
        (Style::Afterimage, Density::Expanded) => afterimage::art_box(rect),
        (Style::Afterimage, Density::Tab) => afterimage::tab_box(rect, metrics),
        (Style::Interchange, Density::Expanded) => interchange::art_box(rect),
        (Style::Interchange, Density::Tab) => interchange::tab_box(rect, metrics),
        (Style::Flyback, Density::Expanded) => flyback::art_box(rect),
        (Style::Flyback, Density::Tab) => flyback::tab_box(rect, metrics),
        (Style::ContactSheet, Density::Expanded) => contactsheet::art_box(rect),
        (Style::ContactSheet, Density::Tab) => contactsheet::tab_box(rect, metrics),
        (Style::Patchbay, Density::Expanded) => patchbay::art_box(rect),
        (Style::Patchbay, Density::Tab) => patchbay::tab_box(rect, metrics),
        (Style::PhasePortrait, Density::Expanded) => phaseportrait::art_box(rect),
        (Style::PhasePortrait, Density::Tab) => phaseportrait::tab_box(rect, metrics),
        (Style::Herbarium, Density::Expanded) => herbarium::art_box(rect),
        (Style::Herbarium, Density::Tab) => herbarium::tab_box(rect, metrics),
        (Style::Breakwater, Density::Expanded) => breakwater::art_box(rect),
        (Style::Breakwater, Density::Tab) => breakwater::tab_box(rect, metrics),
        (Style::GoldSeam, Density::Expanded) => goldseam::art_box(rect),
        (Style::GoldSeam, Density::Tab) => goldseam::tab_box(rect, metrics),
        (Style::Palace, Density::Expanded) => palace::art_box(rect),
        (Style::Palace, Density::Tab) => palace::tab_box(rect, metrics),
        (Style::TwoPass, Density::Expanded) => twopass::art_box(rect),
        (Style::TwoPass, Density::Tab) => twopass::tab_box(rect, metrics),
        (Style::Float, Density::Expanded) => crate::identity::float::art_box(rect),
        (Style::Float, Density::Tab) => crate::identity::float::tab_box(rect, metrics),
        (Style::FairIsle, Density::Expanded) => fairisle::art_box(rect),
        (Style::FairIsle, Density::Tab) => fairisle::tab_box(rect, metrics),
        (Style::RasterRush, Density::Expanded) => rasterrush::art_box(rect),
        (Style::RasterRush, Density::Tab) => rasterrush::tab_box(rect, metrics),
        (Style::WindowShade, Density::Expanded) => windowshade::art_box(rect),
        (Style::WindowShade, Density::Tab) => windowshade::tab_box(rect, metrics),
        (Style::NetworkNeighbor, Density::Expanded) => networkneighbor::art_box(rect),
        (Style::NetworkNeighbor, Density::Tab) => networkneighbor::tab_box(rect, metrics),
        (Style::Workbench, Density::Expanded) => workbench::art_box(rect),
        (Style::Workbench, Density::Tab) => workbench::tab_box(rect, metrics),
        (Style::Tracker, Density::Expanded) => tracker::art_box(rect),
        (Style::Tracker, Density::Tab) => tracker::tab_box(rect, metrics),
        (Style::Photon, Density::Expanded) => photon::art_box(rect),
        (Style::Photon, Density::Tab) => photon::tab_box(rect, metrics),
        (Style::Pinstripe, Density::Expanded) => pinstripe::art_box(rect),
        (Style::Pinstripe, Density::Tab) => pinstripe::tab_box(rect, metrics),
        (Style::Professional, Density::Expanded) => professional::art_box(rect),
        (Style::Professional, Density::Tab) => professional::tab_box(rect, metrics),
        (Style::Workplace, Density::Expanded) => workplace::art_box(rect),
        (Style::Workplace, Density::Tab) => workplace::tab_box(rect, metrics),
        (Style::Inspector, Density::Expanded) => inspector::art_box(rect),
        (Style::Inspector, Density::Tab) => inspector::tab_box(rect, metrics),
        (Style::Ready, Density::Expanded) => ready::art_box(rect),
        (Style::Ready, Density::Tab) => ready::tab_box(rect, metrics),
        (Style::BorderLoad, Density::Expanded) => borderload::art_box(rect),
        (Style::BorderLoad, Density::Tab) => borderload::tab_box(rect, metrics),
        (Style::GreenDesk, Density::Expanded) => greendesk::art_box(rect),
        (Style::GreenDesk, Density::Tab) => greendesk::tab_box(rect, metrics),
        (Style::Filer, Density::Expanded) => filer::art_box(rect),
        (Style::Filer, Density::Tab) => filer::tab_box(rect, metrics),
        (Style::OneBit, Density::Expanded) => onebit::art_box(rect),
        (Style::OneBit, Density::Tab) => onebit::tab_box(rect, metrics),
        (Style::International, Density::Expanded) => international::art_box(rect),
        (Style::International, Density::Tab) => international::tab_box(rect, metrics),
        (Style::Bower, Density::Expanded) => bower::art_box(rect),
        (Style::Bower, Density::Tab) => bower::tab_box(rect, metrics),
        (Style::CutPaste, Density::Expanded) => cutpaste::art_box(rect),
        (Style::CutPaste, Density::Tab) => cutpaste::tab_box(rect, metrics),
        _ => default_mask(display.rtl, metrics, rect),
    }
}

/// Waybill's punched symbol box in the expanded ticket's host row.
fn waybill_box(display: &Display, metrics: Metrics, rect: Rect, text_size: f32) -> Rect {
    waybill::symbol_box(rect, metrics, text_size, display.rtl)
}

/// Orrery's ringed globe box in the expanded plate, sized by `C`.
fn orrery_box(display: &Display, rect: Rect) -> Rect {
    let cut = display.commit.art.inputs.map_or(0, |inputs| inputs.cut);
    orrery::orb_box(rect, cut)
}

/// The shared mark box for every style whose art this build does not draw: the
/// row's inset mark on the physical left, or the right under RTL, centred in
/// the row.
fn default_mask(rtl: bool, metrics: Metrics, rect: Rect) -> Rect {
    let lead = if rtl {
        rect.right - metrics.inset - metrics.mark
    } else {
        rect.left + metrics.inset
    };
    let top = rect.top + (metrics.height - metrics.mark) / 2.;
    Rect::new(lead, top, metrics.mark, metrics.mark)
}
