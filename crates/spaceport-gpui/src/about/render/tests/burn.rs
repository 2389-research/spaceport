//! Burn Rate: the icosahedron both treatments draw, the three cages'
//! counter-rotation, the right-hand waveform that stays clear of the name, the
//! flame ramp the Pixel furnace scrolls through, both treatments' frames, and
//! §03's three Checks as named tests.

use super::*;
use crate::about::model::Receipts;
use crate::about::render::burn;
use crate::about::render::glyphs;
use crate::about::render::mask::{ARTWORK, Cache};
use crate::about::render::palette::Ink;
use crate::about::render::relay::Point;
use crate::about::render::score;
use crate::about::render::vector::{self, Pos};
use crate::about::session::Palette;

/// The reader's tint. Burn Rate is drawn in Full color, which resolves its inks
/// without reading it; the kit's own capture passes the same neutral.
const TINT: u32 = 0x95_d9_cd;

/// The row the waveform's strokes rise from, as the kit writes it, and the row
/// its beads sit above.
const WAVE_ROW: f32 = 306.;
const BEAD_ROW: f32 = 302.;
/// How far the knockout pass around a letter reaches, in lattice steps.
const KNOCKOUT: f32 = 2.15;

/// The three cages' turn about x, in radians a second: the middle one turns the
/// other way from the two either side of it.
const RATES: [f32; 3] = [0.27, -0.4, 0.27];

/// The instants a Check samples, covering more than one bar of the scene's own
/// tempo.
const INSTANTS: [f32; 5] = [0., 0.4, 1.25, 2., 3.1];

/// The inks the scene is drawn in.
fn inks(mode: Palette, pixel: bool) -> Ink {
    Ink::resolve(burn::RENDERER, mode, false, pixel, TINT)
}

/// A Vector frame of the scene alone at `t`, on the ground the stage clears it
/// to. The edge scales and the score strips the frame wears are drawn outside
/// everything these checks measure.
fn vector(t: f32, lettering: bool) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    burn::draw_vector(&mut surface, &inks, t, lettering, &Receipts::default());
    surface
}

/// A Pixel frame of the scene at `t`, plate and all.
fn pixel(t: f32) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    burn::draw_pixel(
        &mut surface,
        &inks,
        t,
        true,
        &mut plate,
        &Receipts::default(),
    );
    surface
}

/// The colour the sample nearest the logical point `x`, `y` holds.
fn sample_at(surface: &Surface, x: f32, y: f32) -> Rgba {
    surface.pixels()[(y * 2.) as usize * surface.width() + (x * 2.) as usize]
}

/// How far `from` is from `to`, in the treatment's own units.
fn apart(from: Pos, to: Pos) -> f32 {
    ((from.x - to.x) * (from.x - to.x) + (from.y - to.y) * (from.y - to.y)).sqrt()
}

/// How long the vector `point` is.
fn length(point: Point) -> f32 {
    (point.x * point.x + point.y * point.y + point.z * point.z).sqrt()
}

/// How far `from` is from `to` in three dimensions.
fn distance(from: Point, to: Point) -> f32 {
    length(Point {
        x: from.x - to.x,
        y: from.y - to.y,
        z: from.z - to.z,
    })
}

/// The dot product the kit tests an edge against, on the unrotated vertices.
fn dot(from: Point, to: Point) -> f32 {
    from.x * to.x + from.y * to.y + from.z * to.z
}

/// The kick the scene is drawn at, which is what a cage's reach is measured
/// against.
fn kick(t: f32) -> f32 {
    score::kick(score::beat(t, burn::BPM))
}

/// How bright a colour is: the kit's own luminance, which is what tells a pale
/// stop of the flame from a violet one.
fn lum(colour: Rgba) -> f32 {
    f32::from(colour[0]) * 0.25 + f32::from(colour[1]) * 0.62 + f32::from(colour[2]) * 0.13
}

/// §03's Check: the inner cage counter-rotates. Each cage is turned about x and
/// then about y, one angle per cage per frame, and the angles alternate in sign
/// — so a cage turns back against the one beside it instead of the three turning
/// as one solid.
#[test]
fn the_inner_cage_counter_rotates() {
    // The angle the kit turns each cage by, read off the cages themselves: a
    // cage's own offset at rest, and its rate a second later.
    for (index, rate) in RATES.iter().enumerate() {
        assert_eq!(burn::cage(index, 0., 0.).about_x, index as f32 * 0.48);
        assert_eq!(
            burn::cage(index, 1., 0.).about_x,
            rate + index as f32 * 0.48
        );
        // Every cage is turned about y by the same angle: only x alternates.
        assert_eq!(burn::cage(index, 1., 0.).about_y, 0.31 + index as f32);
    }
    for (index, pair) in RATES.windows(2).enumerate() {
        assert_eq!(
            pair[1].signum(),
            -pair[0].signum(),
            "cages {index} and {} turn the same way",
            index + 1
        );
    }

    // ... and the drawing follows: the first vertex is on the cage's z axis, so
    // its turned x is the first turn alone, and it moves one way on the cage
    // that turns forward and the other on the cage that turns back.
    let shift = |index: usize, from: f32, to: f32| {
        burn::cage(index, to, 0.).turned[0].x - burn::cage(index, from, 0.).turned[0].x
    };
    assert!(shift(0, 0.1, 0.2) > 0., "the outer cage turns forward");
    assert!(shift(1, 0.1, 0.2) < 0., "the middle cage turns back");
    assert!(shift(2, 0.1, 0.2) > 0., "the inner cage turns forward");
    assert_ne!(shift(0, 0.1, 0.2), shift(2, 0.1, 0.2));

    // The turn is a rotation — a vertex keeps its length — and the three cages
    // are drawn one inside the other.
    let mut depths = Vec::new();
    for index in 0..3 {
        let cage = burn::cage(index, 0., 0.);
        for (turned, before) in cage.turned.iter().zip(burn::CAGE_VERTICES.iter()) {
            assert!(
                (length(*turned) - length(*before)).abs() < 1e-4,
                "cage {index} changed a vertex's length"
            );
        }
        depths.push(apart(cage.projected[4], burn::CENTRE));
    }
    assert!(
        depths[0] > depths[1] && depths[1] > depths[2],
        "the cages are drawn at {depths:?}, not one inside the other"
    );
}

/// §03's Check: the topology stays fixed at every angle. The thirty edges are
/// the icosahedron's — every pair whose unrotated dot product reaches one, five
/// to each vertex — and they are read from the vertices alone, so no angle and
/// no instant can add or lose one.
#[test]
fn the_topology_stays_fixed_at_every_angle() {
    // The twelve vertices are the cyclic permutations of (0, ±1, ±φ), where φ is
    // the golden ratio itself and not merely a number of that shape.
    let phi = burn::PHI;
    assert!((phi * phi - (phi + 1.)).abs() < 1e-5, "φ is {phi}");
    for (index, vertex) in burn::CAGE_VERTICES.iter().enumerate() {
        let spread = [vertex.x.abs(), vertex.y.abs(), vertex.z.abs()];
        assert_eq!(spread.iter().filter(|held| **held == 0.).count(), 1);
        assert_eq!(spread.iter().filter(|held| **held == 1.).count(), 1);
        assert_eq!(
            spread
                .iter()
                .filter(|held| (**held - phi).abs() < 1e-6)
                .count(),
            1,
            "vertex {index} is {vertex:?}, not a permutation"
        );
        assert!((dot(*vertex, *vertex) - (1. + phi * phi)).abs() < 1e-4);
    }

    // The kit asks the dot-product question inside its drawing loop; the answer
    // is the same thirty pairs at every angle, and the baked table is that set.
    let mut wanted: Vec<(usize, usize)> = Vec::new();
    for later in 0..burn::VERTICES {
        for earlier in 0..later {
            if dot(burn::CAGE_VERTICES[later], burn::CAGE_VERTICES[earlier]) >= 1. {
                wanted.push((later, earlier));
            }
        }
    }
    assert_eq!(wanted.len(), burn::EDGE_COUNT);
    let mut baked: Vec<(usize, usize)> = burn::EDGES.to_vec();
    baked.sort_unstable();
    wanted.sort_unstable();
    assert_eq!(baked, wanted, "the baked edges are not the icosahedron's");

    // Five neighbours each, and no vertex left out.
    for vertex in 0..burn::VERTICES {
        let neighbours = burn::EDGES
            .iter()
            .filter(|(from, to)| *from == vertex || *to == vertex)
            .count();
        assert_eq!(neighbours, 5, "vertex {vertex} has {neighbours} neighbours");
    }

    // Both treatments read that one table, and at every instant an edge is still
    // an edge: a chord of a turned solid keeps its two ends apart.
    for t in INSTANTS {
        for index in 0..3 {
            let cage = burn::cage(index, t, kick(t));
            let solid = burn::solid(index, t, kick(t));
            for &(from, to) in &burn::EDGES {
                assert!(from > to, "the kit walks i up and k below it");
                assert!(
                    apart(cage.projected[from], cage.projected[to]) > 1.,
                    "cage {index} edge {from}-{to} collapsed at {t}"
                );
                assert!(
                    apart(solid.projected[from], solid.projected[to]) > 1.,
                    "solid {index} edge {from}-{to} collapsed at {t}"
                );
            }
            // ... and the projection does follow the angle.
            assert_ne!(
                cage.projected,
                burn::cage(index, t + 0.01, kick(t)).projected
            );
        }
    }
}

/// §03's Check: the right-hand waveform never clips the title, including at a
/// kick peak. The waveform's tallest crest, and the bead on its tip, stay above
/// the lowest row the name's own knockout reaches, at every instant.
#[test]
fn the_waveform_never_clips_the_title() {
    assert_eq!(burn::NAME.origin, Pos { x: 584., y: 192. });
    assert_eq!(burn::NAME.scale, 1.39);
    assert_eq!(burn::NAME.style, glyphs::Style::Slant);
    assert_eq!(burn::NAME.face, glyphs::Face::Burn);

    // The lowest sample of the name: the lattice's last row, shaped by the slant
    // (which moves a point across, never down) and scaled. The knockout pass dots
    // the ground over the strokes, so that reach is the name's floor.
    let mut lowest: f32 = f32::MIN;
    let mut samples = 0;
    for contour in glyphs::contours() {
        for run in &contour.runs {
            for point in run {
                lowest = lowest.max(glyphs::at(burn::NAME, contour.line, *point, 0.).y);
                samples += 1;
            }
        }
    }
    assert!(samples > 40, "only {samples} lattice points");
    let name_floor = lowest + KNOCKOUT * burn::NAME.scale;

    // The tallest the waveform and its bead ever stand, swept across four bars
    // of the scene's own tempo — a peak of the kick is inside the sweep, since
    // the kick is at one at every beat.
    let mut crest = f32::MAX;
    let mut bead = f32::MAX;
    for step in 0..161 {
        let t = step as f32 * 0.02;
        let kick = kick(t);
        for index in 0..134 {
            let stroke = burn::flame(index, t, kick);
            crest = crest.min(WAVE_ROW - stroke.rise);
            bead = bead.min(BEAD_ROW - stroke.rise);
        }
    }
    assert_eq!(kick(0.), 1.);
    assert!(
        crest > name_floor,
        "the waveform reaches {crest}, the name down to {name_floor}"
    );
    assert!(
        bead > name_floor,
        "a bead reaches {bead}, the name down to {name_floor}"
    );
    assert!(crest > 0., "the crest {crest} climbs off the frame");
}

/// The name is the kit's own lettering for Burn Rate: the slanted style in the
/// stencil face whose boxes skip the figure's middle, and hiding it leaves the
/// rest of the drawing alone.
#[test]
fn the_name_is_the_kits_burn_face() {
    let with = vector(2., true);
    let without = vector(2., false);
    let mut differing = 0;
    for (index, (shown, hidden)) in with.pixels().iter().zip(without.pixels()).enumerate() {
        if shown == hidden {
            continue;
        }
        differing += 1;
        let column = (index % vector::WIDTH) as f32 / 2.;
        let row = (index / vector::WIDTH) as f32 / 2.;
        assert!(
            (415. ..=765.).contains(&column) && (168. ..=216.).contains(&row),
            "the lettering reaches ({column}, {row})"
        );
    }
    assert!(differing > 5_000, "the name draws {differing} samples");
    // The stencil leaves the figure's middle band out, so the drawing behind the
    // name still shows through it.
    assert_ne!(
        sample_at(&with, burn::NAME.origin.x, burn::NAME.origin.y + 2.),
        inks(Palette::FullColor, false).front
    );
}

/// The three cages are drawn inside the encoder's scale and never outside it,
/// and the outer cage's six receding copies lie on the lines from its vertices
/// to the encoder's middle.
#[test]
fn the_cages_turn_inside_the_encoder() {
    for t in INSTANTS {
        let kick = kick(t);
        for index in 0..3 {
            let cage = burn::cage(index, t, kick);
            for at in &cage.projected {
                let radius = apart(*at, burn::CENTRE);
                assert!(radius < 179., "cage {index} reaches {radius} at {t}");
            }
        }
    }
    let cage = burn::cage(0, 2., kick(2.));
    for &outer in &cage.projected {
        for copy in 1..=6 {
            let at = burn::towards(outer, copy as f32 / 7.);
            let reach = apart(at, burn::CENTRE);
            assert!(reach < apart(outer, burn::CENTRE));
            // The copy is on the segment: its two coordinates are in the same
            // ratio to the vertex's as the middle's are.
            assert!(
                ((outer.x - burn::CENTRE.x) * (at.y - burn::CENTRE.y)
                    - (outer.y - burn::CENTRE.y) * (at.x - burn::CENTRE.x))
                    .abs()
                    < 0.01
            );
        }
    }
}

/// The Pixel solids are the same cages projected about the other middle: the
/// near one is stamped largest, every vertex is pushed out from (240, 132) by
/// one depth, and a still of them is nothing like the ground they start on.
#[test]
fn the_solid_is_projected_about_the_pixels_own_middle() {
    let t = 2.;
    let pulse = kick(t);
    let near = burn::solid(0, t, pulse);
    let middle = burn::solid(1, t, pulse);
    let far = burn::solid(2, t, pulse);
    let spread = |cage: &burn::Cage| {
        (0..burn::VERTICES)
            .map(|vertex| apart(cage.projected[vertex], Pos { x: 240., y: 132. }))
            .fold(0f32, f32::max)
    };
    assert!(
        spread(&near) > spread(&middle) && spread(&middle) > spread(&far),
        "the solids are not drawn one in front of the other"
    );
    for (vertex, (turned, at)) in near.turned.iter().zip(near.projected.iter()).enumerate() {
        let (turned, at) = (*turned, *at);
        // One depth for the whole vertex: the projection is a scale about the
        // Pixel middle, so both axes grow by the same factor.
        let across = at.x - 240.;
        let down = at.y - 132.;
        assert!(
            (across * turned.y - down * turned.x).abs() < 1e-2,
            "vertex {vertex} is not on its own ray"
        );
        assert_eq!(across.signum(), turned.x.signum());
        assert_eq!(down.signum(), turned.y.signum());
    }
    let ground = inks(Palette::FullColor, true).ground;
    let lit = pixel(t).pixels().iter().filter(|at| **at != ground).count();
    assert!(lit > 40_000, "the furnace painted {lit} pixels");
}

/// The furnace is ramped through the flame: cold at the top of the frame and as
/// pale as a flame at its foot, scrolling upward on the clock, ember by ember.
#[test]
fn the_furnace_scrolls_up_through_the_flame_ramp() {
    let column = |rows: std::ops::Range<usize>| {
        let total: f32 = rows
            .clone()
            .map(|row| lum(burn::ember(240, row, 0., 0.)))
            .sum();
        total / rows.count() as f32
    };
    let (top, foot) = (column(0..70), column(200..270));
    assert!(foot > top * 1.5, "the foot is {foot}, the top {top}");

    // The darkest stop and the fire's own orange are both reached down a column.
    let reached: Vec<Rgba> = (0..pixel::HEIGHT)
        .map(|row| burn::ember(240, row, 0., 0.))
        .collect();
    for stop in [0x10051d_u32, 0xfff6ab] {
        assert!(
            reached.contains(&palette::rgb(stop)),
            "the ramp never reaches {stop:#08x}"
        );
    }

    // The field scrolls: a second later the same row is a different ember, and
    // so is the row beside it.
    assert_ne!(burn::ember(240, 200, 0., 0.), burn::ember(240, 200, 1., 0.));
    assert_ne!(burn::ember(240, 200, 0., 0.), burn::ember(241, 200, 0., 0.));
    // The beat warms it: the same ember is paler at the top of a bar.
    assert!(lum(burn::ember(240, 100, 0., 1.)) > lum(burn::ember(240, 100, 0., 0.)));
}

/// The residue a committed switch out of Deep Packet leaves on Burn Rate, read
/// through the model at `t`, so the sparks are where the model put them.
fn residue_sparks(t: f32) -> Receipts {
    let tips: Vec<crate::about::model::Sample> = (0..24)
        .map(|index| crate::about::model::Sample {
            channel: index as u8 % 4,
            feature: index as u32,
            point: crate::about::model::Point {
                x: index as f32 / 24.,
                y: (index % 6) as f32 / 5.,
            },
            tangent: 0.3 * index as f32,
        })
        .collect();
    let mut model = crate::about::model::Model::new(
        crate::about::model::Mode::Generative(crate::about::model::Seed::fixed(0x2389)),
        false,
    );
    model.advance(0.5);
    model.present(&tips);
    model.leave(crate::about::Scene::DeepPacket);
    model.advance(f64::from(t));
    model.receipts(crate::about::Scene::BurnRate, t)
}

/// A Vector frame at `t` carrying `receipts`.
fn vector_with(t: f32, lettering: bool, receipts: &Receipts) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    burn::draw_vector(&mut surface, &inks, t, lettering, receipts);
    surface
}

/// A Pixel frame at `t` carrying `receipts`, the plate stamped or left out.
fn pixel_with(t: f32, lettering: bool, receipts: &Receipts) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    burn::draw_pixel(&mut surface, &inks, t, lettering, &mut plate, receipts);
    surface
}

/// A residue spark burns in the band the scene's own sparks climb, and nowhere
/// else: every sample the marks change is inside that band.
#[test]
fn the_residue_sparks_burn_in_the_spark_band() {
    let t = 1.2;
    let receipts = residue_sparks(t);
    let bare = vector(t, true);
    let marked = vector_with(t, true, &receipts);
    let reach = 8.;
    let mut changed = 0;
    for row in 0..vector::HEIGHT {
        for column in 0..vector::WIDTH {
            let index = row * vector::WIDTH + column;
            if bare.pixels()[index] == marked.pixels()[index] {
                continue;
            }
            changed += 1;
            let (x, y) = (
                column as f32 * vector::UNITS_WIDTH / vector::WIDTH as f32,
                row as f32 * vector::UNITS_HEIGHT / vector::HEIGHT as f32,
            );
            assert!(
                (burn::SPARK_LEFT - reach..=burn::SPARK_LEFT + burn::SPARK_SPAN + reach)
                    .contains(&x)
                    && (burn::SPARK_ORIGIN - burn::SPARK_CLIMB - reach
                        ..=burn::SPARK_ORIGIN + reach)
                        .contains(&y),
                "a spark changed ({x}, {y}), off the band"
            );
        }
    }
    assert!(changed > 0, "the scene drew no residue spark at all");

    let bare = pixel_with(t, true, &Receipts::default());
    let marked = pixel_with(t, true, &receipts);
    assert!(
        bare.pixels() != marked.pixels(),
        "the Pixel furnace drew no residue spark at all"
    );
}
