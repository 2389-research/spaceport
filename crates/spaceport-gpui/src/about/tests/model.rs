//! What B1's model is held to through the box's own session: the baseline a
//! build with B1 off draws, the stills that admit nothing, and the switches and
//! resizes that may not reroll what an open drew.

use super::*;
use crate::about::model::{Mode, Model, Point, Sample, Seed};
use gpui::{TestAppContext, px, size};

/// The seed the kit's goldens pin.
const SEED: u32 = 0x2389;

/// The session one ordinary open starts with.
fn open() -> AboutSession {
    AboutSession::open(Demo::Starfield, Field::Ok, false)
}

/// Poses the generative model on `session`, which is what a development build's
/// pin asks for: a test process keeps no pin of its own, so B1 is posed rather
/// than asked for.
fn pose(session: &mut AboutSession) {
    let held = session.still();
    session.model = Model::new(Mode::Generative(Seed::fixed(SEED)), held);
}

/// The geometry a scene would present for a switch to carry: more points than a
/// batch keeps, in the scene's own order.
fn geometry() -> Vec<Sample> {
    (0..80)
        .map(|index| Sample {
            channel: index as u8 % 4,
            feature: index as u32,
            point: Point {
                x: index as f32 / 100.,
                y: 0.5,
            },
            tangent: 0.,
        })
        .collect()
}

/// Every open runs the generative model now (B1 shipped, #1517 Q7): its seed
/// is the open's own draw, and a still open is held from its first frame.
#[test]
fn every_open_runs_the_generative_model() {
    assert!(matches!(Model::opening(false).mode(), Mode::Generative(_)));
    assert!(Model::opening(false).generative());
    let mut running = Model::opening(false);
    running.advance(0.5);
    assert_eq!(running.visual(), 0.5, "an open runs no clock");

    // A still open commits nothing: its switch clears the traces instead.
    let mut held = Model::opening(true);
    assert!(held.generative());
    held.present(&[Sample {
        channel: 0,
        feature: 0,
        point: Point { x: 0.5, y: 0.5 },
        tangent: 0.,
    }]);
    held.leave(Scene::OuterTrack);
    assert_eq!(held.residue().count(), 0, "a still open kept a batch");
}

/// A box that runs the baseline — every release build, and a development one
/// whose pin does not ask for B1 — carries no seed, no impulse and no residue,
/// whatever it is asked to do.
#[test]
fn a_baseline_open_carries_nothing_of_b1() {
    let mut session = open();
    assert_eq!(session.model.mode(), Mode::Baseline);
    let token = session.token();
    for _ in 0..10 {
        session.tick(token, 0.5, None, false);
    }
    session.model.point_at(Some(Point { x: 0.1, y: 0.5 }));
    session.model.point_at(Some(Point { x: 0.9, y: 0.5 }));
    session.model.present(&geometry());
    session.select(Scene::DeepPacket);
    assert!(
        session.model.impulses().is_empty(),
        "the baseline kept an impulse"
    );
    assert_eq!(
        session.model.residue().count(),
        0,
        "the baseline kept residue"
    );
    assert!(session.model.branches(Scene::DeepPacket).is_empty());
}

/// A reopen under the host's reduced motion carries nothing at all: no impulse,
/// no history and no frame to ask for the moment it opens.
#[test]
fn a_reduced_motion_open_carries_nothing_and_asks_for_no_frame() {
    let mut session = AboutSession::open(Demo::Starfield, Field::Ok, true);
    pose(&mut session);
    assert!(
        session.still(),
        "a box opened under reduced motion is a still"
    );
    let token = session.token();
    for step in 0..10 {
        session.tick(token, 0.5, None, false);
        session.model.point_at(Some(Point {
            x: 0.05 * step as f32,
            y: 0.5,
        }));
        assert!(
            session.model.impulses().is_empty(),
            "a reduced open admitted an impulse"
        );
    }
    assert_eq!(
        session.model.residue().count(),
        0,
        "a reduced open kept history"
    );
    assert!(
        !session.asks_for_picture(true, false),
        "a reduced open asked for a frame"
    );
    assert!(!session.asks_for_picture(false, false));
    assert!(
        session.music_off,
        "a reduced open started a song nothing consented to"
    );
}

/// A paused session admits no impulse, however fast the pointer travels, and the
/// same stream is answered again as soon as the picture moves.
#[test]
fn a_paused_session_admits_no_impulse() {
    let mut session = open();
    pose(&mut session);
    let token = session.token();
    session.tick(token, 0.5, None, false);
    session.toggle_motion();
    for step in 0..20 {
        session.tick(token, 0.5, None, false);
        session.model.point_at(Some(Point {
            x: 0.02 * step as f32,
            y: 0.5,
        }));
        assert!(
            session.model.impulses().is_empty(),
            "a paused session admitted an impulse"
        );
    }
    session.toggle_motion();
    session.tick(token, 0.5, None, false);
    session.model.point_at(Some(Point { x: 0.1, y: 0.5 }));
    session.tick(token, 0.2, None, false);
    session.model.point_at(Some(Point { x: 0.4, y: 0.5 }));
    assert_eq!(
        session.model.impulses().len(),
        1,
        "a moving session answered nothing"
    );
}

/// A manual switch while paused clears the traces: the still it shows is clean,
/// while a switch the reader makes under a moving picture carries the last
/// frame's geometry.
#[test]
fn a_paused_manual_switch_clears_the_traces() {
    let mut session = open();
    pose(&mut session);
    let token = session.token();
    session.tick(token, 0.5, None, false);
    session.model.present(&geometry());
    assert!(
        session.select(Scene::DeepPacket),
        "the switch was not committed"
    );
    assert_eq!(
        session.model.residue().count(),
        1,
        "a moving switch took no batch"
    );
    session.toggle_motion();
    session.tick(token, 0.5, None, false);
    assert!(session.select(Scene::OuterTrack));
    assert_eq!(
        session.model.residue().count(),
        0,
        "a paused switch kept the traces"
    );
}

/// The host's reduced motion coming on mid-flight clears the history: the still
/// it leaves shows no trace of what moved.
#[test]
fn reduced_motion_turning_on_clears_what_moved() {
    let mut session = open();
    pose(&mut session);
    let token = session.token();
    session.tick(token, 0.5, None, false);
    session.model.present(&geometry());
    session.select(Scene::DeepPacket);
    assert_eq!(session.model.residue().count(), 1);
    session.reduce_motion(true);
    assert_eq!(
        session.model.residue().count(),
        0,
        "reduced motion kept the history"
    );
}

/// The model's clock is the picture's: a song playing under a still runs the
/// module's playhead and leaves the model's own seconds where they are.
#[test]
fn a_song_under_a_still_runs_no_visible_time() {
    let mut session = open();
    pose(&mut session);
    let token = session.token();
    session.start_music();
    assert!(session.tick(token, 0.5, Some(40.), false));
    let moving = session.model.visual();
    assert!(moving > 0., "a moving picture ran no visible time");
    session.toggle_motion();
    for heard in [41., 42., 43.] {
        assert!(session.tick(token, 0.5, Some(heard), false));
    }
    assert_eq!(
        session.model.visual(),
        moving,
        "a still ran the model's clock with the song"
    );
    assert_eq!(session.module_time.seconds(), 43.);
}

/// A pointer crossing the art is what B1's model answers: the window places it
/// through the box the stage painted into, and two moves far enough apart leave a
/// disturbance — while the same moves with a surface open over the art do not.
#[gpui::test]
fn the_pointer_over_the_stage_disturbs_the_art(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    view.update(cx, |view, _| {
        pose(&mut view.about);
        view.about.scene = Scene::DeepPacket;
    });
    let art = view
        .read_with(cx, |view, cx| view.about_frame.read(cx).art_bounds())
        .expect("the stage painted a picture");
    let across = art.size.width * 0.25;
    let left = art.origin + point(across, art.size.height * 0.5);
    let right = art.origin + point(across * 2., art.size.height * 0.5);
    // A surface over the art takes the pointer first: the options swallow it.
    view.update(cx, |view, _| view.about.options = true);
    for at in [left, right] {
        cx.simulate_mouse_move(at, None, Modifiers::default());
        display_frame(&view, cx);
        assert!(
            view.read_with(cx, |view, _| view.about.model.impulses().is_empty()),
            "a pointer over an open surface disturbed the art"
        );
    }
    view.update(cx, |view, _| view.about.options = false);
    for at in [left, right] {
        cx.simulate_mouse_move(at, None, Modifiers::default());
        display_frame(&view, cx);
    }
    assert_eq!(
        view.read_with(cx, |view, _| view.about.model.impulses().len()),
        1,
        "a pointer crossing the art left no disturbance"
    );
}

/// A resize redraws the stage in a new box and rerolls nothing: the scene's key,
/// the branches it grows and the residue a switch carried are the same at every
/// viewport the box draws in — on the rings, and on a rail that turns with its
/// scene.
#[gpui::test]
fn a_resize_rerolls_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_document(&view, cx);
    for into in [Scene::OuterTrack, Scene::ChromeRelay] {
        let token = view.read_with(cx, |view, _| view.about.token());
        view.update(cx, |view, _| {
            pose(&mut view.about);
            view.about.scene = Scene::DeepPacket;
            // A committed switch, so residue is in flight while the box is resized.
            let _ = view.about.tick(token, 0.5, None, false);
            view.about.model.present(&geometry());
            view.about.select(into);
        });
        let mut drawn = Vec::new();
        for (width, height) in [(320., 580.), (505., 627.), (1024., 768.), (1728., 1117.)] {
            cx.simulate_resize(size(px(width), px(height)));
            cx.update(|window, cx| window.draw(cx).clear(cx));
            drawn.push(view.read_with(cx, |view, _| {
                let model = &view.about.model;
                let clock = view.about.scene_time.seconds() as f32;
                let placed: Vec<_> = model
                    .receipts(view.about.scene, clock)
                    .iter()
                    .copied()
                    .collect();
                assert!(!placed.is_empty(), "the switch left nothing on {into:?}");
                (model.mode(), model.branches(view.about.scene), placed)
            }));
        }
        for at in 1..drawn.len() {
            assert_eq!(
                drawn[at], drawn[0],
                "{into:?} drawing {at} rerolled the key"
            );
        }
    }
}
