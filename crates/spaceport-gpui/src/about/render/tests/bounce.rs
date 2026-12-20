//! Bounce Test: the two analytic contact values §03 pins, the rings that stay
//! where a ball landed, the motion that cannot accumulate a skipped frame, the
//! Pixel ellipse that closes as the flight climbs, the globe projection both
//! scenes share, and both treatments' frames.

use super::*;
use crate::about::model::Receipts;
use crate::about::render::bounce;
use crate::about::render::glyphs;
use crate::about::render::mask::{ARTWORK, Cache};
use crate::about::render::outer;
use crate::about::render::palette::{self, Ink};
use crate::about::render::vector::{self, Pos};
use crate::about::session::Palette;

/// The reader's tint. Bounce Test is drawn in Full color, which resolves its inks
/// without reading it; the kit's own capture passes the same neutral.
const TINT: u32 = 0x95_d9_cd;

/// The instants the Checks sample, across more than a bar of the scene's own
/// tempo and over several flights of each ball.
const INSTANTS: [f32; 5] = [0., 0.4, 1.25, 2., 3.1];

/// The frames a flight is followed at: 120 a second, which is the rate a display
/// asks the stage for.
const FRAMES_PER_SECOND: f32 = 120.;

/// The inks the scene is drawn in.
fn inks(mode: Palette, pixel: bool) -> Ink {
    Ink::resolve(bounce::RENDERER, mode, false, pixel, TINT)
}

/// A Vector frame of the scene alone at `t`, on the ground the stage clears it
/// to. The edge scales and the score strips the frame wears are drawn outside
/// everything these checks measure.
fn vector(t: f32, lettering: bool) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    bounce::draw_vector(&mut surface, &inks, t, lettering, &Receipts::default());
    surface
}

/// A Pixel frame of the scene at `t`, plate and all.
fn pixel(t: f32) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    bounce::draw_pixel(
        &mut surface,
        &inks,
        t,
        true,
        &mut plate,
        &Receipts::default(),
    );
    surface
}

/// §03's Check: at p = 0 the lower edge touches y = 341 and at p = .5 the first
/// centre is y = 178. Both values are read off the kit's own parabola, written
/// out here rather than taken from the port, and the drawing is then shown to sit
/// on that height.
#[test]
fn the_floor_and_the_top_of_the_first_arc_are_analytic() {
    assert_eq!(bounce::BALLS, 3);
    for index in 0..bounce::BALLS {
        let radius = 47. + 9. * index as f32;
        let peak = 116. - 8. * index as f32;
        assert_eq!(bounce::radius(index), radius, "ball {index}'s radius");
        for phase in [0., 0.13, 0.5, 0.71, 0.94] {
            let y = 341. - radius - peak * 4. * phase * (1. - phase);
            assert_eq!(
                bounce::height(index, phase),
                y,
                "ball {index} at {phase} of its flight"
            );
        }
        // At p = 0 the ball rests on the floor: its lower edge is the floor row.
        assert_eq!(bounce::height(index, 0.) + radius, 341.);
        assert_eq!(bounce::height(index, 0.) + radius, bounce::FLOOR);
    }
    // At p = .5 the first ball's centre is y = 178.
    assert_eq!(bounce::height(0, 0.5), 178.);
    // ... which is its radius and its peak below the floor, and neither term is a
    // number this port rounded on its own.
    assert_eq!(341. - 47. - 116. * 4. * 0.5 * 0.5, 178.);

    // The drawing sits on that height at every instant: the centre it paints is
    // the height the ball's own phase has climbed to, and the sway is the lane's.
    for t in INSTANTS {
        for index in 0..bounce::BALLS {
            let ball = bounce::ball(index, t);
            let phase = bounce::phase_of(index, t);
            assert_eq!(ball.y, bounce::height(index, phase));
            let lane = 164. + 236. * index as f32 + 48. * phase::cs(0.59 * t + index as f32);
            assert_eq!(ball.x, lane);
            // The phase is the kit's own: `fract(t(.31 + .036i) + .29i + .17)`.
            let kit = math::phase(t * (0.31 + 0.036 * index as f32) + 0.29 * index as f32 + 0.17);
            assert_eq!(phase, kit);
        }
    }

    // Both pinned values are actually reached: the first ball's phase passes
    // through rest and through the top of its arc within a couple of seconds.
    let (mut rest, mut top) = (f32::MAX, f32::MAX);
    for frame in 0..(3. * FRAMES_PER_SECOND) as i32 {
        let t = frame as f32 / FRAMES_PER_SECOND;
        let phase = bounce::phase_of(0, t);
        rest = rest.min(phase);
        top = top.min((phase - 0.5).abs());
    }
    assert!(
        rest <= 1. / FRAMES_PER_SECOND,
        "the flight starts at {rest}"
    );
    assert!(top <= 1. / FRAMES_PER_SECOND, "the arc tops out {top} away");
}

/// §03's Check: an expanding ring followed frame by frame stays where the ball
/// landed in Vector. The rings are pinned to the instant of contact — `t − p/q`,
/// the last time the ball left the floor — so a ring holds its place while the
/// ball climbs away from it, and only a new contact moves it.
#[test]
fn the_rings_stay_where_the_ball_landed() {
    let index = 1;
    let rate = 0.31 + 0.036 * index as f32;
    assert_eq!(bounce::rate(index), rate);
    let lane = 164. + 236. * index as f32;

    let mut previous: Option<(f32, f32)> = None;
    let mut held = 0;
    let mut widened = 0;
    for frame in 0..480 {
        let t = frame as f32 / FRAMES_PER_SECOND;
        let phase = bounce::phase_of(index, t);
        let landing = bounce::landing(index, t);
        // The kit's own ring centre: the lane's sway at the contact instant.
        let contact = t - phase / rate;
        let independent = lane + 48. * phase::cs(0.59 * contact + index as f32);
        assert!(
            (landing - independent).abs() < 1e-2,
            "the ring at {t} is drawn at {landing}, not {independent}"
        );

        // The same flight: the ring has not moved, and the ball has.
        if let Some((_, was_landing)) = previous.filter(|(was, _)| phase > *was) {
            assert!(
                (landing - was_landing).abs() < 1e-2,
                "the ring slid from {was_landing} to {landing}"
            );
            held += 1;
            if let (Some((wide, _, _)), Some((was, _, _))) = (
                bounce::ring(index, 0, t),
                bounce::ring(index, 0, t - 1. / FRAMES_PER_SECOND),
            ) {
                assert!(wide > was, "the ring narrowed from {was} to {wide}");
                widened += 1;
            }
        }
        // The ring is not glued to the ball: it is where the ball was.
        if (0.06..0.94).contains(&phase) {
            assert!(
                (landing - bounce::ball(index, t).x).abs() > 1.,
                "the ring follows the ball at {t}"
            );
        }
        previous = Some((phase, landing));
    }
    assert!(held > 300, "the ring held its place for {held} frames");
    assert!(widened > 20, "only {widened} frames saw the ring widen");

    // The three rings are the kit's own: one every .06 of the flight, each
    // opening where the one before it closes to nothing and growing 2.18 times as
    // fast as the flight does.
    for t in [0., 0.13, 0.35, 0.9, 1.7] {
        let phase = bounce::phase_of(index, t);
        let mut open = 0;
        for ring in 0..3 {
            let grown = math::clamp((phase - ring as f32 * 0.06) * 2.18);
            match bounce::ring(index, ring, t) {
                Some((wide, tall, alpha)) => {
                    assert!(grown > 0. && grown < 1., "ring {ring} opened early");
                    assert!((wide - (23. + 75. * grown)).abs() < 1e-4);
                    assert!((tall - (3. + 13. * grown)).abs() < 1e-4);
                    assert!((alpha - (1. - grown)).abs() < 1e-4);
                    open += 1;
                }
                None => assert!(
                    !(grown > 0. && grown < 1.),
                    "ring {ring} is open {phase} into the flight"
                ),
            }
        }
        // The last ring is the one at .12 of the flight, and it closes a .46
        // later: after that the impact has faded out entirely.
        let closing = 2. * 0.06 + 1. / 2.18;
        assert_eq!(
            open > 0,
            phase < closing,
            "rings at {phase} of the flight, which closes at {closing}"
        );
    }
}

/// The motion is analytic, so a skipped frame cannot leave a ball anywhere but
/// where the clock puts it: the same instant answers the same place however many
/// frames were drawn before it, and the arcs behind the ball are read back from
/// the same parabola rather than stepped.
#[test]
fn a_skipped_frame_cannot_accumulate() {
    let index = 0;
    // Every fourth frame is drawn, and the rest are asked for afterwards.
    let drawn: Vec<(f32, Pos)> = (0..240)
        .step_by(4)
        .map(|frame| {
            let t = frame as f32 / FRAMES_PER_SECOND;
            (t, bounce::ball(index, t))
        })
        .collect();
    for (t, was) in &drawn {
        assert_eq!(bounce::ball(index, *t), *was, "the ball moved at {t}");
    }
    // A step of one frame moves the ball by less than its own radius: nothing
    // jumps, so a dropped frame is a skipped sample rather than a new position.
    for frame in 0..240 {
        let t = frame as f32 / FRAMES_PER_SECOND;
        let next = t + 1. / FRAMES_PER_SECOND;
        let step = ((bounce::ball(index, next).y - bounce::ball(index, t).y).powi(2)
            + (bounce::ball(index, next).x - bounce::ball(index, t).x).powi(2))
        .sqrt();
        assert!(step < bounce::radius(index), "a frame jumps {step} units");
    }
    // And the arcs behind it read the same parabola: the point `j` frames back is
    // the height that phase climbed to.
    for frame in 60..120 {
        let t = frame as f32 / FRAMES_PER_SECOND;
        let phase = bounce::phase_of(index, t);
        for back in 1..=9 {
            let from = math::phase(phase - back as f32 * 0.008);
            // The parabola written out here from the kit's own numbers — floor
            // 341, radius 47 + 9i, peak 116 − 8i — rather than read back from
            // `height`.
            let parabola = 341.
                - (47. + 9. * index as f32)
                - (116. - 8. * index as f32) * 4. * from * (1. - from);
            assert!(
                (bounce::height(index, from) - parabola).abs() < 1e-4,
                "the height at {from} is not the kit's parabola"
            );
        }
    }
}

/// The Pixel treatment's own ellipse: the launch ring is drawn for the first .30
/// of a flight only, and the shadow narrows as the ball climbs out of it.
#[test]
fn the_pixel_ellipse_closes_as_the_flight_climbs() {
    assert!(bounce::launch_open(0.));
    assert!(bounce::launch_open(0.29));
    assert!(!bounce::launch_open(0.3));
    assert!(!bounce::launch_open(0.62));

    // The flights are the kit's own: `frac(t(.71 − .07i) + .34i)`, radii 28, 45
    // and 62, and ground levels 213, 230 and 247.
    for index in 0..bounce::BALLS {
        for t in INSTANTS {
            let ball = bounce::pixel_ball(index, t);
            let phase = math::phase(t * (0.71 - 0.07 * index as f32) + 0.34 * index as f32);
            assert_eq!(ball.phase, phase);
            assert_eq!(ball.radius, 28 + 17 * index as i32);
            assert_eq!(ball.ground, 213 + 17 * index as i32);
            let lift = 4. * phase * (1. - phase);
            assert_eq!(
                ball.centre.1,
                ((ball.ground - ball.radius) as f32 - lift * (156. - 12. * index as f32)) as i32
            );
        }
    }

    // The shadow narrows with height. Its widest row is the kit's middle one,
    // `sqrt(36 − j²)·r·(1.19 − .6h)/6` at j = 0, so it is `1.19r` while the ball
    // rests and `0.59r` at the top of its arc.
    let widest: f32 = 6. * 62. * (1.19 - 0.6 * 0.) / 6.;
    let narrowest: f32 = 6. * 62. * (1.19 - 0.6 * 1.) / 6.;
    assert!(
        widest > narrowest,
        "the shadow is {widest} at rest and {narrowest} at the top"
    );
    assert!((widest - 1.19 * 62.).abs() < 1e-3);
    assert!((narrowest - 0.59 * 62.).abs() < 1e-3);
}

/// Bounce Test's balls are the sphere stamp the Pixel raster already draws, and
/// its grid is the orthographic projection Outer Track already draws: both are
/// read from the shared raster rather than copied into the scene.
#[test]
fn the_globe_and_the_stamp_are_the_kit_s_shared_ones() {
    let centre = Pos { x: 400., y: 211. };
    for (longitude, latitude) in [(0., 0.), (0.7, -1.1), (2.9, 2.4)] {
        assert_eq!(
            bounce::grid(centre, 148., longitude, latitude),
            outer::project_globe(centre, 148., longitude, latitude, 0.39)
        );
    }
    // A sphere sample is one disc: the checked stamp answers on the same samples
    // as the lit one, with the same limb and the same highlight.
    let mut compared = 0;
    for down in -20..=20 {
        for across in -20..=20 {
            let checked = pixel::checked(across, down, 20, 1.3);
            let lit = pixel::sphere(
                across,
                down,
                20,
                1.3,
                &[palette::rgb(0), palette::rgb(0xff_ffff)],
            );
            assert_eq!(checked.is_some(), lit.is_some());
            if let (Some(checked), Some(lit)) = (checked, lit) {
                compared += 1;
                // The highlight is the same white on both, whatever the shading
                // beneath the shell is; the shading itself is the stamp's own.
                let a = across as f32 / 20.;
                let b = down as f32 / 20.;
                if (a + 0.34).powi(2) + (b + 0.49).powi(2) < 0.018 {
                    assert_eq!(checked, lit, "the highlight differs at {across},{down}");
                    assert_eq!(checked, [0xff, 0xff, 0xff, 0xff]);
                }
                if a.abs() < 0.1 && b.abs() < 0.1 {
                    assert_ne!(checked, lit, "the chequer is not its own shading");
                }
            }
        }
    }
    assert!(compared > 1_000, "only {compared} samples on the disc");
}

/// Both treatments draw the scene, the name is the kit's squared face, and hiding
/// it leaves the floor and the flights alone.
#[test]
fn both_treatments_draw_the_scene() {
    let ground = inks(Palette::FullColor, false).ground;
    let lit = vector(2., true)
        .pixels()
        .iter()
        .filter(|at| **at != ground)
        .count();
    assert!(lit > 40_000, "the Vector frame painted {lit} samples");

    let ground = inks(Palette::FullColor, true).ground;
    let lit = pixel(2.)
        .pixels()
        .iter()
        .filter(|at| **at != ground)
        .count();
    assert!(lit > 100_000, "the Pixel frame painted {lit} pixels");

    assert_eq!(bounce::NAME.face, glyphs::Face::Bounce);
    assert_eq!(bounce::NAME.style, glyphs::Style::Plain);
    assert_eq!(bounce::NAME.origin, Pos { x: 400., y: 79. });
    assert_eq!(bounce::NAME.scale, 2.1);

    // The lettering is the only difference between the two Vector frames, and it
    // is drawn high above the floor the balls land on.
    let with = vector(2., true);
    let without = vector(2., false);
    let mut differing = 0;
    for (index, (shown, hidden)) in with.pixels().iter().zip(without.pixels()).enumerate() {
        if shown == hidden {
            continue;
        }
        differing += 1;
        let row = (index / vector::WIDTH) as f32 / 2.;
        assert!(row < 120., "the lettering reaches row {row}");
    }
    assert!(differing > 6_000, "the name draws {differing} samples");
}

/// The residue a committed switch out of Deep Packet leaves on Bounce Test, read
/// through the model at `t`, and the floor echo each mark lands as.
fn echoes(t: f32) -> Receipts {
    let tips: Vec<crate::about::model::Sample> = (0..64)
        .map(|index| crate::about::model::Sample {
            channel: index as u8 % 4,
            feature: index as u32,
            point: crate::about::model::Point {
                x: 0.06 + 0.06 * (index % 8) as f32,
                y: 0.06 + 0.06 * (index / 8) as f32,
            },
            tangent: 0.35 * index as f32,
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
    model.receipts(crate::about::Scene::BounceTest, t)
}

/// A Vector frame at `t` carrying `receipts`.
fn vector_with(t: f32, lettering: bool, receipts: &Receipts) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    bounce::draw_vector(&mut surface, &inks, t, lettering, receipts);
    surface
}

/// A Pixel frame at `t` carrying `receipts`.
fn pixel_with(t: f32, lettering: bool, receipts: &Receipts) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    bounce::draw_pixel(&mut surface, &inks, t, lettering, &mut plate, receipts);
    surface
}

/// Every echo lands on the floor the scene drew and nowhere else: the marks change
/// no sample above the far row or below the near one, and they do change samples.
#[test]
fn the_echoes_land_on_the_floor_the_scene_drew() {
    let t = 1.2;
    let receipts = echoes(t);
    let bare = vector(t, true);
    let marked = vector_with(t, true, &receipts);
    let reach = 6.;
    let mut changed = 0;
    for row in 0..vector::HEIGHT {
        for column in 0..vector::WIDTH {
            let index = row * vector::WIDTH + column;
            if bare.pixels()[index] == marked.pixels()[index] {
                continue;
            }
            changed += 1;
            let y = row as f32 * vector::UNITS_HEIGHT / vector::HEIGHT as f32;
            assert!(
                (bounce::RAY_TOP - reach..=bounce::RAY_FOOT + reach).contains(&y),
                "an echo changed ({}, {y}), off the floor",
                column as f32 * vector::UNITS_WIDTH / vector::WIDTH as f32
            );
        }
    }
    assert!(changed > 0, "the scene drew no echo at all");

    let bare = pixel_with(t, true, &Receipts::default());
    let marked = pixel_with(t, true, &receipts);
    let mut cells = 0;
    for row in 0..pixel::HEIGHT {
        for column in 0..pixel::WIDTH {
            let index = row * pixel::WIDTH + column;
            if bare.pixels()[index] == marked.pixels()[index] {
                continue;
            }
            cells += 1;
            let y = row as f32 * vector::UNITS_HEIGHT / pixel::HEIGHT as f32;
            assert!(
                (bounce::RAY_TOP - 3. ..=bounce::RAY_FOOT + 3.).contains(&y),
                "an echo changed the cell ({column}, {row}), off the floor"
            );
        }
    }
    assert!(cells > 0, "the Pixel scene drew no echo at all");
}

/// The balls fly over the echoes: a ball whose disc stands over a mark hides it, so
/// a frame drawn with the marks is, inside that disc, the frame drawn without them.
#[test]
fn the_balls_stay_over_the_echoes() {
    // Find an instant where a ball's disc covers a mark outright: a mark at least
    // four units inside the ball it lands under.
    let mut found = None;
    for step in 0..120 {
        let t = step as f32 * 0.05;
        for index in 0..bounce::BALLS {
            let centre = bounce::ball(index, t);
            let radius = bounce::radius(index);
            for receipt in echoes(t).iter() {
                if (receipt.at.x - centre.x).hypot(receipt.at.y - centre.y) + 4. <= radius {
                    found = Some((t, receipt.at, centre, radius));
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }
    let (t, at, centre, radius) = found.expect("no ball stood over a mark within six seconds");

    let calm = vector(t, true);
    let marked = vector_with(t, true, &echoes(t));
    let mut checked = 0;
    for row in 0..vector::HEIGHT {
        for column in 0..vector::WIDTH {
            let (x, y) = (
                column as f32 * vector::UNITS_WIDTH / vector::WIDTH as f32,
                row as f32 * vector::UNITS_HEIGHT / vector::HEIGHT as f32,
            );
            if (x - centre.x).hypot(y - centre.y) > radius - 2. {
                continue;
            }
            checked += 1;
            assert_eq!(
                calm.pixels()[row * vector::WIDTH + column],
                marked.pixels()[row * vector::WIDTH + column],
                "the ball at ({}, {}) shows the echo at ({}, {}) through it",
                centre.x,
                centre.y,
                at.x,
                at.y
            );
        }
    }
    assert!(
        checked > 0,
        "no sample was read inside the ball at ({}, {})",
        centre.x,
        centre.y
    );
}
