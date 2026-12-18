//! The ceiling a filled shape is held under: a fill is broad, so no study shows
//! one past a quarter of the panel, however bright the opacity it was drawn at.

use super::*;

/// The most a filled shape may show after [`GAIN`], whatever the study asked
/// for: the handoff's rule, and what keeps the rows over a fill readable.
const CEILING: f32 = 0.25;

/// No filled shape of any family's frame shows past [`CEILING`], and the survey
/// found each family's fills: a family that stopped filling its shapes would
/// pass a ceiling on its own.
#[test]
fn no_fill_shows_past_a_quarter() {
    let mut counted = [0; 3];
    for (w, h) in [(232., 900.), (900., 780.)] {
        for seconds in [0., 4.5, 9.] {
            for study in 0..10 {
                let alien = crate::ambient::alien::frame(study, w, h, seconds, &[], 0.5, false);
                counted[0] += fills_within(&alien, "alien", study);
                let duty = crate::ambient::duty_cycle::frame(study, w, h, seconds, &[], 0.5, false);
                counted[1] += fills_within(&duty, "duty cycle", study);
            }
            for study in 0..16 {
                let exo = crate::ambient::exo::frame(study, w, h, seconds, &[], 0.5, false);
                counted[2] += fills_within(&exo, "exo", study);
            }
        }
    }
    assert!(
        counted.iter().all(|&fills| fills > 0),
        "fills by family: {counted:?}"
    );
}

/// How many filled shapes `frame` draws, each of them asserted under
/// [`CEILING`].
fn fills_within(frame: &Frame, family: &str, study: usize) -> usize {
    let mut fills = 0;
    for draw in &frame.draws {
        if let Draw::Path { width, alpha, .. } = draw
            && *width == 0.
        {
            fills += 1;
            assert!(*alpha <= CEILING, "{family} {study}: {draw:?}");
        }
    }
    fills
}

/// A fill drawn well past the ceiling shows the ceiling's own value: the
/// handoff's 0.2212 lifted by the gain.
#[test]
fn a_fill_drawn_past_the_ceiling_shows_the_ceiling() {
    let mut out = Vec::new();
    let gap = crate::ambient::stage::stage(0, 232., 900., &[], false);
    let mut g = G::new(0, 232., 0., 0.5, gap, &mut out);
    g.path(&[(0., 0.), (10., 10.)], 1., 0., Ink::Primary);
    let Draw::Path { alpha, .. } = &out[0] else {
        unreachable!("a fill is drawn as a path")
    };
    assert!((alpha - FILL_CEILING * GAIN).abs() < 1e-6, "{alpha}");
}
