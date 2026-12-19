//! What a reader switching scenes does to the handoff: the new scene's ground
//! stands on the stage until its first frame arrives, and a hundred switches
//! leave one picture, one job and nothing waiting behind them.

use super::*;
use crate::about::catalog::Scene;
use crate::about::session::Ground;

/// The stage's frame opened as the document opens it: a view of its own, with no
/// About box around it.
fn open(cx: &mut TestAppContext) -> (Entity<FrameView>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|_, _| FrameView::new());
    cx.update(|window, _| window.set_scale_factor(1.));
    (view, cx)
}

/// Asks `view` for the frame `session` wants at `elapsed` in the test stage.
fn ask(view: &Entity<FrameView>, session: &AboutSession, elapsed: f64, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.request(session, elapsed, stage(), window, cx)
        });
    });
}

/// Paints the window once, which is when a retired texture is dropped.
fn paint(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The picture the stage shows, as the bytes the window uploaded.
fn shown_picture(view: &Entity<FrameView>, cx: &mut VisualTestContext) -> Vec<u8> {
    view.read_with(cx, |view, _| {
        view.handoff
            .shown
            .as_ref()
            .expect("the frame arrived")
            .texture
            .as_bytes(0)
            .expect("the picture has bytes")
            .to_vec()
    })
}

/// A selection shows the new scene's ground until the new scene's first frame
/// arrives, so the picture the reader is looking at never belongs to the scene
/// the name under it has left.
#[gpui::test]
fn a_selection_puts_its_ground_up_until_its_first_frame(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let mut session = opened();
    ask(&view, &session, 0., cx);
    cx.run_until_parked();
    paint(cx);
    let before = shown_picture(&view, cx);

    let chosen = Scene::BounceTest;
    assert_ne!(chosen, session.scene, "the fixture must move the picture");
    assert!(session.select(chosen), "the selection was a no-op");
    ask(&view, &session, 0., cx);
    view.read_with(cx, |view, _| {
        assert!(
            view.handoff.shown.is_none(),
            "the scene it left is still on the stage"
        );
        assert_eq!(
            view.handoff.ground(),
            Some(draw::ground(
                session.scene,
                session.palette,
                session.style,
                session.ground,
            )),
            "the stage is not the new scene's ground"
        );
    });
    cx.run_until_parked();
    paint(cx);
    assert_ne!(
        before,
        shown_picture(&view, cx),
        "the new scene's frame never arrived"
    );
}

/// The same scene again is a no-op: the picture already in hand stays, and no
/// job is started for it.
#[gpui::test]
fn selecting_the_current_scene_asks_for_nothing(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let session = opened();
    ask(&view, &session, 0., cx);
    cx.run_until_parked();
    paint(cx);
    let mut again = session.clone();
    assert!(!again.select(session.scene));
    ask(&view, &again, 0., cx);
    view.read_with(cx, |view, _| {
        assert!(view.handoff.drawing.is_none(), "a job was started");
        assert!(view.handoff.shown.is_some(), "the picture was dropped");
    });
}

/// A hundred switches leave one picture, one job and nothing waiting: the stage
/// keeps no cache entry per frame and no queue of requests behind it.
#[gpui::test]
fn a_hundred_switches_leave_nothing_behind(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let mut session = opened();
    let mut last = None;
    for at in 0..100 {
        let scene = if at % 2 == 0 {
            Scene::BounceTest
        } else {
            Scene::OuterTrack
        };
        last = Some(scene);
        assert!(session.select(scene));
        ask(&view, &session, 0., cx);
        cx.run_until_parked();
        paint(cx);
        view.read_with(cx, |view, _| {
            assert!(view.handoff.drawing.is_none(), "a job outlived its frame");
            assert!(view.handoff.waiting.is_none(), "a request was left over");
            assert!(view.handoff.shown.is_some());
            assert!(
                view.handoff.retired.is_empty(),
                "a texture waited for a paint that has already happened"
            );
            assert_eq!(
                view.handoff.dropped, at,
                "every replaced texture goes back, one a switch"
            );
        });
    }
    // And the picture on the stage is the one the last selection asked for.
    let last = last.expect("the loop ran");
    view.read_with(cx, |view, _| {
        let shown = view.handoff.shown.as_ref().expect("the last frame");
        assert_eq!(shown.input.scene, last);
    });
}

/// The light preview is a different drawing, not a different document: the frame
/// the stage asks for is drawn on the light panel, and a preview taken while the
/// drawing runs keeps the instant it had reached.
#[gpui::test]
fn a_light_preview_draws_the_artwork_on_a_light_panel(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let mut session = opened();
    ask(&view, &session, 1.25, cx);
    cx.run_until_parked();
    paint(cx);
    let lit = shown_picture(&view, cx);

    session.preview_on(Ground::Light);
    ask(&view, &session, 1.25, cx);
    view.read_with(cx, |view, _| {
        assert!(
            view.handoff.shown.is_none(),
            "the dark picture is still on the stage"
        );
        assert_eq!(
            view.handoff.ground(),
            Some(draw::ground(
                session.scene,
                session.palette,
                session.style,
                session.ground,
            )),
            "the stage is not the light ground"
        );
    });
    cx.run_until_parked();
    paint(cx);
    let light = shown_picture(&view, cx);
    assert_ne!(lit, light, "the light panel drew the same picture");
    view.read_with(cx, |view, _| {
        let shown = view.handoff.shown.as_ref().expect("the light frame");
        assert_eq!(shown.input.elapsed, 1.25, "the preview cost a phase");
        assert_eq!(shown.input.ground, Ground::Light);
    });
}

/// Every treatment the transport offers is its own picture: the twenty scenes and
/// styles in three palettes, on both panels and with the lettering on and off are
/// each a different look, so no combination is served the picture of another.
/// One open is used throughout, so the session token cannot be what tells the
/// handoff that two looks differ.
#[gpui::test]
fn every_treatment_is_its_own_picture() {
    let mut handoff = Handoff::default();
    let mut session = opened();
    let mut drawn = 0;
    for scene in Scene::ALL {
        for style in Style::ALL {
            for palette in Palette::ALL {
                for panel in Ground::ALL {
                    for lettering in [true, false] {
                        session.scene = scene;
                        session.style = style;
                        session.palette = palette;
                        session.ground = panel;
                        session.lettering = lettering;
                        let input = FrameInput::of(&session, 0.);
                        let asked = handoff.want(input, destination());
                        assert!(
                            asked.is_some(),
                            "{} {style:?} {palette:?} {panel:?} lettering {lettering} \
                             is not a picture of its own",
                            scene.name()
                        );
                        let asked = asked.expect("asked for above");
                        handoff.accept(finished(asked, destination()), Scratch::default());
                        drawn += 1;
                        assert!(
                            handoff.want(input, destination()).is_none(),
                            "a picture already in hand was asked for again"
                        );
                    }
                }
            }
        }
    }
    assert_eq!(drawn, Scene::ALL.len() * 2 * 3 * 2 * 2);
}

/// A palette, a raster or the lettering is a different picture at the same
/// instant: each reaches the stage through the handoff, not only as a look that
/// compares unequal, and none of them costs a phase.
#[gpui::test]
fn a_palette_a_raster_or_the_lettering_redraws_the_stage(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let mut session = opened();
    ask(&view, &session, 1.25, cx);
    cx.run_until_parked();
    paint(cx);
    let full = shown_picture(&view, cx);

    session.show_palette(Palette::Mono);
    ask(&view, &session, 1.25, cx);
    cx.run_until_parked();
    paint(cx);
    let mono = shown_picture(&view, cx);
    assert_ne!(mono, full, "the Mono palette drew the Full color picture");

    session.draw_as(Style::Pixel);
    ask(&view, &session, 1.25, cx);
    cx.run_until_parked();
    paint(cx);
    let pixel = shown_picture(&view, cx);
    assert_ne!(pixel, mono, "the Pixel raster drew the Vector picture");

    session.toggle_lettering();
    ask(&view, &session, 1.25, cx);
    cx.run_until_parked();
    paint(cx);
    let bare = shown_picture(&view, cx);
    assert_ne!(
        bare, pixel,
        "hiding the lettering drew the lettered picture"
    );
    view.read_with(cx, |view, _| {
        let shown = view.handoff.shown.as_ref().expect("the bare frame");
        assert_eq!(shown.input.elapsed, 1.25, "a change cost a phase");
    });
}

/// The window asks for a picture when a clock moved; a paused box whose motion
/// is off therefore has its look answer for itself, so a palette, a raster, the
/// lettering, the panel or a chosen scene still reaches the stage.
#[gpui::test]
fn a_look_change_is_stale_even_though_the_clock_is_still(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let mut session = opened();
    ask(&view, &session, 0., cx);
    cx.run_until_parked();
    let stale = |session: &AboutSession, cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            view.read_with(cx, |view, _| view.stale(session, 0., stage(), window))
        })
    };
    assert!(!stale(&session, cx), "an unchanged look asked again");
    session.show_palette(Palette::Mono);
    assert!(stale(&session, cx), "a palette change did not ask");
    session.draw_as(Style::Pixel);
    assert!(stale(&session, cx), "a raster change did not ask");
    session.select(Scene::BounceTest);
    assert!(stale(&session, cx), "a chosen scene did not ask");
}
