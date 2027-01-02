// ABOUTME: The one declared list of shipped treatments, and the checks that keep it honest.
use super::*;

use display::Style;
use spaceport_settings::Treatment;

/// Every treatment this build draws, in treatment order, with the name a capture
/// file calls it: one list for every caller, so none counts them itself, and a
/// treatment that lands is added here once. [`Style::of`] is what draws them and
/// the check below keeps the two the same; a treatment not in this list falls
/// back to Callsign (PRD EN-03).
pub(super) const SHIPPED: &[(u8, &str)] = &[
    (Treatment::CALLSIGN.id(), "callsign"),
    (crate::identity::waybill::TREATMENT, "waybill"),
    (crate::identity::orrery::TREATMENT, "orrery"),
    (crate::identity::sprite::TREATMENT, "sprite"),
    (crate::identity::silk::TREATMENT, "silk"),
    (crate::identity::pennant::TREATMENT, "pennant"),
    (crate::identity::punchcard::TREATMENT, "punchcard"),
    (crate::identity::relief::TREATMENT, "relief"),
    (crate::identity::departures::TREATMENT, "departures"),
    (crate::identity::waterfall::TREATMENT, "waterfall"),
    (crate::identity::exlibris::TREATMENT, "exlibris"),
    (crate::identity::gridline::TREATMENT, "gridline"),
    (crate::identity::truss::TREATMENT, "truss"),
    (crate::identity::rosewindow::TREATMENT, "rosewindow"),
    (crate::identity::cassette::TREATMENT, "cassette"),
    (crate::identity::primary::TREATMENT, "primary"),
    (crate::identity::international::TREATMENT, "international"),
    (crate::identity::broadside::TREATMENT, "broadside"),
    (crate::identity::confetti::TREATMENT, "confetti"),
    (crate::identity::afterimage::TREATMENT, "afterimage"),
    (crate::identity::interchange::TREATMENT, "interchange"),
    (crate::identity::flyback::TREATMENT, "flyback"),
    (crate::identity::contactsheet::TREATMENT, "contactsheet"),
    (crate::identity::patchbay::TREATMENT, "patchbay"),
    (crate::identity::phaseportrait::TREATMENT, "phaseportrait"),
    (crate::identity::herbarium::TREATMENT, "herbarium"),
    (crate::identity::breakwater::TREATMENT, "breakwater"),
    (crate::identity::bower::TREATMENT, "bower"),
    (crate::identity::goldseam::TREATMENT, "goldseam"),
    (crate::identity::fairisle::TREATMENT, "fairisle"),
    (crate::identity::float::TREATMENT, "float"),
    (crate::identity::cutpaste::TREATMENT, "cutpaste"),
    (crate::identity::palace::TREATMENT, "palace"),
    (crate::identity::twopass::TREATMENT, "twopass"),
    (crate::identity::rasterrush::TREATMENT, "rasterrush"),
    (crate::identity::windowshade::TREATMENT, "windowshade"),
    (
        crate::identity::networkneighbor::TREATMENT,
        "networkneighbor",
    ),
    (crate::identity::workbench::TREATMENT, "workbench"),
    (crate::identity::tracker::TREATMENT, "tracker"),
    (crate::identity::pinstripe::TREATMENT, "pinstripe"),
    (crate::identity::professional::TREATMENT, "professional"),
    (crate::identity::workplace::TREATMENT, "workplace"),
    (crate::identity::photon::TREATMENT, "photon"),
    (crate::identity::inspector::TREATMENT, "inspector"),
    (crate::identity::ready::TREATMENT, "ready"),
    (crate::identity::borderload::TREATMENT, "borderload"),
    (crate::identity::greendesk::TREATMENT, "greendesk"),
    (crate::identity::filer::TREATMENT, "filer"),
    (crate::identity::onebit::TREATMENT, "onebit"),
];

/// The declared list is the treatments `Style::of` draws something other than
/// the fallback for, plus Callsign itself: a treatment the list names draws its
/// own style, and a treatment that draws its own style is named.
#[test]
fn the_shipped_list_names_exactly_the_treatments_this_build_draws() {
    let drawn: Vec<u8> = (Treatment::MIN..=Treatment::MAX)
        .map(|id| Treatment::new(id).expect("an ID this build carries"))
        .filter(|treatment| {
            *treatment == Treatment::CALLSIGN || Style::of(*treatment) != Style::Callsign
        })
        .map(Treatment::id)
        .collect();
    let listed: Vec<u8> = SHIPPED.iter().map(|(id, _)| *id).collect();
    assert_eq!(listed, drawn, "the shipped list and Style::of disagree");
}

/// Each treatment once, in treatment order, under a name a capture file can
/// carry: lower-case ASCII, no space, and no two treatments sharing one.
#[test]
fn the_shipped_list_is_ordered_and_named_once() {
    let ids = SHIPPED.iter().map(|(id, _)| *id);
    assert!(
        ids.clone()
            .zip(ids.skip(1))
            .all(|(before, after)| before < after),
        "the shipped list is not in treatment order, or states an ID twice",
    );
    let names: Vec<&str> = SHIPPED.iter().map(|(_, name)| *name).collect();
    for name in &names {
        assert!(
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
            "{name}: a capture-file name is lower-case ASCII",
        );
    }
    let mut seen = names.clone();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), names.len(), "two treatments share a name");
}
