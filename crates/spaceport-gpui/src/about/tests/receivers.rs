//! B1's residue reaching the receivers that map it: what a committed switch into
//! one of them draws through the box's own session, what a quick or a paused switch
//! leaves behind, and the model's bounds and negatives as a reader meets them.

use super::*;
use crate::about::model::{Mode, Model, Point, Sample, Seed, branch, residue, sky};
use crate::about::render::{bounce, burn, liquid, outer, packet, relay, sea, sprite, vector};

/// The seed the kit's goldens pin.
const SEED: u32 = 0x2389;

/// One frame of the box's thirty a second, which is what a switch is measured in.
const STEP: f64 = 1. / 30.;

/// The session one ordinary open starts with, posed on the generative model.
fn generating() -> AboutSession {
    let mut session = AboutSession::open(false, Demo::Starfield, Field::Ok, false);
    session.model = Model::new(Mode::Generative(Seed::fixed(SEED)), false);
    session.scene = Scene::DeepPacket;
    session
}

/// The points Deep Packet puts on the stage for a switch to carry: its tips, as the
/// scene presents them.
fn geometry() -> Vec<Sample> {
    (0..8)
        .map(|index| Sample {
            channel: index as u8 % 4,
            feature: index as u32,
            point: Point {
                x: 0.1 + 0.1 * index as f32,
                y: 0.2 + 0.07 * index as f32,
            },
            tangent: 0.3 * index as f32,
        })
        .collect()
}

/// The receivers B1 maps: every scene the model answers with residue for the batch
/// a committed switch carried, asked of the model itself rather than listed again
/// here — but Deep Packet, which is where an open starts: a switch onto it comes
/// from the scene beside it ([`deep_packet_takes_a_batch_from_the_scene_beside_it`]).
fn receivers() -> Vec<Scene> {
    let mut model = Model::new(Mode::Generative(Seed::fixed(SEED)), false);
    model.advance(0.5);
    model.present(&geometry());
    model.leave(Scene::DeepPacket);
    Scene::ALL
        .iter()
        .copied()
        .filter(|scene| *scene != Scene::DeepPacket)
        .filter(|scene| !model.receipts(*scene, 0.).is_empty())
        .collect()
}

/// Runs the box `seconds` of visible motion in the frames it runs itself, so the
/// model's own clock and the scene's agree when the switch is taken.
fn run(session: &mut AboutSession, token: u64, seconds: f64) {
    let mut run = 0.;
    while run < seconds {
        let step = STEP.min(seconds - run);
        session.tick(token, step, None, false);
        run += step;
    }
}

/// A committed switch: the scene on the stage has moved long enough to carry its
/// last frame, and the reader takes `into`.
fn commit(session: &mut AboutSession, into: Scene) {
    session.model.present(&geometry());
    assert!(session.select(into), "the switch was refused");
}

/// Every receipt's place, in the units its receiver draws in.
fn places(session: &AboutSession, scene: Scene) -> Vec<vector::Pos> {
    let clock = session.scene_time.seconds() as f32;
    session
        .model
        .receipts(scene, clock)
        .iter()
        .map(|receipt| receipt.at)
        .collect()
}

/// Where the receiving scene's own construction carries a mark, as the bounds its
/// drawing is measured by.
fn inside(scene: Scene, at: vector::Pos, clock: f32) {
    match scene {
        Scene::OuterTrack => {
            // The rings stand 181 to 295 units out from the globe's middle and the
            // plane flattens an orbit by its own .288, which is every place an orbit
            // puts a mark.
            let from = (at.x - outer::CENTRE.x).hypot(at.y - outer::CENTRE.y);
            assert!(
                (180. * outer::FLATTEN - 1. ..=296.).contains(&from),
                "{scene:?} put a mark {from} units from its globe"
            );
        }
        Scene::ChromeRelay => {
            // The trefoil's strands run 30 to 168 units from the face: 99 ± 24 ± 14
            // for the curve, and the 31-unit vector running off each sample of it.
            let from = (at.x - relay::CENTRE.x).hypot(at.y - relay::CENTRE.y);
            assert!(
                (25. ..=175.).contains(&from),
                "{scene:?} put a mark {from} units from its face"
            );
        }
        Scene::LiquidSignal => {
            // The middle filament reaches 301.5 units across the figure and 180 down
            // it, which is every place a mark can ride to.
            let across = (at.x - liquid::CENTRE.x).abs();
            let down = (at.y - liquid::CENTRE.y).abs();
            assert!(
                across <= 303. && down <= 182.,
                "{scene:?} put a mark {across} by {down} units from its middle"
            );
        }
        Scene::LastExit => {
            // A reflector stands 13 to 132 units either side of the road's middle
            // and 239 to 390 rows down, and a mark stands on the middle of one.
            assert!(
                (260. ..=540.).contains(&at.x) && (238. ..=392.).contains(&at.y),
                "{scene:?} put a mark at ({}, {}) beside the road",
                at.x,
                at.y
            );
        }
        Scene::BadSector => {
            // A check bank's columns stand 160 to 203 units either side of the face
            // and its blocks 41 to 279 rows down.
            let across = (at.x - 400.).abs();
            assert!(
                (158. ..=365.).contains(&across) && (41. ..=280.).contains(&at.y),
                "{scene:?} put a mark at ({}, {}) beside the banks",
                at.x,
                at.y
            );
        }
        Scene::SeaOfRam => {
            // A stake stands on the bank the valley draws: inside the frame, and
            // between the highest the ground rises and the near row of the valley.
            assert!(
                (sea::PROFILE_LEFT..=sea::PROFILE_RIGHT).contains(&at.x)
                    && (80. ..=392.).contains(&at.y),
                "{scene:?} put a stake at ({}, {}) off the banks",
                at.x,
                at.y
            );
        }
        Scene::SpriteRider => {
            // Distant traffic flies in the sky above the skyline: inside the stage,
            // and no lower than the highest roof the far row can stand at.
            assert!(
                (0. ..vector::UNITS_WIDTH).contains(&at.x)
                    && (sky::SKY_TOP..=sprite::SKY_FLOOR).contains(&at.y),
                "{scene:?} put a mark at ({}, {}) below the sky",
                at.x,
                at.y
            );
        }
        Scene::BounceTest => {
            // An echo lands on a crossing of the floor's own rows and rays: between
            // the far row and the near one, and inside the fan of 33 rays there.
            let (left, right) = (
                bounce::ray_x(-bounce::RAYS, at.y),
                bounce::ray_x(bounce::RAYS, at.y),
            );
            assert!(
                (bounce::RAY_TOP..=bounce::RAY_FOOT).contains(&at.y)
                    && (left..=right).contains(&at.x),
                "{scene:?} put a mark at ({}, {}) off the floor",
                at.x,
                at.y
            );
        }
        Scene::BurnRate => {
            // A residue spark stands in the band the scene's own sparks launch in,
            // between the rows they climb.
            assert!(
                (burn::SPARK_LEFT..=burn::SPARK_LEFT + burn::SPARK_SPAN).contains(&at.x)
                    && (burn::SPARK_ORIGIN - burn::SPARK_CLIMB..=burn::SPARK_ORIGIN)
                        .contains(&at.y),
                "{scene:?} put a spark at ({}, {}) off the spark band",
                at.x,
                at.y
            );
        }
        Scene::DeepPacket => {
            // A root stands on a late fibre of one of the four bundles: within a
            // mark's own dot of a sample of the route the scene draws there.
            let on_wire = (0..usize::from(branch::BUNDLES)).any(|channel| {
                (0..=96).any(|step| {
                    let f = branch::LATE.0 + (branch::LATE.1 - branch::LATE.0) * step as f32 / 96.;
                    let there = packet::trace(f, channel, 0., clock);
                    (there.x - at.x).hypot(there.y - at.y) < 2.
                })
            });
            assert!(
                on_wire,
                "{scene:?} put a root at ({}, {}) off the late fibres",
                at.x, at.y
            );
        }
    }
}

/// A committed switch draws the batch the source presented on each receiver's own
/// geometry: every point lands where that scene's own construction carries it, and
/// no further.
#[test]
fn a_committed_switch_draws_on_the_receivers_own_geometry() {
    let receivers = receivers();
    assert!(!receivers.is_empty(), "no scene draws residue at all");
    for receiver in receivers {
        let mut session = generating();
        let token = session.token();
        run(&mut session, token, 0.5);
        commit(&mut session, receiver);
        assert_eq!(session.scene, receiver);
        // The arrival is eight tenths of a second, so the marks are read once they
        // have landed on the geometry each scene draws.
        run(&mut session, token, 0.9);
        let placed = places(&session, receiver);
        assert_eq!(
            placed.len(),
            geometry().len(),
            "{receiver:?} drew another count"
        );
        let clock = session.scene_time.seconds() as f32;
        for at in &placed {
            inside(receiver, *at, clock);
        }
    }
}

/// Deep Packet takes a batch from the scene beside it like any other receiver: the
/// reader leaves it for Outer Track, and comes back.
#[test]
fn deep_packet_takes_a_batch_from_the_scene_beside_it() {
    let mut session = generating();
    let token = session.token();
    run(&mut session, token, 0.5);
    assert!(session.select(Scene::OuterTrack), "the leave was refused");
    run(&mut session, token, 0.5);
    commit(&mut session, Scene::DeepPacket);
    run(&mut session, token, 0.9);
    let placed = places(&session, Scene::DeepPacket);
    assert_eq!(
        placed.len(),
        geometry().len(),
        "Deep Packet drew another count"
    );
    let clock = session.scene_time.seconds() as f32;
    for at in &placed {
        inside(Scene::DeepPacket, *at, clock);
    }
}

/// A switch under four hundred milliseconds of motion, and a switch under a still,
/// both leave the receiver clean: the batch is only taken from a scene that has
/// moved.
#[test]
fn a_quick_switch_and_a_paused_switch_leave_the_receiver_clean() {
    for receiver in receivers() {
        let mut session = generating();
        let token = session.token();
        // A tenth of a second is under the commit: the switch carries nothing.
        run(&mut session, token, 0.1);
        commit(&mut session, receiver);
        assert!(
            places(&session, receiver).is_empty(),
            "{receiver:?} drew a batch from a quick switch"
        );

        let mut session = generating();
        let token = session.token();
        run(&mut session, token, 0.5);
        session.toggle_motion();
        // The frame the box draws under the still is what holds the model, and it
        // is that frame a switch under a still clears the traces of.
        session.tick(token, STEP, None, false);
        session.model.present(&geometry());
        assert!(session.select(receiver));
        assert!(
            places(&session, receiver).is_empty(),
            "{receiver:?} drew a batch under a still"
        );
    }
}

/// The model's own bound reaches the receivers: three committed batches of eight
/// points are three batches, and a frame draws every point of every one of them
/// without passing the bound of sixty-four points a batch and three batches an open.
#[test]
fn the_bound_reaches_the_receivers() {
    for receiver in receivers() {
        let mut session = generating();
        let token = session.token();
        for _ in 0..3 {
            run(&mut session, token, 0.5);
            commit(&mut session, receiver);
            run(&mut session, token, 0.1);
            assert!(session.select(Scene::DeepPacket), "the return was refused");
        }
        assert!(session.select(receiver));
        let drawn = places(&session, receiver).len();
        assert_eq!(
            drawn,
            3 * geometry().len(),
            "{receiver:?} drew {drawn} marks of three batches"
        );
        assert!(drawn <= residue::POINTS * residue::BATCHES);
    }
}

/// The receivers present no geometry of their own yet, so leaving one takes no
/// batch: what a frame draws is never fed back as the next frame's geometry.
#[test]
fn a_receiver_takes_no_batch_of_the_residue_it_drew() {
    let mut session = generating();
    let token = session.token();
    run(&mut session, token, 0.5);
    commit(&mut session, Scene::ChromeRelay);
    assert_eq!(session.model.residue().count(), 1, "the switch carried one");
    // A switch out of a receiver takes nothing: it presents no geometry of its own
    // yet, so the residue it drew is never handed back as a fresh frame's.
    run(&mut session, token, 0.5);
    assert!(session.select(Scene::LiquidSignal));
    assert_eq!(
        session.model.residue().count(),
        1,
        "the receiver took its own residue as fresh geometry"
    );
    assert_eq!(
        places(&session, Scene::LiquidSignal).len(),
        geometry().len(),
        "the batch the committed switch took is not the one the receiver draws"
    );
}
