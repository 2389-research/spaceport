//! The Vector lettering: the nine contours' decode, the styles that shape them,
//! and the knockout and face passes that draw them. Every expected value here
//! is the one the dev kit's own C produces for the same call.

use super::*;
use crate::about::render::glyphs;
use crate::about::session::Palette;

/// A page the drawing shows through, so the knockout and the face can be told
/// apart by which ink a sample carries.
fn page() -> Surface {
    Surface::filled(vector::WIDTH, vector::HEIGHT, [0, 0, 0, 0])
}

fn inks() -> palette::Ink {
    palette::Ink::resolve(0, Palette::FullColor, false, false, 0xffffff)
}

fn placed(style: glyphs::Style, face: glyphs::Face) -> glyphs::Lettering {
    glyphs::Lettering {
        face,
        hidden: false,
        origin: vector::Pos { x: 199., y: 191. },
        scale: 1.32,
        style,
    }
}

/// How many samples the drawing reached at all.
fn reached(page: &Surface) -> usize {
    page.pixels()
        .iter()
        .filter(|pixel| pixel[3] == 0xff)
        .count()
}

#[test]
fn the_nine_contours_decode_into_their_runs() {
    let contours = glyphs::contours();
    assert_eq!(contours.len(), 9);
    // Four pen lifts split the nine contours into thirteen runs.
    let runs: usize = contours.iter().map(|contour| contour.runs.len()).sum();
    assert_eq!(runs, 13);
    // Line 0 opens on the pair `T`,`D`: the letters offset from `A`, the line
    // advanced four steps back and the figure centred.
    assert_eq!(
        contours[0].runs[0][0],
        glyphs::Lattice { x: -94.5, y: -9.5 }
    );
    // A space is dropped, so the sixth contour's pairs still line up: nine
    // points in one run.
    assert_eq!(contours[6].runs.len(), 1);
    assert_eq!(contours[6].runs[0].len(), 9);
    // A `!` lifts the pen, so the third contour is two runs of six and two.
    assert_eq!(contours[2].runs.len(), 2);
    assert_eq!(contours[2].runs[0].len(), 6);
    assert_eq!(contours[2].runs[1].len(), 2);
}

#[test]
fn a_style_shapes_the_lattice_before_the_scene_draws_it() {
    let point = glyphs::Lattice { x: 1., y: 0. };
    let plain = placed(glyphs::Style::Plain, glyphs::Face::Disc);
    assert_eq!(
        glyphs::at(plain, 0, point, 0.),
        vector::Pos {
            x: 199. + 1.32,
            y: 191.
        }
    );

    // The rotation turns the point a quarter-ish radian: `x` gains and `y`
    // gives up .24 of the lattice unit.
    let turned = placed(glyphs::Style::Rotate, glyphs::Face::Disc);
    assert_eq!(
        glyphs::at(turned, 0, point, 0.),
        vector::Pos {
            x: 199. + 0.97 * 1.32,
            y: 191. - 0.24 * 1.32
        }
    );

    // The slant leans the taller a letter gets: the same point higher up lands
    // further right.
    let leaning = placed(glyphs::Style::Slant, glyphs::Face::Disc);
    let high = glyphs::at(leaning, 0, glyphs::Lattice { x: 1., y: -6. }, 0.);
    let low = glyphs::at(leaning, 0, glyphs::Lattice { x: 1., y: 6. }, 0.);
    assert!(high.x - low.x > 3., "{high:?} {low:?}");

    // The wave is the one style that reads the instant.
    let wave = placed(glyphs::Style::Wave, glyphs::Face::Disc);
    let now = glyphs::at(wave, 0, point, 0.);
    let later = glyphs::at(wave, 0, point, 1.);
    assert_ne!(now, later);
    // On the figure's own axis the wave has nothing to add at t = 0.
    assert_eq!(
        glyphs::at(wave, 0, glyphs::Lattice { x: 0., y: 0. }, 0.),
        vector::Pos { x: 199., y: 191. }
    );

    // The stacked style sets the lower half of the figure beside the upper one.
    let stacked = placed(glyphs::Style::Blocks, glyphs::Face::Disc);
    let upper = glyphs::at(stacked, 0, point, 0.);
    let lower = glyphs::at(stacked, 5, point, 0.);
    assert!(upper.x - lower.x > 100. * 1.32, "{upper:?} {lower:?}");
    assert!(lower.y > upper.y);
}

/// H skips both passes: the page the lettering would have drawn on keeps every
/// sample clear.
#[test]
fn hidden_lettering_draws_nothing() {
    let mut page = page();
    let mut hidden = placed(glyphs::Style::Plain, glyphs::Face::Disc);
    hidden.hidden = true;
    glyphs::draw(&mut page, hidden, &inks(), 0.);
    assert_eq!(reached(&page), 0);
}

/// The knockout is laid under the face: a soft ring of ground colour reaches
/// past the face's own radius, and the face itself is stamped at full ink.
#[test]
fn the_knockout_lies_under_the_face() {
    let mut page = page();
    let inks = inks();
    glyphs::draw(
        &mut page,
        placed(glyphs::Style::Plain, glyphs::Face::Disc),
        &inks,
        0.,
    );
    let face = page
        .pixels()
        .iter()
        .filter(|pixel| **pixel == inks.front)
        .count();
    assert!(face > 0, "the face pass drew nothing");
    // The knockout's own ring: reached, but far darker than the face ink.
    let knockout = page
        .pixels()
        .iter()
        .filter(|pixel| pixel[3] == 0xff && pixel[0] < inks.front[0] / 2)
        .count();
    assert!(knockout > 0, "the knockout pass drew nothing");
}

/// The contours are stroked, not filled: the counters inside the wordmark stay
/// clear at the sample the kit's own C leaves untouched.
#[test]
fn the_strokes_leave_the_counters_open() {
    let mut page = page();
    glyphs::draw(
        &mut page,
        placed(glyphs::Style::Plain, glyphs::Face::Disc),
        &inks(),
        0.,
    );
    // Two counters of the wordmark, measured off the C's own raster of this
    // call.
    for (x, y) in [(534, 381), (190, 371)] {
        assert_eq!(
            page.pixels()[y * page.width() + x][3],
            0,
            "the counter at ({x}, {y}) was painted"
        );
    }
}

/// The four faces are four drawings, and the three a scene's own name picks
/// are not variations of the plain one: Relay adds a hot counter-dot under every
/// sample, and Burn's and Bounce's boxes are their own pictures.
#[test]
fn a_scene_face_is_its_own_drawing() {
    let inks = inks();
    let draw = |face| {
        let mut page = page();
        glyphs::draw(&mut page, placed(glyphs::Style::Slant, face), &inks, 0.);
        page
    };
    let disc = draw(glyphs::Face::Disc);
    let relay = draw(glyphs::Face::Relay);
    let burn = draw(glyphs::Face::Burn);
    let bounce = draw(glyphs::Face::Bounce);
    for other in [&relay, &burn, &bounce] {
        assert_ne!(disc.pixels(), other.pixels());
    }
    assert_ne!(relay.pixels(), burn.pixels());
    assert_ne!(burn.pixels(), bounce.pixels());

    // Only Relay draws the hot ink, and only under a sample: a warm sample is
    // one whose channels fall the way the eye reads the scene's hot colour.
    let warm = |page: &Surface| {
        page.pixels()
            .iter()
            .filter(|pixel| pixel[0] > pixel[1] && pixel[1] > pixel[2] && pixel[0] > 0x80)
            .count()
    };
    assert_eq!(warm(&disc), 0);
    assert!(warm(&relay) > 0, "the relay counter-dot is missing");
}
