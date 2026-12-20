//! The pinned replay of the one worked transition: Deep Packet with the kit's seed
//! at t = 0, a recorded pointer pass over the nearest exposed head at 1.00 s, and
//! the `1` key taken at 2.00 s for Outer Track — played back through the session's
//! own clocks, model and keys, and held to `spec/geometry.json` within the half
//! logical unit the review allows.

use super::*;
use crate::about::model::{Mode, Model, Point, Sample, Seed};
use crate::about::render::packet;
use crate::about::tests::golden::PROBES;

/// The seed the kit pins: `0x00002389`.
const SEED: u32 = 0x2389;

/// The interval the recorded sequence advances by: one frame of the box's thirty a
/// second, so the replay runs the frames the reader's own window runs.
const STEP: f64 = 1. / 30.;

/// The second the pointer pass is recorded at, and the second the switch is taken.
const PASS: f64 = 1.;
const COMMIT: f64 = 2.;

/// The ages the recording is sampled at: the switch itself, three quarters of the
/// way through the arrival, the second it lands, the third second and the sixth.
const AGES: [f64; 5] = [0., 0.4, 0.8, 3., 6.];

/// Runs the box `seconds` of visible motion in the frames it runs itself, landing
/// exactly on the instant asked for: the recording is sampled at whole seconds, and
/// a frame that stopped short of one would be sampled at another age.
fn run(session: &mut AboutSession, token: u64, seconds: f64) {
    let mut run = 0.;
    while run < seconds {
        let step = STEP.min(seconds - run);
        session.tick(token, step, None, false);
        run += step;
    }
}

/// The points `spec/geometry.json` probes, as the tips Deep Packet presents: the
/// art's own coordinates and the channel each was saved from.
fn anchors() -> Vec<Sample> {
    [
        (0., 0., 0),
        (0.15, 15. / 22., 1),
        (0.25, 16. / 22., 2),
        (0.8, 17. / 22., 3),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (x, y, channel))| Sample {
        channel,
        feature: index as u32,
        point: Point { x, y },
        tangent: 0.35 * index as f32,
    })
    .collect()
}

/// Where the recorded pointer starts, how far it has to travel before a
/// disturbance is admitted, and how long it rests before it makes the pass.
const START: Point = Point { x: 0.5, y: 0.5 };
const TRAVEL: f32 = 12.;
const REST: f64 = 0.6;

/// The recorded pointer path: the place the pointer starts from and the nearest
/// exposed head it reaches at [`PASS`], far enough away that crossing to it is a
/// disturbance and not a twitch.
fn recorded_pass() -> (Point, Point) {
    let head = packet::tips(PASS as f32)
        .into_iter()
        .map(|tip| tip.point)
        .filter(|point| point.units(START) >= TRAVEL * 2.)
        .min_by(|one, other| one.units(START).total_cmp(&other.units(START)))
        .expect("the scene presents a head away from the art's centre");
    (START, head)
}

/// One (x, y) a receipt is drawn at, and the opacity its batch is drawn at.
type Placement = (f32, f32, f32);

/// What one playback of the recorded sequence answers: the placements at each of
/// the [`AGES`], and whether the pointer disturbed the head it passed over.
#[derive(Debug, PartialEq)]
struct Playback {
    disturbed: bool,
    placements: Vec<Vec<Placement>>,
}

/// Plays the recorded sequence on the seed `seed`: Deep Packet on the stage, the
/// recorded pointer path up to 1.00 s, the `1` key at 2.00 s, and the frame sampled
/// at each of the [`AGES`].
fn play(seed: u32) -> Playback {
    let mut session = AboutSession::open(false, Demo::Starfield, Field::Ok, false);
    session.model = Model::new(Mode::Generative(Seed::fixed(seed)), false);
    session.scene = Scene::DeepPacket;
    let token = session.token();
    let geometry = anchors();
    let (start, head) = recorded_pass();
    let mut visual = 0.;
    let mut disturbed = false;
    while visual < COMMIT {
        run(&mut session, token, STEP);
        // The frame the scene presented, which is what a switch carries: the
        // recording offers the same four tips every frame of the source.
        session.model.present(&geometry);
        // The pointer rests, then crosses to the head by [`PASS`]: the recorded
        // pass, one move and no wandering.
        let share = ((visual - REST) / (PASS - REST)).clamp(0., 1.) as f32;
        let at = Point {
            x: start.x + (head.x - start.x) * share,
            y: start.y + (head.y - start.y) * share,
        };
        session.model.point_at(Some(at));
        disturbed |= session
            .model
            .impulses()
            .iter()
            .any(|impulse| impulse.at.units(head) <= TRAVEL * 2.);
        visual += STEP;
    }
    assert!(
        session.choose(1),
        "the `1` key did not switch to the first scene"
    );
    assert_eq!(session.scene, Scene::OuterTrack, "01 is the first scene");
    let mut placements = Vec::new();
    let mut age = 0.;
    for target in AGES {
        run(&mut session, token, target - age);
        age = target;
        placements.push(
            session
                .model
                .receipts(Scene::OuterTrack, session.scene_time.seconds() as f32)
                .iter()
                .map(|receipt| (receipt.at.x, receipt.at.y, receipt.opacity))
                .collect(),
        );
    }
    Playback {
        disturbed,
        placements,
    }
}

/// The pinned replay: the whole 09 → 01 sequence reproduces the coordinates
/// `spec/geometry.json` records, within the half logical unit the review allows,
/// and plays back the same way twice.
#[test]
fn the_pinned_replay_reproduces_the_kits_coordinates() {
    let played = play(SEED);
    assert_eq!(played.placements.len(), AGES.len());
    for (age, placements) in AGES.iter().zip(&played.placements) {
        let probes: Vec<_> = PROBES.iter().filter(|probe| probe.age == *age).collect();
        assert_eq!(
            placements.len(),
            probes.len(),
            "at {age} s the replay drew a different number of points"
        );
        for (placement, probe) in placements.iter().zip(probes) {
            let (x, y, _) = *placement;
            assert!(
                (x - probe.position.0).abs() < 0.5 && (y - probe.position.1).abs() < 0.5,
                "channel {} at {age} s: the replay draws ({x}, {y}), the kit ({}, {})",
                probe.channel,
                probe.position.0,
                probe.position.1
            );
        }
    }
    assert_eq!(
        played,
        play(SEED),
        "the same seed and the same inputs played back differently"
    );
}

/// The pass over the nearest exposed head is a disturbance the model admitted, and
/// it is admitted at the head the pointer reached rather than at the art's centre it
/// started from.
#[test]
fn the_pass_disturbs_the_head_it_reaches() {
    assert!(play(SEED).disturbed, "the pass left the art alone");
}

/// The fade the PRD sets, read off the replay: the newest batch is drawn at .24 as
/// the switch is taken, .06 three seconds later, and is gone at six.
#[test]
fn the_replays_fade_is_the_recording() {
    let played = play(SEED);
    let newest = |at: usize| played.placements[at][0].2;
    assert!(
        (newest(0) - 0.24).abs() < 1e-6,
        "at the switch: {}",
        newest(0)
    );
    assert!(
        (newest(3) - 0.06).abs() < 1e-6,
        "at three seconds: {}",
        newest(3)
    );
    // At six seconds the batch is retired, and the frame that lands a fraction of a
    // frame early draws it at nothing at all.
    assert!(
        played.placements[4]
            .iter()
            .all(|(_, _, opacity)| *opacity < 1e-6),
        "the batch was still drawn at six seconds"
    );
}

/// Changing only the seed leaves the transition where it was — the residue is
/// placed by the receiving scene's own geometry, and the seed is not in it — while
/// the side branches the source grew are another seed's.
#[test]
fn another_seed_moves_the_branches_and_not_the_transition() {
    assert_eq!(play(SEED ^ 1), play(SEED), "the seed moved the transition");
    let plan = |seed: u32| {
        Model::new(Mode::Generative(Seed::fixed(seed)), false).branches(Scene::DeepPacket)
    };
    assert_ne!(
        plan(SEED),
        plan(SEED ^ 1),
        "the seed grew the same branches"
    );
}

/// A rapid run of switches neither takes a batch of its own nor restarts the age of
/// one already fading: three switches inside four hundred milliseconds leave the
/// one batch the committed switch took, still ageing.
#[test]
fn rapid_switching_takes_no_batch_and_resets_no_age() {
    let mut session = AboutSession::open(false, Demo::Starfield, Field::Ok, false);
    session.model = Model::new(Mode::Generative(Seed::fixed(SEED)), false);
    session.scene = Scene::DeepPacket;
    let token = session.token();
    let geometry = anchors();
    for _ in 0..40 {
        run(&mut session, token, STEP);
        session.model.present(&geometry);
    }
    assert!(session.choose(1), "the committed switch");
    let batch = session.model.residue().count();
    assert_eq!(batch, 1, "the committed switch took {batch} batches");
    let born = session
        .model
        .receipts(Scene::OuterTrack, session.scene_time.seconds() as f32)
        .iter()
        .next()
        .copied();
    for scene in [Scene::LastExit, Scene::ChromeRelay, Scene::BadSector] {
        run(&mut session, token, 0.1);
        session.model.present(&geometry);
        assert!(session.select(scene), "a quick switch was refused");
        session.model.present(&geometry);
        assert_eq!(
            session.model.residue().count(),
            1,
            "a quick switch took another batch"
        );
    }
    // Back on the receiver, the batch is the one the committed switch took, older
    // by the seconds the quick switches ran.
    assert!(session.select(Scene::OuterTrack));
    let again = session
        .model
        .receipts(Scene::OuterTrack, session.scene_time.seconds() as f32)
        .iter()
        .next()
        .copied();
    let Some(born) = born else {
        panic!("the committed switch left nothing to age");
    };
    let Some(again) = again else {
        panic!("the committed batch was retired by the quick switches");
    };
    assert_ne!(again, born, "the batch's age was reset by a quick switch");
}

/// Pause freezes every placement: the picture's own second stops, and nothing the
/// pointer does reaches the art until it moves again.
#[test]
fn pause_freezes_the_transition() {
    let mut session = AboutSession::open(false, Demo::Starfield, Field::Ok, false);
    session.model = Model::new(Mode::Generative(Seed::fixed(SEED)), false);
    session.scene = Scene::DeepPacket;
    let token = session.token();
    let geometry = anchors();
    for _ in 0..40 {
        run(&mut session, token, STEP);
        session.model.present(&geometry);
    }
    assert!(session.choose(1));
    session.toggle_motion();
    let held: Vec<_> = session
        .model
        .receipts(Scene::OuterTrack, session.scene_time.seconds() as f32)
        .iter()
        .map(|receipt| receipt.at)
        .collect();
    for step in 0..30 {
        session.tick(token, STEP, None, false);
        session.model.point_at(Some(Point {
            x: 0.1 * step as f32 / 30.,
            y: 0.5,
        }));
    }
    let still: Vec<_> = session
        .model
        .receipts(Scene::OuterTrack, session.scene_time.seconds() as f32)
        .iter()
        .map(|receipt| receipt.at)
        .collect();
    assert_eq!(held, still, "the placement moved under a pause");
    assert!(
        session.model.impulses().is_empty(),
        "a paused box answered the pointer"
    );
}
