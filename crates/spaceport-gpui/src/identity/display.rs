// ABOUTME: The two display lists: one identity composed at the expanded plate and at the folded tab.
// ABOUTME: Carries the label, host, tab, suffix and art A2 and A3 resolved, so a size change repaints.

//! One identity is one composition at each of the two sizes the corner shows
//! (PRD VS-02), so the tab is never the expanded plate shrunk. The expanded
//! list draws the project line above a monospaced host and ordinal with the
//! mark beside them; the folded tab puts two initials in front of a compact
//! host, its ordinal and the pane's code on one line, with the mark's
//! silhouette leading (PRD §26).
//!
//! The two lists are the treatment's own: Callsign, Waybill, Orrery, Sprite,
//! Silk, Pennant, Punchcard, Relief, Departures, Waterfall, Ex Libris,
//! Gridline, Truss, Rose Window, Cassette, Primary, International, Broadside,
//! Confetti,
//! Afterimage, Interchange, Flyback, Contact Sheet, Patchbay, Phase Portrait,
//! Herbarium, Breakwater, Bower, Gold Seam, Fair Isle, Cut & Paste, Palace,
//! Raster Rush, WindowShade, Workbench, Tracker, Pinstripe, Professional,
//! Workplace, Photon, Inspector and Ready differ in geometry and art (PRD §26–§55,
//! §57–§58, §60–§61, §64–§66, §68, §71, D4.42) and
//! state the same facts in the same order, so the list a painter draws is
//! composed here once.
//!
//! Both lists read one [`Commit`] — the label ID-01 resolved, the suffix ID-02
//! allocated, the accepted slot and the owner — which A3 prepared. Nothing here
//! hashes, probes, allocates or compares labels, so a density change repaints
//! the same facts instead of resolving them a second time.
//!
//! Nothing here measures text either. [`measure`](super::measure) fits a list to
//! the room it has by measuring it, so a word that reads in one list is never
//! assumed to read in the other.

use spaceport_settings::Treatment;

use super::afterimage;
use super::bower;
use super::breakwater;
use super::broadside;
use super::cassette;
use super::confetti;
use super::contactsheet;
use super::cutpaste;
use super::departures;
use super::exlibris;
use super::fairisle;
use super::float;
use super::flyback;
use super::goldseam;
use super::gridline;
use super::herbarium;
use super::inspector;
use super::interchange;
use super::international;
use super::networkneighbor;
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

/// The geometry the expanded plate draws at: 283 × 78, a 14 px inset, 13 px
/// corners and a 49 px mark (PRD §26).
const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 13.,
    corners_left: 13.,
    corners_right: 13.,
    gap: 4.,
    height: 78.,
    inset: 14.,
    mark: 49.,
    mark_gap: 10.,
    narrowest: 283.,
    width: 283.,
    widest: 283.,
};

/// The geometry the folded tab draws at: 148 × 32, growing to 240 and
/// tightening to 112, with the 19 px silhouette in front of the initials (PRD
/// §26, LY-01). The 8 px corners are the app's control radius.
const TAB: Metrics = Metrics {
    corners_bottom_right: crate::config::corners::CONTROL,
    corners_left: crate::config::corners::CONTROL,
    corners_right: crate::config::corners::CONTROL,
    gap: 4.,
    height: 32.,
    inset: 6.,
    mark: 19.,
    mark_gap: 8.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// Which of the two sizes the corner draws (PRD VS-02, LY-01). The preference's
/// starting size is one of these two, and so is the size a fit settles on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Density {
    /// The expanded plate, with the project line, the host and the ordinal.
    Expanded,
    /// The folded tab, with the silhouette, the initials, the host and the code.
    Tab,
}

/// The geometry one density draws at, in logical pixels (PRD §26, LY-01).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Metrics {
    /// The plate's lower-right corner radius: Silk sweeps it to 65 px (PRD
    /// §30); equal to `corners_right` where both trailing corners match.
    pub(crate) corners_bottom_right: f32,
    /// The plate's leading corner radius: the two left corners, which Orrery
    /// rounds to a 67 px nose (PRD §28).
    pub(crate) corners_left: f32,
    /// The plate's trailing corner radius: the upper-right corner, and the
    /// lower-right one where `corners_bottom_right` does not differ.
    pub(crate) corners_right: f32,
    /// The gap between two parts of one line.
    pub(crate) gap: f32,
    /// The plate's height.
    pub(crate) height: f32,
    /// The padding between the plate's edge and its contents.
    pub(crate) inset: f32,
    /// The mark's box: the whole mark in the expanded plate and the silhouette
    /// in the folded tab.
    pub(crate) mark: f32,
    /// The gap between the mark and the text it leads.
    pub(crate) mark_gap: f32,
    /// The narrowest plate is drawn.
    pub(crate) narrowest: f32,
    /// The plate's preferred width.
    pub(crate) width: f32,
    /// The widest a plate that grows with its text is drawn.
    pub(crate) widest: f32,
}

impl Density {
    /// The geometry this density draws Callsign at.
    pub(crate) fn metrics(self) -> Metrics {
        match self {
            Self::Expanded => EXPANDED,
            Self::Tab => TAB,
        }
    }
}

/// Which of the published treatments' drawings a badge paints (PRD §27–§54):
/// 02 Waybill, 03 Orrery, 04 Sprite, 05 Silk, 06 Pennant, 07 Punchcard, 08
/// Relief, 09 Departures, 10 Waterfall, 11 Ex Libris, 12 Gridline, 13 Truss,
/// 14 Rose Window, 15 Cassette, 16 Primary, 17 International, 18 Broadside,
/// 19 Confetti, 20 Afterimage, 21 Interchange, 22 Flyback, 23 Contact Sheet,
/// 24 Patchbay, 25 Phase Portrait, 26 Herbarium, 27 Breakwater, 28 Bower,
/// 29 Gold Seam, 30 Fair Isle, 31 Float, 32 Cut & Paste, 33 Palace, 34 Two Pass,
/// 35 Raster Rush, 36 WindowShade, 38 Workbench, 39 Tracker, 40 Pinstripe,
/// 41 Professional, 42 Workplace, 43 Photon, 44 Inspector, 46 Ready, and Callsign
/// for 01 or any treatment this build does not draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Style {
    /// Treatment 01, Callsign: the washed plate with a 24-sign mark.
    Callsign,
    /// Treatment 02, Waybill: the ticket with the die-cut glyph and barcode.
    Waybill,
    /// Treatment 03, Orrery: the dark sky with the ringed globe.
    Orrery,
    /// Treatment 04, Sprite: the stepped dark chassis with the pixel companion.
    Sprite,
    /// Treatment 05, Silk: the frosted plate with a ribbon of cubic curves.
    Silk,
    /// Treatment 06, Pennant: the notched plate with a flag cloth.
    Pennant,
    /// Treatment 07, Punchcard: the warm-stock card with its hole matrix.
    Punchcard,
    /// Treatment 08, Relief: the dark plate with a nested-contour map.
    Relief,
    /// Treatment 09, Departures: the dark board with split-flap cells, an
    /// arrow in its housing and six lamps.
    Departures,
    /// Treatment 10, Waterfall: the dark spectrum plate with 122 frequency
    /// columns and five meter marks.
    Waterfall,
    /// Treatment 11, Ex Libris: the bookplate with its double hairline frame
    /// and engraved seal.
    ExLibris,
    /// Treatment 12, Gridline: the racing plate with its slanted number panel,
    /// livery, racing stripe and folded open grid.
    Gridline,
    /// Treatment 13, Truss: the exploded axonometric of four isometric plates
    /// with their hatching and the folded tab's stacked diamonds.
    Truss,
    /// Treatment 14, Rose Window: the stained-glass rosette of sectors,
    /// lead-lined facets, spokes and boss, and the folded tab's rosette.
    RoseWindow,
    /// Treatment 15, Cassette: the tape plate with its paper label stripes, a
    /// recessed window of two reels and the folded tab's single reel.
    Cassette,
    /// Treatment 16, Primary: the framed Bauhaus study with its five forms and
    /// the little rule that turns on the lower disc.
    Primary,
    /// Treatment 17, International: the Swiss typographic plate with its
    /// oversized host, full-height dye block carrying the reversed ordinal and
    /// rules matrix, registration bar and folded tab's matrix.
    International,
    /// Treatment 18, Broadside: the Constructivist plate with its dyed disc and
    /// ordinal, ink slab, dye band, tilted ink title box, shard group and
    /// folded shards.
    Broadside,
    /// Treatment 19, Confetti: the Memphis plate with its yellow dot rail, a
    /// tilted paper label over the field, a bobbing motif on `C`'s backing and
    /// the far end's zigzag and cropped companion disc.
    Confetti,
    /// Treatment 20, Afterimage: the op-art plate with its warped checker field
    /// under an opaque pill nameplate, the oversized host above the project and
    /// ordinal, and the folded tab's rotated checker.
    Afterimage,
    /// Treatment 21, Interchange: the wayfinding plate with its station sign, a
    /// six-stop route and marker, and the folded tab's sign alone.
    Interchange,
    /// Treatment 22, Flyback: the mechanical chronograph with its metallic
    /// bezel, ticks, subdials, fixed hand and sweeping hand.
    Flyback,
    /// Treatment 23, Contact Sheet: the 35 mm film plate with its aperture,
    /// sun, terrain, trees, grain and the glint that sweeps the aperture.
    ContactSheet,
    /// Treatment 24, Patchbay: the socket grid with two cables and the chasing
    /// lamp strip.
    Patchbay,
    /// Treatment 25, Phase Portrait: the analog oscilloscope with its scope,
    /// graticule, phase curve and moving point.
    PhasePortrait,
    /// Treatment 26, Herbarium: the botanical cyanotype with its speckles, its
    /// fan of fronds and its swaying foreground sprig.
    Herbarium,
    /// Treatment 27, Breakwater: the Japanese woodblock with its dyed sun, six
    /// paper-arc crests and sliding foreground sea, and the folded tab's sun
    /// and sine lines.
    Breakwater,
    /// Treatment 28, Bower: the Arts and Crafts plate with its 60-tile
    /// botanical field, paper label of solid ground behind the words, double
    /// gold border, two swinging medallions and folded flower.
    Bower,
    /// Treatment 29, Gold Seam: the clipped kintsugi plate with its 63 glaze
    /// speckles, its repair network and its diagonal glint, and the folded
    /// tab's cracks.
    GoldSeam,
    /// Treatment 30, Fair Isle: the knitted plate with its 62 × 18 stitch
    /// field, trailing motif and bright travelling stitch, and the folded
    /// tab's star.
    FairIsle,
    /// Treatment 31, Float: the Aqua glass plate with its 40-unit lens,
    /// gradient field, specular ellipse, `F` dimples, rising bubbles and
    /// folded mini lens.
    Float,
    /// Treatment 32, Cut & Paste: the torn-zine plate with its grain, tilted
    /// accent band, halftone dots, host slips, project strip, ink burst,
    /// flexing underline and folded square.
    CutPaste,
    /// Treatment 33, Palace: the Art Deco cinema marquee with its stepped
    /// clip-path plate, `1 + C` nested frames, two five-bar fans, the centred
    /// host above the project and ordinal line, the chase of 29 bulbs and the
    /// folded tab's mini fan, dark crossbands and inset accent outline.
    Palace,
    /// Treatment 34, Two Pass: the two-ink plate with its dyed disc, graduated
    /// halftone, moving knockout stripes and folded tab's offset ink discs.
    TwoPass,
    /// Treatment 35, Raster Rush: the demoscene plate with its dyed sunset,
    /// striped sun, star field, ridge, perspective grid, sheared chrome host,
    /// scrolling grid lines and glint, and the folded tab's striped sun.
    RasterRush,
    /// Treatment 37, Network Neighbor: the raised gray Windows 95 frame with
    /// its solid deep-dye title bar, primary icon, project in white and three
    /// controls, the primary and companion desktop objects in the connection
    /// diagram, the host, ordinal and 21-segment activity channel, the
    /// travelling data block and the folded tab's light well, key and bevel.
    NetworkNeighbor,
    /// Treatment 36, WindowShade: the striped platinum Mac OS 9 window with its
    /// centred title, two title squares and shade bar, raised sheet, desktop
    /// icon, host, ordinal, folder panel and blinking activity light, and the
    /// folded tab's rolled-up title strip.
    WindowShade,
    /// Treatment 38, Workbench: the AmigaOS 1.3 blue drawer with its thick
    /// two-tone white frame and pale title rail, the left gadget well and two
    /// depth gadgets, the right-hand vertical scroller, the primary desktop
    /// object, the double-height host, the small UNIT line and the rotating
    /// eight-segment busy wheel, and the folded tab's white strip, trailing
    /// gadget and 26 px object box.
    Workbench,
    /// Treatment 39, Tracker: the asymmetric dyed tab with its beveled depth
    /// square and stepped gadget above a wider recessed document holding the
    /// desktop icon, the project, the ordinal, three corner rules and a
    /// three-bar activity meter, and the folded tab's dyed strip with its
    /// object well and trailing depth gadget.
    Tracker,
    /// Treatment 40, Pinstripe: the pinstriped Mac OS X 10.0 sheet with its
    /// three-stop title ramp and white rules, three glass lamps, glass tab
    /// button, centred project, session beads in their housing, oversized host
    /// and ordinal and the scrolling barber pole, and the folded tab's silent
    /// strip with the same beads at 1.24.
    Pinstripe,
    /// Treatment 41, Professional: the warm gray Windows 2000 chassis with its
    /// graduated title rail, icon well, primary machine and three window
    /// controls, the white document with its nav strip, oversized host, three
    /// separator rules, primary and secondary machines and eight signal bars,
    /// the three-part status rail, and the folded tab's rolled-up strip with
    /// its icon well and one control bevel.
    Professional,
    /// Treatment 42, Workplace: the OS/2 Warp 3 notebook with its violet title
    /// bar, raised system button, index tabs, binding, desktop icon and bobbing
    /// pointer, and the folded tab's raised system button and title button.
    Workplace,
    /// Treatment 43, Photon: the 374 × 106 QNX Neutrino console with its
    /// three-stop gradient header, round title controls and shade bar,
    /// recessed host field, nine-cell Workplace map under its World View
    /// header, eight independent activity bars, and the folded tab's 20 px
    /// wired grid and shared line.
    Photon,
    /// Treatment 44, Inspector: the black NeXTSTEP inspector with its
    /// application tile, desktop icon, close box, right recess, white host
    /// plate, stepping status light and folded tile strip.
    Inspector,
    /// Treatment 46, Ready: the Commodore 64 BASIC plate with its light
    /// surround, dark screen, asterisked title, PET glyph, oversized host,
    /// `TAB ` line, READY prompt and blinking cursor, and the folded tab's pet
    /// and shared line.
    Ready,
}

impl Style {
    /// The style `treatment` draws: Waybill for 02, Orrery for 03, Sprite for
    /// 04, Silk for 05, Pennant for 06, Punchcard for 07, Relief for 08,
    /// Departures for 09, Waterfall for 10, Ex Libris for 11, Gridline for 12,
    /// Truss for 13, Rose Window for 14, Cassette for 15, Primary for 16,
    /// Broadside for 18, Confetti for 19, Afterimage for 20, Interchange for
    /// 21, Flyback for 22, Contact Sheet for 23, Patchbay for 24, Phase
    /// Portrait for 25, Herbarium for 26, Breakwater for 27, Bower for 28,
    /// Gold Seam for 29, Fair Isle for 30, Cut & Paste for 32, Palace for 33,
    /// Raster Rush for 35, WindowShade for 36, Workbench for 38, Tracker for 39,
    /// Pinstripe for 40, Professional for 41, Workplace for 42, Photon for 43,
    /// Inspector for 44, Ready for 46, and Callsign for every other treatment
    /// (PRD EN-03).
    pub(crate) fn of(treatment: Treatment) -> Self {
        match treatment.id() {
            waybill::TREATMENT => Self::Waybill,
            orrery::TREATMENT => Self::Orrery,
            sprite::TREATMENT => Self::Sprite,
            silk::TREATMENT => Self::Silk,
            pennant::TREATMENT => Self::Pennant,
            punchcard::TREATMENT => Self::Punchcard,
            relief::TREATMENT => Self::Relief,
            departures::TREATMENT => Self::Departures,
            waterfall::TREATMENT => Self::Waterfall,
            exlibris::TREATMENT => Self::ExLibris,
            gridline::TREATMENT => Self::Gridline,
            truss::TREATMENT => Self::Truss,
            rosewindow::TREATMENT => Self::RoseWindow,
            cassette::TREATMENT => Self::Cassette,
            primary::TREATMENT => Self::Primary,
            international::TREATMENT => Self::International,
            broadside::TREATMENT => Self::Broadside,
            confetti::TREATMENT => Self::Confetti,
            afterimage::TREATMENT => Self::Afterimage,
            interchange::TREATMENT => Self::Interchange,
            flyback::TREATMENT => Self::Flyback,
            contactsheet::TREATMENT => Self::ContactSheet,
            patchbay::TREATMENT => Self::Patchbay,
            phaseportrait::TREATMENT => Self::PhasePortrait,
            herbarium::TREATMENT => Self::Herbarium,
            breakwater::TREATMENT => Self::Breakwater,
            bower::TREATMENT => Self::Bower,
            goldseam::TREATMENT => Self::GoldSeam,
            fairisle::TREATMENT => Self::FairIsle,
            float::TREATMENT => Self::Float,
            cutpaste::TREATMENT => Self::CutPaste,
            palace::TREATMENT => Self::Palace,
            twopass::TREATMENT => Self::TwoPass,
            rasterrush::TREATMENT => Self::RasterRush,
            windowshade::TREATMENT => Self::WindowShade,
            networkneighbor::TREATMENT => Self::NetworkNeighbor,
            workbench::TREATMENT => Self::Workbench,
            tracker::TREATMENT => Self::Tracker,
            pinstripe::TREATMENT => Self::Pinstripe,
            professional::TREATMENT => Self::Professional,
            workplace::TREATMENT => Self::Workplace,
            photon::TREATMENT => Self::Photon,
            inspector::TREATMENT => Self::Inspector,
            ready::TREATMENT => Self::Ready,
            _ => Self::Callsign,
        }
    }

    /// The geometry a style picks for `density`: one pair of metrics per
    /// treatment, read once here so the match below stays flat.
    fn pick(density: Density, expanded: Metrics, tab: Metrics) -> Metrics {
        match density {
            Density::Expanded => expanded,
            Density::Tab => tab,
        }
    }

    /// The geometry this style draws at `density`.
    pub(crate) fn metrics(self, density: Density) -> Metrics {
        match self {
            Self::Callsign => density.metrics(),
            Self::Waybill => Self::pick(density, waybill::EXPANDED, waybill::TAB),
            Self::Orrery => Self::pick(density, orrery::EXPANDED, orrery::TAB),
            Self::Sprite => Self::pick(density, sprite::EXPANDED, sprite::TAB),
            Self::Silk => Self::pick(density, silk::EXPANDED, silk::TAB),
            Self::Pennant => Self::pick(density, pennant::EXPANDED, pennant::TAB),
            Self::Punchcard => Self::pick(density, punchcard::EXPANDED, punchcard::TAB),
            Self::Relief => Self::pick(density, relief::EXPANDED, relief::TAB),
            Self::Departures => Self::pick(density, departures::EXPANDED, departures::TAB),
            Self::Waterfall => Self::pick(density, waterfall::EXPANDED, waterfall::TAB),
            Self::ExLibris => Self::pick(density, exlibris::EXPANDED, exlibris::TAB),
            Self::Gridline => Self::pick(density, gridline::EXPANDED, gridline::TAB),
            Self::Truss => Self::pick(density, truss::EXPANDED, truss::TAB),
            Self::RoseWindow => Self::pick(density, rosewindow::EXPANDED, rosewindow::TAB),
            Self::Cassette => Self::pick(density, cassette::EXPANDED, cassette::TAB),
            Self::Primary => Self::pick(density, primary::EXPANDED, primary::TAB),
            Self::International => Self::pick(density, international::EXPANDED, international::TAB),
            Self::Broadside => Self::pick(density, broadside::EXPANDED, broadside::TAB),
            Self::Confetti => Self::pick(density, confetti::EXPANDED, confetti::TAB),
            Self::Afterimage => Self::pick(density, afterimage::EXPANDED, afterimage::TAB),
            Self::Interchange => Self::pick(density, interchange::EXPANDED, interchange::TAB),
            Self::Flyback => Self::pick(density, flyback::EXPANDED, flyback::TAB),
            Self::ContactSheet => Self::pick(density, contactsheet::EXPANDED, contactsheet::TAB),
            Self::Patchbay => Self::pick(density, patchbay::EXPANDED, patchbay::TAB),
            Self::PhasePortrait => Self::pick(density, phaseportrait::EXPANDED, phaseportrait::TAB),
            Self::Herbarium => Self::pick(density, herbarium::EXPANDED, herbarium::TAB),
            Self::Breakwater => Self::pick(density, breakwater::EXPANDED, breakwater::TAB),
            Self::Bower => Self::pick(density, bower::EXPANDED, bower::TAB),
            Self::GoldSeam => Self::pick(density, goldseam::EXPANDED, goldseam::TAB),
            Self::FairIsle => Self::pick(density, fairisle::EXPANDED, fairisle::TAB),
            Self::Float => Self::pick(density, float::EXPANDED, float::TAB),
            Self::CutPaste => Self::pick(density, cutpaste::EXPANDED, cutpaste::TAB),
            Self::Palace => Self::pick(density, palace::EXPANDED, palace::TAB),
            Self::TwoPass => Self::pick(density, twopass::EXPANDED, twopass::TAB),
            Self::RasterRush => Self::pick(density, rasterrush::EXPANDED, rasterrush::TAB),
            Self::WindowShade => Self::pick(density, windowshade::EXPANDED, windowshade::TAB),
            Self::NetworkNeighbor => {
                Self::pick(density, networkneighbor::EXPANDED, networkneighbor::TAB)
            }
            Self::Workbench => Self::pick(density, workbench::EXPANDED, workbench::TAB),
            Self::Tracker => Self::pick(density, tracker::EXPANDED, tracker::TAB),
            Self::Pinstripe => Self::pick(density, pinstripe::EXPANDED, pinstripe::TAB),
            Self::Professional => Self::pick(density, professional::EXPANDED, professional::TAB),
            Self::Workplace => Self::pick(density, workplace::EXPANDED, workplace::TAB),
            Self::Photon => Self::pick(density, photon::EXPANDED, photon::TAB),
            Self::Inspector => Self::pick(density, inspector::EXPANDED, inspector::TAB),
            Self::Ready => Self::pick(density, ready::EXPANDED, ready::TAB),
        }
    }

    /// The size the project line is shaped and drawn at, against the body's
    /// `text_size`: Waybill and Orrery double it (PRD §27, §28), Sprite shapes
    /// it 1.5× (PRD §29), Silk draws it at 2.47× the body (PRD §30), Pennant
    /// draws it at 2.02× the body (PRD §31), Punchcard draws it at 2.06× the
    /// body (PRD §32), Relief draws it at 2.16× the body (PRD §33), Departures
    /// draws it at 2.2235× the body (PRD §34), Waterfall draws it at 2.108× the
    /// body (PRD §35), Ex Libris draws it at 2.093× the body (PRD §36),
    /// Gridline draws it at 2.2903× the body (PRD §37), Truss draws it at
    /// 1.8537× (PRD §38), Rose Window draws it at 1.9535× (PRD §39), Cassette
    /// draws it at 1.7619× (PRD §40), Primary draws it at 2.0588× (PRD §41),
    /// Broadside draws its caption at the body size (the Atlas `ix = 2` branch's
    /// 14 px caption, with the oversized host at `broadside::HOST_SCALE`),
    /// Confetti draws it at 1.9375× (PRD §44, Atlas `31 / 16`), Afterimage
    /// draws it at 1.0× (PRD §45), Interchange draws it at the body size (Atlas
    /// `mono(proj, 87, 67, 14)`), Flyback draws it at 1.8824× (PRD §47),
    /// Contact Sheet draws it at 1.875× (PRD §48), Patchbay draws it at 2.125×
    /// (PRD §49), Phase Portrait draws it at 1.7647× (PRD §50), Herbarium and
    /// Bower draw it at 2.125× (PRD §51, and the Atlas `center(name, …, 34, …)`
    /// over its 16 px detail), Breakwater draws it at 1.9375× (Atlas
    /// `type(name, 17, 45, 31, 'Ecz', D, 214)` against its 16 px host line),
    /// Gold Seam draws it at the body size (Atlas `mono(proj, 23, 85, 15, L,
    /// 182)`), Fair Isle draws it at 1.9333× (Atlas `type(name, 16, 54, 29,
    /// 'Ecz', F, 188)` against its 15 px host line), Cut & Paste draws it at
    /// 1.0× (Atlas `center(proj, 4, 5, 16, 'Data', L, 172)` against its own
    /// 16 px detail), Palace draws it at 1.0× (Atlas `center(cap + '   /   ' +
    /// num2, 195, 87, 13, 'Data', F, 218)`), Raster Rush draws it at the body
    /// size (Atlas `mono(proj, 17, 80, 14, F)`), WindowShade draws it at
    /// 1.2308× the body (Atlas `ctr(project, W / 2, 20, 16, 'UI', …)` against
    /// its 13 px ordinal line), Workbench draws it at the body size (Atlas
    /// `pix(project, 30, 6, 2, a, 2, 1)` against its 14 px small line), Tracker
    /// draws it at 1.8462× the body (Atlas `txt(project, 81, 71, 24, K, 'UI',
    /// 700, 165)` against its 13 px folded key), Pinstripe draws it at 1.0714×
    /// the body (Atlas
    /// `ctr(project, W / 2, 20, 15, 'UI', 186)` against its 14 px ordinal line),
    /// Professional draws it at 1.25× the body (Atlas
    /// `txt(project + '  –  ' + tag, 31, 20, 15, 'UI', …)` against its 12 px
    /// status line), Workplace draws it at 15/14 the body (Atlas
    /// `txt(project + '  –  Settings', 32, 20, 15, …)` against its 14 px ordinal
    /// line), Photon draws it at 1.0769× the body (Atlas `txt(project, 14, 17,
    /// 14, L, 'UI', 700, 260)` against its 13 px console line), Inspector draws
    /// it at 1.1538× the body (Atlas `ctr(project, …, 15, 'UI', …)` against its
    /// 13 px folded line), Ready draws it at the body size (Atlas
    /// `pix('****  ' + prj + '  ****', …, 2, b, 2, 0, …)` at the 14 px line),
    /// and Callsign draws it at the body size.
    pub(crate) fn project_size(self, text_size: f32) -> f32 {
        match self {
            Self::Callsign => text_size,
            Self::Waybill => text_size * waybill::PROJECT_SCALE,
            Self::Orrery => text_size * orrery::PROJECT_SCALE,
            Self::Sprite => text_size * sprite::PROJECT_SCALE,
            Self::Silk => text_size * silk::PROJECT_SCALE,
            Self::Pennant => text_size * pennant::PROJECT_SCALE,
            Self::Punchcard => text_size * punchcard::PROJECT_SCALE,
            Self::Relief => text_size * relief::PROJECT_SCALE,
            Self::Departures => text_size * departures::PROJECT_SCALE,
            Self::Waterfall => text_size * waterfall::PROJECT_SCALE,
            Self::ExLibris => text_size * exlibris::PROJECT_SCALE,
            Self::Gridline => text_size * gridline::PROJECT_SCALE,
            Self::Truss => text_size * truss::PROJECT_SCALE,
            Self::RoseWindow => text_size * rosewindow::PROJECT_SCALE,
            Self::Cassette => text_size * cassette::PROJECT_SCALE,
            Self::Primary => text_size * primary::PROJECT_SCALE,
            Self::International => text_size * international::PROJECT_SCALE,
            Self::Broadside => text_size * broadside::PROJECT_SCALE,
            Self::Confetti => text_size * confetti::PROJECT_SCALE,
            Self::Afterimage => text_size * afterimage::PROJECT_SCALE,
            Self::Interchange => text_size * interchange::PROJECT_SCALE,
            Self::Flyback => text_size * flyback::PROJECT_SCALE,
            Self::ContactSheet => text_size * contactsheet::PROJECT_SCALE,
            Self::Patchbay => text_size * patchbay::PROJECT_SCALE,
            Self::PhasePortrait => text_size * phaseportrait::PROJECT_SCALE,
            Self::Herbarium => text_size * herbarium::PROJECT_SCALE,
            Self::Breakwater => text_size * breakwater::PROJECT_SCALE,
            Self::Bower => text_size * bower::PROJECT_SCALE,
            Self::GoldSeam => text_size * goldseam::PROJECT_SCALE,
            Self::FairIsle => text_size * fairisle::PROJECT_SCALE,
            Self::Float => text_size * float::PROJECT_SCALE,
            Self::CutPaste => text_size * cutpaste::PROJECT_SCALE,
            Self::Palace => text_size * palace::PROJECT_SCALE,
            Self::TwoPass => text_size * twopass::PROJECT_SCALE,
            Self::RasterRush => text_size * rasterrush::PROJECT_SCALE,
            Self::WindowShade => text_size * windowshade::PROJECT_SCALE,
            Self::NetworkNeighbor => text_size * networkneighbor::PROJECT_SCALE,
            Self::Workbench => text_size * workbench::PROJECT_SCALE,
            Self::Tracker => text_size * tracker::PROJECT_SCALE,
            Self::Pinstripe => text_size * pinstripe::PROJECT_SCALE,
            Self::Professional => text_size * professional::PROJECT_SCALE,
            Self::Workplace => text_size * workplace::PROJECT_SCALE,
            Self::Photon => text_size * photon::PROJECT_SCALE,
            Self::Inspector => text_size * inspector::PROJECT_SCALE,
            Self::Ready => text_size * ready::PROJECT_SCALE,
        }
    }

    /// The width the stub takes from the plate's right edge: Waybill's
    /// perforation, and nothing for Callsign, Orrery, Sprite, Silk, Pennant,
    /// Punchcard, Relief, Departures, Waterfall, Ex Libris, Gridline, Truss,
    /// Rose Window, Cassette, Primary, Broadside, Confetti, Afterimage,
    /// Interchange, Flyback, Contact Sheet,
    /// Patchbay, Phase Portrait, Herbarium, Breakwater, Bower, Gold Seam, Fair
    /// Patchbay, Phase Portrait, Herbarium, Breakwater, Bower, Gold Seam, Fair
    /// Isle, Cut & Paste, Palace, Raster Rush, WindowShade, Pinstripe,
    /// Professional, Workplace, Inspector and Ready.
    pub(crate) fn stub(self) -> f32 {
        match self {
            Self::Callsign
            | Self::Orrery
            | Self::Sprite
            | Self::Silk
            | Self::Pennant
            | Self::Punchcard
            | Self::Relief
            | Self::Departures
            | Self::Waterfall
            | Self::ExLibris
            | Self::Gridline
            | Self::Truss
            | Self::RoseWindow
            | Self::Cassette
            | Self::Primary
            | Self::International
            | Self::Broadside
            | Self::Confetti
            | Self::Afterimage
            | Self::Interchange
            | Self::Flyback
            | Self::ContactSheet
            | Self::Patchbay
            | Self::PhasePortrait
            | Self::Herbarium
            | Self::Breakwater
            | Self::Bower
            | Self::GoldSeam
            | Self::FairIsle
            | Self::Float
            | Self::CutPaste
            | Self::Palace
            | Self::TwoPass
            | Self::RasterRush
            | Self::WindowShade
            | Self::NetworkNeighbor
            | Self::Workbench
            | Self::Tracker
            | Self::Pinstripe
            | Self::Professional
            | Self::Workplace
            | Self::Photon
            | Self::Inspector
            | Self::Ready => 0.,
            Self::Waybill => waybill::STUB,
        }
    }

    /// The inset between the expanded plate's leading edge and the text it
    /// carries: the plate's own inset, Orrery's 143 px lead past the art zone
    /// (PRD §28), Sprite's 100 px art zone (PRD §29), Silk's 22 px lead ahead
    /// of its project line (PRD §30), Pennant's 115.6 px past the flag's strip
    /// (PRD §31), Punchcard's 19 px inside the title area (PRD §32), Relief's
    /// 20 px past the map's fade (PRD §33), Departures' 15.16 px, 4% of its
    /// 379 px board (PRD §34), Waterfall's 18.6 px, 5% of its 372 px plate
    /// (PRD §35), Ex Libris's 103.2 px, 30% of its 344 px plate (PRD §36) or
    /// Gridline's 128.45 px, 35% of its 367 px plate (PRD §37), Truss's
    /// 145.54 px, 38% of its 383 px plate (PRD §38), Rose Window's 122.1 px,
    /// 33% of its 370 px plate (PRD §39), Cassette's 19.3 px, 5% of its
    /// 386 px plate (PRD §40), Primary's 119 px past the framed study (PRD
    /// §41), Broadside's 243 px caption lead (the Atlas `mono(cap, 243, 100, 14,
    /// F)`), Confetti's 68.5 px lead of its 219 px centred text column at
    /// x = 178 (PRD §44), Afterimage's 37 px lead of its 190 px centred text
    /// column at x = 132 (PRD §45), Interchange's 85 px, the Atlas's host
    /// origin on the 399 px plate (`type(host, 85, 47, 41, …)`), Flyback's
    /// 128 px text lead
    /// (PRD §47), Contact Sheet's 148 px past the aperture (PRD §48), Patchbay's
    /// 142 px (PRD §49), Phase Portrait's 144 px text lead (PRD §50) or
    /// Herbarium's 18 px text lead (PRD §51), Breakwater's 17 px text lead
    /// (Atlas `type(name, 17, 45, 31, …)`), Bower's 84 px lead of its 225 px
    /// centred text column at x = 196.5, Gold Seam's 21 px text lead (Atlas
    /// `type(host, 21, 60, 53, 'Pen', F, 190)`), Fair Isle's 16 px text lead
    /// (Atlas `type(name, 16, 54, 29, …)`), Cut & Paste's 25 px host-slip lead,
    /// Palace's 86 px lead of its 218 px centred text column at x = 195 (Atlas
    /// `center(cap + '   /   ' + num2, 195, 87, 13, …)`) or Raster Rush's
    /// 17 px text lead (Atlas `mono(proj, 17, 80, 14, F)`), WindowShade's
    /// 109.5 px lead of its 123-unit centred title column at x = 171,
    /// Workbench's 30 px project lead on its pale title rail, Tracker's 81 px
    /// lead of its 165-unit project column on the document, Pinstripe's 92 px
    /// lead of its 186-unit centred title column at x = 185,
    /// Professional's 31 px title-rail lead (Atlas `txt(project + '  –  ' + tag,
    /// 31, 20, 15, …)`), Workplace's 32 px title lead of its 250-unit project
    /// column, Photon's 14 px project lead (Atlas `txt(project, 14, 17, …)`) or
    /// Inspector's 130 px lead of its 180-unit centred project column at
    /// x = 220, or Ready's 12 px screen-inset title lead of its 331-unit
    /// centred title column.
    pub(crate) fn lead(self) -> f32 {
        match self {
            Self::Callsign | Self::Waybill => self.metrics(Density::Expanded).inset,
            Self::Orrery => orrery::TEXT_LEAD,
            Self::Sprite => sprite::TEXT_LEAD,
            Self::Silk => silk::TEXT_LEAD,
            Self::Pennant => pennant::TEXT_LEAD,
            Self::Punchcard => punchcard::TEXT_LEAD,
            Self::Relief => relief::TEXT_LEAD,
            Self::Departures => departures::TEXT_LEAD,
            Self::Waterfall => waterfall::TEXT_LEAD,
            Self::ExLibris => exlibris::TEXT_LEAD,
            Self::Gridline => gridline::TEXT_LEAD,
            Self::Truss => truss::TEXT_LEAD,
            Self::RoseWindow => rosewindow::TEXT_LEAD,
            Self::Cassette => cassette::TEXT_LEAD,
            Self::Primary => primary::TEXT_LEAD,
            Self::International => international::TEXT_LEAD,
            Self::Broadside => broadside::TEXT_LEAD,
            Self::Confetti => confetti::TEXT_LEAD,
            Self::Afterimage => afterimage::TEXT_LEAD,
            Self::Interchange => interchange::TEXT_LEAD,
            Self::Flyback => flyback::TEXT_LEAD,
            Self::ContactSheet => contactsheet::TEXT_LEAD,
            Self::Patchbay => patchbay::TEXT_LEAD,
            Self::PhasePortrait => phaseportrait::TEXT_LEAD,
            Self::Herbarium => herbarium::TEXT_LEAD,
            Self::Breakwater => breakwater::TEXT_LEAD,
            Self::Bower => bower::TEXT_LEAD,
            Self::GoldSeam => goldseam::TEXT_LEAD,
            Self::FairIsle => fairisle::TEXT_LEAD,
            Self::Float => float::TEXT_LEAD,
            Self::CutPaste => cutpaste::TEXT_LEAD,
            Self::Palace => palace::TEXT_LEAD,
            Self::TwoPass => twopass::TEXT_LEAD,
            Self::RasterRush => rasterrush::TEXT_LEAD,
            Self::WindowShade => windowshade::TEXT_LEAD,
            Self::NetworkNeighbor => networkneighbor::TEXT_LEAD,
            Self::Workbench => workbench::TEXT_LEAD,
            Self::Tracker => tracker::TEXT_LEAD,
            Self::Pinstripe => pinstripe::TEXT_LEAD,
            Self::Professional => professional::TEXT_LEAD,
            Self::Workplace => workplace::TEXT_LEAD,
            Self::Photon => photon::TEXT_LEAD,
            Self::Inspector => inspector::TEXT_LEAD,
            Self::Ready => ready::TEXT_LEAD,
        }
    }

    /// The room the expanded plate keeps between its text and its trailing
    /// edge: its inset and the mark beside the text, Waybill's perforated stub
    /// included, Orrery's, Sprite's, Silk's, Pennant's and Relief's 12 px right
    /// inset, Punchcard's 121 px host-code cell (PRD §28, §29, §30, §31, §32,
    /// §33), Departures' arrow-and-lamp zone (PRD §34), Waterfall's meter-mark
    /// zone (PRD §35), Ex Libris's hairline-frame margin (PRD §36) or
    /// Gridline's 12 px trailing margin (PRD §37), Truss's 12 px (PRD §38),
    /// Rose Window's 12 px (PRD §39), Cassette's 154.4 px window strip (PRD
    /// §40), Primary's 12 px (PRD §41), Broadside's 12 px trailing margin past
    /// the caption room, Confetti's 78.5 px trailing margin beside its centred
    /// text column (PRD §44), Afterimage's 152 px trailing margin beside its
    /// centred text column (PRD §45), Interchange's 86 px, the ordinal's own box
    /// at x = 313
    /// (`type('#' + num, 313, 54, 24, …)`), Flyback's 32 px past the rule's end
    /// (PRD §47), Contact Sheet's 12 px (PRD §48), Patchbay's 33 px (PRD §49),
    /// Phase Portrait's 34 px past the project's 208-unit column (PRD §50) or
    /// Herbarium's 163 px past the project's 193-unit column (PRD §51),
    /// Breakwater's 161 px past its 214-unit project column, Bower's 84 px
    /// trailing margin beside its centred text column, Gold Seam's 165 px past
    /// its 182-unit project column, Fair Isle's 170 px past its 188-unit
    /// project column, Cut & Paste's 59 px trailing margin past its 306-unit
    /// host band, Palace's 86 px trailing margin beside its 218 px centred
    /// text column, Raster Rush's 188 px past its 199-unit plain-strip
    /// project column, WindowShade's 109.5 px trailing margin beside its
    /// centred 123-unit title column, Workbench's 53 px trailing margin past its
    /// 295-unit project column, Tracker's 80 px trailing margin beside its
    /// 165-unit project column, Pinstripe's 92 px trailing margin beside its
    /// centred 186-unit title column, Professional's 69 px trailing margin
    /// beside its 273-unit title column, Workplace's 88 px trailing margin
    /// beside its 250-unit project column, Photon's 100 px trailing margin past
    /// its 260-unit project column or Inspector's 35 px trailing margin beside
    /// its centred 180-unit project column, or Ready's 12 px trailing screen
    /// inset beside its centred title column.
    pub(crate) fn trail(self) -> f32 {
        let metrics = self.metrics(Density::Expanded);
        match self {
            Self::Callsign => metrics.inset + metrics.mark + metrics.mark_gap,
            Self::Waybill => metrics.inset + waybill::STUB + metrics.mark + metrics.mark_gap,
            Self::Orrery => orrery::TEXT_TRAIL,
            Self::Sprite => sprite::TEXT_TRAIL,
            Self::Silk => silk::TEXT_TRAIL,
            Self::Pennant => pennant::TEXT_TRAIL,
            Self::Punchcard => punchcard::TEXT_TRAIL,
            Self::Relief => relief::TEXT_TRAIL,
            Self::Departures => departures::TEXT_TRAIL,
            Self::Waterfall => waterfall::TEXT_TRAIL,
            Self::ExLibris => exlibris::TEXT_TRAIL,
            Self::Gridline => gridline::TEXT_TRAIL,
            Self::Truss => truss::TEXT_TRAIL,
            Self::RoseWindow => rosewindow::TEXT_TRAIL,
            Self::Cassette => cassette::TEXT_TRAIL,
            Self::Primary => primary::TEXT_TRAIL,
            Self::International => international::TEXT_TRAIL,
            Self::Broadside => broadside::TEXT_TRAIL,
            Self::Confetti => confetti::TEXT_TRAIL,
            Self::Afterimage => afterimage::TEXT_TRAIL,
            Self::Interchange => interchange::TEXT_TRAIL,
            Self::Flyback => flyback::TEXT_TRAIL,
            Self::ContactSheet => contactsheet::TEXT_TRAIL,
            Self::Patchbay => patchbay::TEXT_TRAIL,
            Self::PhasePortrait => phaseportrait::TEXT_TRAIL,
            Self::Herbarium => herbarium::TEXT_TRAIL,
            Self::Breakwater => breakwater::TEXT_TRAIL,
            Self::Bower => bower::TEXT_TRAIL,
            Self::GoldSeam => goldseam::TEXT_TRAIL,
            Self::FairIsle => fairisle::TEXT_TRAIL,
            Self::Float => float::TEXT_TRAIL,
            Self::CutPaste => cutpaste::TEXT_TRAIL,
            Self::Palace => palace::TEXT_TRAIL,
            Self::TwoPass => twopass::TEXT_TRAIL,
            Self::RasterRush => rasterrush::TEXT_TRAIL,
            Self::WindowShade => windowshade::TEXT_TRAIL,
            Self::NetworkNeighbor => networkneighbor::TEXT_TRAIL,
            Self::Workbench => workbench::TEXT_TRAIL,
            Self::Tracker => tracker::TEXT_TRAIL,
            Self::Pinstripe => pinstripe::TEXT_TRAIL,
            Self::Professional => professional::TEXT_TRAIL,
            Self::Workplace => workplace::TEXT_TRAIL,
            Self::Photon => photon::TEXT_TRAIL,
            Self::Inspector => inspector::TEXT_TRAIL,
            Self::Ready => ready::TEXT_TRAIL,
        }
    }

    /// The padding the expanded plate keeps above and below its two lines: the
    /// plate's inset, except Orrery's, Sprite's, Silk's, Pennant's, Punchcard's,
    /// Relief's, Departures', Waterfall's, Ex Libris's, Gridline's, Truss's,
    /// Rose Window's, Cassette's, Primary's, Broadside's, Confetti's,
    /// Afterimage's, Interchange's, Flyback's, Contact Sheet's, Patchbay's,
    /// Phase Portrait's, Herbarium's, Breakwater's, Bower's, Gold Seam's, Fair
    /// Isle's, Cut & Paste's, Palace's and Raster Rush's 12 px, WindowShade's
    /// 10 px sheet pad, Pinstripe's 16 px host pad, Workbench's 17 px lead
    /// above its host column, Tracker's 17 px document pad, Professional's 5 px
    /// document pad, Workplace's 10 px paper pad, Photon's 10 px host-field pad
    /// and Inspector's 8 px host pad, Ready's 9 px screen inset, whose insets
    /// are their text leads (PRD §28–§55, §57–§58, §60–§61, §63–§66, §68, §71,
    /// D4.42).
    pub(crate) fn pad(self) -> f32 {
        match self {
            Self::Callsign | Self::Waybill => self.metrics(Density::Expanded).inset,
            Self::Orrery => orrery::V_PAD,
            Self::Sprite => sprite::V_PAD,
            Self::Silk => silk::V_PAD,
            Self::Pennant => pennant::V_PAD,
            Self::Punchcard => punchcard::V_PAD,
            Self::Relief => relief::V_PAD,
            Self::Departures => departures::V_PAD,
            Self::Waterfall => waterfall::V_PAD,
            Self::ExLibris => exlibris::V_PAD,
            Self::Gridline => gridline::V_PAD,
            Self::Truss => truss::V_PAD,
            Self::RoseWindow => rosewindow::V_PAD,
            Self::Cassette => cassette::V_PAD,
            Self::Primary => primary::V_PAD,
            Self::International => international::V_PAD,
            Self::Broadside => broadside::V_PAD,
            Self::Confetti => confetti::V_PAD,
            Self::Afterimage => afterimage::V_PAD,
            Self::Interchange => interchange::V_PAD,
            Self::Flyback => flyback::V_PAD,
            Self::ContactSheet => contactsheet::V_PAD,
            Self::Patchbay => patchbay::V_PAD,
            Self::PhasePortrait => phaseportrait::V_PAD,
            Self::Herbarium => herbarium::V_PAD,
            Self::Breakwater => breakwater::V_PAD,
            Self::Bower => bower::V_PAD,
            Self::GoldSeam => goldseam::V_PAD,
            Self::FairIsle => fairisle::V_PAD,
            Self::Float => float::V_PAD,
            Self::CutPaste => cutpaste::V_PAD,
            Self::Palace => palace::V_PAD,
            Self::TwoPass => twopass::V_PAD,
            Self::RasterRush => rasterrush::V_PAD,
            Self::WindowShade => windowshade::V_PAD,
            Self::NetworkNeighbor => networkneighbor::V_PAD,
            Self::Workbench => workbench::V_PAD,
            Self::Tracker => tracker::V_PAD,
            Self::Pinstripe => pinstripe::V_PAD,
            Self::Professional => professional::V_PAD,
            Self::Workplace => workplace::V_PAD,
            Self::Photon => photon::V_PAD,
            Self::Inspector => inspector::HOST_PAD,
            Self::Ready => ready::V_PAD,
        }
    }
}

/// Which fact a part of a display list states, so a painter draws the word the
/// list meant rather than the word at a position (PRD VS-02). The project line
/// above the parts carries its own role so the measure step reads it in the
/// face the painter draws it in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// The unique pane code ID-02 allocated, which no elision drops.
    Code,
    /// The host the pane runs on.
    Host,
    /// Two initials of the project line, which only the folded tab draws and
    /// which are the first thing to go when the tab has no room.
    Initials,
    /// The number of the tab the sidebar shows, whose digits no elision clips.
    Ordinal,
    /// The project line above the parts, drawn in its own face; the display
    /// holds it whole in `Display::project` rather than as a [`Part`].
    Project,
}

/// One part of a display list: one fact, and the text that states it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Part {
    /// Which fact the text states.
    pub(crate) role: Role,
    /// The text, already cut to fit when the list was fitted.
    pub(crate) text: String,
}

impl Part {
    /// The text as the painter shapes it (AX-02): external values keep their
    /// own direction, so a host or ordinal never reorders the line it sits in.
    pub(crate) fn shaped(&self) -> String {
        match self.role {
            Role::Host | Role::Ordinal => isolate(&self.text),
            Role::Code | Role::Initials | Role::Project => self.text.clone(),
        }
    }
}

/// `text` wrapped in a first-strong isolate (AX-02), so a host or ordinal in a
/// mixed or right-to-left line keeps its own direction. An empty value stays
/// empty rather than becoming an invisible pair of controls.
pub(crate) fn isolate(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    format!("\u{2068}{text}\u{2069}")
}

/// One identity composed at one size: the facts it was composed from, and the
/// words it paints, in painting order (PRD VS-02).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Display {
    /// The identity every part belongs to, as A3 committed it.
    pub(crate) commit: Commit,
    /// Which size this list composes.
    pub(crate) density: Density,
    /// The parts of the line under the project line, in painting order: the
    /// host, its ordinal and the code; the folded tab puts its initials first.
    pub(crate) line: Vec<Part>,
    /// The project line the expanded plate draws, `None` in the folded tab,
    /// which keeps initials and never shrinks a whole title card into its tab.
    pub(crate) project: Option<String>,
    /// Waybill's stub text: the two-digit ordinal centred above the barcode,
    /// `None` in Callsign and Orrery, in the folded tab, and where the label has
    /// no tab.
    pub(crate) stub: Option<Part>,
    /// Whether the interface reads right to left, so the mark leads from the
    /// right of the plate. The plate itself stays at the physical upper right
    /// in every locale (LY-01).
    pub(crate) rtl: bool,
}

impl Display {
    /// The list `density` composes for `commit`, before anything is measured.
    pub(crate) fn of(commit: &Commit, density: Density, rtl: bool) -> Self {
        let style = Style::of(commit.art.treatment);
        let mut line = Vec::new();
        let mut stub = None;
        let project = match density {
            Density::Expanded => Some(commit.label.headline.clone()),
            Density::Tab => {
                push(&mut line, Role::Initials, &commit.label.compact);
                None
            }
        };
        push(&mut line, Role::Host, &commit.label.host);
        if let Some(tab) = commit.label.tab {
            if style == Style::Waybill && density == Density::Expanded {
                stub = Some(Part {
                    role: Role::Ordinal,
                    text: format!("{tab:02}"),
                });
            } else {
                push(&mut line, Role::Ordinal, &format!("#{tab}"));
            }
        }
        if let Some(code) = &commit.suffix {
            push(&mut line, Role::Code, code);
        }
        Self {
            commit: commit.clone(),
            density,
            line,
            project,
            rtl,
            stub,
        }
    }
}

/// `text` as a part stating `role`, unless it says nothing at all.
fn push(line: &mut Vec<Part>, role: Role, text: &str) {
    if !text.is_empty() {
        line.push(Part {
            role,
            text: text.to_owned(),
        });
    }
}
