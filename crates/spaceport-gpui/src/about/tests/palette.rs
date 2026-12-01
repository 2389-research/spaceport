//! The four faces the wordmark is painted in, on both kinds of stage a theme
//! makes: one bright enough for a face to step down from, and one so dark that
//! the step has to climb instead.

use super::*;
use crate::about::effects::ramp;
use crate::about::mark::{self, Bevel};
use crate::config::Theme;
use crate::contrast::{luminance, ratio};

/// How far a face must stand off the face beside it: below this the bevel reads
/// as one slab rather than as strokes turned to and away from the light.
const FACE: f32 = 1.4;

/// How far a face, and the drop shadow, must stand off the stage they are drawn
/// on, so neither sinks into it.
const STAGE: f32 = 1.5;

/// Every built-in theme paints a bevel and a shadow rather than a slab: four
/// distinct faces, a shade below the body it darkens, and a shadow clear of the
/// stage. The shadow leaves the ground in whichever direction has room — down a
/// bright stage, up a near-black one — so both directions are read here and a
/// rule that stops branching fails.
#[test]
fn every_theme_separates_the_wordmarks_four_faces() {
    let (mut bright, mut dark) = (Vec::new(), Vec::new());
    for name in Theme::BUILTIN_NAMES {
        let theme = Theme::builtin(name).unwrap_or_else(|| panic!("missing theme {name}"));
        let ink = mark::Palette::of(&theme);
        let (body, hi, shade, shadow) = (
            ink.color(Bevel::Body),
            ink.color(Bevel::Hi),
            ink.color(Bevel::Shade),
            ink.color(Bevel::Shadow),
        );
        let ground = theme.background;

        let mut faces = [body, hi, shade, shadow];
        faces.sort_unstable();
        for pair in faces.windows(2) {
            assert!(pair[0] != pair[1], "{name}: a face painted twice");
        }

        // The light comes from above: the foot of a stroke is always the darker
        // face, and no face lands on the stage behind it.
        assert!(
            ratio(body, shade) >= FACE,
            "{name}: the bevel's step is {:.2}",
            ratio(body, shade)
        );
        assert!(
            ratio(shade, ground) >= STAGE,
            "{name}: the shade sinks into the stage at {:.2}",
            ratio(shade, ground)
        );
        assert!(
            ratio(shadow, ground) >= STAGE,
            "{name}: the shadow sinks into the stage at {:.2}",
            ratio(shadow, ground)
        );

        if ramp::darkens(ground) {
            assert!(
                luminance(shadow) < luminance(ground),
                "{name}: a shadow lifted off a bright stage"
            );
            bright.push(name);
        } else {
            assert!(
                luminance(shadow) > luminance(ground),
                "{name}: a shadow dropped into a dark stage"
            );
            // A bright stage separates the lit face by hue alone, where a theme
            // draws its bright slot level with its body; a dark one has to lift
            // it, or the top of a stroke reads as part of the side below it.
            assert!(
                luminance(hi) > luminance(body),
                "{name}: the lit face sits level with the body"
            );
            dark.push(name);
        }
    }
    assert!(
        !bright.is_empty() && !dark.is_empty(),
        "the themes read only one kind of stage: {bright:?} {dark:?}"
    );
}
