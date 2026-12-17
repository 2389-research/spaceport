//! Checks the ring's two bands: the accent inside, a text color outside, with
//! an edge between them on every bundled theme.
use super::*;
use core::prelude::v1::test;
use spaceport_settings::contrast::ratio;

/// The ring starts at the control's edge, so a spread the other way would
/// draw outside it, and a blur would soften the edge the bands need.
#[test]
fn the_ring_draws_inside_the_control_without_a_blur() {
    let theme = Theme::default();
    let shadows = ring(&theme);
    assert_eq!(shadows.len(), 2, "one band per color");
    for shadow in &shadows {
        assert!(shadow.inset, "the ring draws inside the control");
        assert_eq!(shadow.offset, point(px(0.), px(0.)));
        assert_eq!(shadow.blur_radius, px(0.));
    }
    let spreads: Vec<Pixels> = shadows.iter().map(|shadow| shadow.spread_radius).collect();
    assert_eq!(spreads, [px(ACCENT + EDGE), px(ACCENT)], "outer band first");
}

/// The bands are the theme's accent and the text color furthest from it, so
/// the ring never paints a color the theme does not show.
#[test]
fn the_bands_are_the_accent_and_a_text_color() {
    let theme = Theme::default();
    assert_eq!(
        bands(&theme),
        [
            (edge_color(&theme), ACCENT + EDGE),
            (theme.primary(), ACCENT)
        ]
    );
    // The band is one of the theme's own text colors.
    assert!([theme.background, theme.foreground].contains(&edge_color(&theme)));
}

/// A selected tab is washed in the accent, which can hide the accent band.
/// The band outside it is the text color the accent stands furthest from, so
/// the edge between the two bands still shows on every theme the app ships.
#[test]
fn the_bands_keep_an_edge_on_every_bundled_theme() {
    for name in Theme::BUILTIN_NAMES {
        let theme = Theme::builtin(name).unwrap_or_else(|| panic!("{name} is built in"));
        let [(outer, _), (inner, _)] = bands(&theme);
        let edge = ratio(outer, inner);
        assert!(
            edge >= 3.,
            "{name}: the bands stand {edge:.2}:1 apart, under the 3:1 a control needs"
        );
    }
}
