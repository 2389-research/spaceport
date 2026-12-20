//! B1's residue reaching the two rails: what a committed switch into Chrome Relay
//! or Liquid Signal draws through the box's own session, what a quick or a paused
//! switch leaves behind, and the model's bounds and negatives as a reader meets
//! them.

use super::*;
use crate::about::model::{Mode, Model, Point, Sample, Seed, residue};
use crate::about::render::{liquid, relay};

/// The seed the kit's goldens pin.
const SEED: u32 = 0x2389;

/// The two receivers B1 maps so far.
const RECEIVERS: [Scene; 2] = [Scene::ChromeRelay, Scene::LiquidSignal];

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
fn places(session: &AboutSession, scene: Scene) -> Vec<render::vector::Pos> {
    let clock = session.scene_time.seconds() as f32;
    session
        .model
        .receipts(scene, clock)
        .iter()
        .map(|receipt| receipt.at)
        .collect()
}

/// A committed switch draws the batch the source presented on each rail's own
/// geometry: every point lands where that scene draws — on the trefoil for Chrome
/// Relay, on the ribbon's own reach for Liquid Signal — and no further.
#[test]
fn a_committed_switch_draws_on_the_rails_own_geometry() {
    for rail in RECEIVERS {
        let mut session = generating();
        let token = session.token();
        run(&mut session, token, 0.5);
        commit(&mut session, rail);
        assert_eq!(session.scene, rail);
        // The arrival is eight tenths of a second, so the marks are read once they
        // have landed on the geometry each scene draws.
        run(&mut session, token, 0.9);
        let placed = places(&session, rail);
        assert_eq!(
            placed.len(),
            geometry().len(),
            "{rail:?} drew another count"
        );
        for at in &placed {
            match rail {
                Scene::ChromeRelay => {
                    // The trefoil's strands run 30 to 168 units from the face: 99 ±
                    // 24 ± 14 for the curve, and the 31-unit vector running off each
                    // sample of it.
                    let from = (at.x - relay::CENTRE.x).hypot(at.y - relay::CENTRE.y);
                    assert!(
                        (25. ..=175.).contains(&from),
                        "{rail:?} put a mark {from} units from its face"
                    );
                }
                _ => {
                    // The middle filament reaches 301.5 units across the figure and
                    // 180 down it, which is every place a mark can ride to.
                    let across = (at.x - liquid::CENTRE.x).abs();
                    let down = (at.y - liquid::CENTRE.y).abs();
                    assert!(
                        across <= 303. && down <= 182.,
                        "{rail:?} put a mark {across} by {down} units from its middle"
                    );
                }
            }
        }
    }
}

/// A switch under four hundred milliseconds of motion, and a switch under a still,
/// both leave the rail clean: the batch is only taken from a scene that has moved.
#[test]
fn a_quick_switch_and_a_paused_switch_leave_the_rail_clean() {
    for rail in RECEIVERS {
        let mut session = generating();
        let token = session.token();
        // A tenth of a second is under the commit: the switch carries nothing.
        run(&mut session, token, 0.1);
        commit(&mut session, rail);
        assert!(
            places(&session, rail).is_empty(),
            "{rail:?} drew a batch from a quick switch"
        );

        let mut session = generating();
        let token = session.token();
        run(&mut session, token, 0.5);
        session.toggle_motion();
        // The frame the box draws under the still is what holds the model, and it
        // is that frame a switch under a still clears the traces of.
        session.tick(token, STEP, None, false);
        session.model.present(&geometry());
        assert!(session.select(rail));
        assert!(
            places(&session, rail).is_empty(),
            "{rail:?} drew a batch under a still"
        );
    }
}

/// The model's own bound reaches the rails: three committed batches of eight points
/// are three batches, and a frame draws every point of every one of them without
/// passing the bound of sixty-four points a batch and three batches an open.
#[test]
fn the_bound_reaches_the_rails() {
    for rail in RECEIVERS {
        let mut session = generating();
        let token = session.token();
        for _ in 0..3 {
            run(&mut session, token, 0.5);
            commit(&mut session, rail);
            run(&mut session, token, 0.1);
            assert!(session.select(Scene::DeepPacket), "the return was refused");
        }
        assert!(session.select(rail));
        let drawn = places(&session, rail).len();
        assert_eq!(
            drawn,
            3 * geometry().len(),
            "{rail:?} drew {drawn} marks of three batches"
        );
        assert!(drawn <= residue::POINTS * residue::BATCHES);
    }
}

/// The rails present no geometry of their own yet, so leaving one takes no batch:
/// what a frame draws is never fed back as the next frame's geometry.
#[test]
fn a_rail_takes_no_batch_of_the_residue_it_drew() {
    let mut session = generating();
    let token = session.token();
    run(&mut session, token, 0.5);
    commit(&mut session, Scene::ChromeRelay);
    assert_eq!(session.model.residue().count(), 1, "the switch carried one");
    // A switch out of a rail takes nothing: the rail presents no geometry of its
    // own yet, so the residue it drew is never handed back as a fresh frame's.
    run(&mut session, token, 0.5);
    assert!(session.select(Scene::LiquidSignal));
    assert_eq!(
        session.model.residue().count(),
        1,
        "the rail took its own residue as fresh geometry"
    );
    assert_eq!(
        places(&session, Scene::LiquidSignal).len(),
        geometry().len(),
        "the batch the committed switch took is not the one the rail draws"
    );
}
