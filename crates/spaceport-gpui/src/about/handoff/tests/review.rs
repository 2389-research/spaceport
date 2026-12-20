//! The 1× and 2× worker and presentation legs the native 2× window cannot
//! stand in for: every scene and treatment's frame time at the exact device box
//! a 1× display asks for, the same at 2×, and GPUI's own build and paint-call
//! time for the stage at either scale in a headless test window.
//!
//! Ignored: a release-mode measurement, not a gate. Run from the worktree:
//!
//! ```sh
//! CARGO_TARGET_DIR=…/target cargo test --release --locked -p spaceport-gpui \
//!   --bin spaceport -- about::handoff::tests::review -- --ignored --nocapture
//! ```
//!
//! The numbers go beside the method in
//! `docs/spaceport/evidence/about-review/README.md`.

use super::*;
use crate::about::document::{Room, reading_size};
use crate::about::render::vector;

/// The window text size the layout tests pose: the app's own default.
fn text() -> f32 {
    reading_size(crate::config::Config::default().ui.size)
}

/// The device box the stage has in a viewport `width` × `height` logical pixels
/// at device scale `scale`.
fn stage_at(width: f32, height: f32, scale: f32) -> (Size<Pixels>, Destination) {
    let stage = Room::of(size(px(width), px(height))).stage(false, text());
    let destination = Destination::of(stage, scale).expect("the stage holds pixels");
    (stage, destination)
}

/// The nearest-rank percentile, as the evidence table reports it.
fn pct(samples: &mut [f64], p: usize) -> f64 {
    samples.sort_by(f64::total_cmp);
    let at = (samples.len() * p).div_ceil(100).saturating_sub(1);
    samples[at]
}

/// One scene at `elapsed` in the session's look, drawn the way the handoff asks.
fn draw(
    session: &AboutSession,
    elapsed: f64,
    destination: Destination,
    scratch: Scratch,
) -> (f64, Scratch) {
    let started = std::time::Instant::now();
    let (_, scratch) = draw::frame(FrameInput::of(session, elapsed), destination, scratch)
        .expect("the frame draws");
    (started.elapsed().as_secs_f64() * 1000., scratch)
}

/// The worker's frame time for every scene and treatment, 60 s of 30 fps
/// samples each, at the reference viewport's 1× and 2× device boxes.
#[test]
#[ignore = "release-mode measurement; run explicitly with --ignored"]
fn worker_legs() {
    for (scale, label) in [(1., "1x"), (2., "2x")] {
        let (stage, destination) = stage_at(505., 627., scale);
        let raster = draw::raster(Style::Vector, destination);
        eprintln!(
            "ABOUT REVIEW worker scale={label} scale_factor={scale:.0} viewport=505x627 stage={}x{} device={}x{} vector_raster={}x{}",
            f32::from(stage.width).round(),
            f32::from(stage.height).round(),
            destination.width,
            destination.height,
            raster.0,
            raster.1,
        );
        for style in [Style::Vector, Style::Pixel] {
            for scene in Scene::ALL {
                let mut session = AboutSession::open(false, Demo::Starfield, Field::Ok, false);
                session.scene = scene;
                session.style = style;
                let mut scratch = Scratch::default();
                let mut samples = Vec::with_capacity(1800);
                for frame in 0..1800 {
                    let (milliseconds, returned) =
                        draw(&session, frame as f64 / 30., destination, scratch);
                    scratch = returned;
                    samples.push(milliseconds);
                }
                let raster = draw::raster(style, destination);
                eprintln!(
                    "ABOUT REVIEW worker_leg scale={label} style={style:?} scene={scene:?} n={} raster={}x{} p50_ms={:.3} p95_ms={:.3} max_ms={:.3}",
                    samples.len(),
                    raster.0,
                    raster.1,
                    pct(&mut samples, 50),
                    pct(&mut samples, 95),
                    pct(&mut samples, 100),
                );
            }
        }
    }
}

/// The first frame of an open: thirty fresh scratches per scale, at the
/// reference viewport's device box — the worker's whole first-frame cost,
/// without the UI or the upload the native window adds.
#[test]
#[ignore = "release-mode measurement; run explicitly with --ignored"]
fn cold_first_frames() {
    for (scale, label) in [(1., "1x"), (2., "2x")] {
        let (_, destination) = stage_at(505., 627., scale);
        let mut samples = Vec::with_capacity(30);
        for at in 0..30 {
            let mut session = AboutSession::open(false, Demo::Starfield, Field::Ok, false);
            session.scene = Scene::ALL[at % Scene::ALL.len()];
            let (milliseconds, _) = draw(&session, 0., destination, Scratch::default());
            samples.push(milliseconds);
        }
        let raster = draw::raster(Style::Vector, destination);
        eprintln!(
            "ABOUT REVIEW cold_first_frame scale={label} viewport=505x627 device={}x{} raster={}x{} n={} p50_ms={:.3} p95_ms={:.3} max_ms={:.3}",
            destination.width,
            destination.height,
            raster.0,
            raster.1,
            samples.len(),
            pct(&mut samples, 50),
            pct(&mut samples, 95),
            pct(&mut samples, 100),
        );
    }
}

/// Every viewport the issue names: the device box it asks for at 1× and at 2×,
/// which raster that picks, and the worker's frame time there for the heaviest
/// scene in each treatment.
#[test]
#[ignore = "release-mode measurement; run explicitly with --ignored"]
fn viewport_sweep() {
    let heavy = [
        (Scene::LiquidSignal, Style::Vector),
        (Scene::OuterTrack, Style::Pixel),
    ];
    for (width, height) in [
        (320., 580.),
        (360., 600.),
        (375., 800.),
        (505., 627.),
        (800., 600.),
        (1024., 768.),
        (1600., 1000.),
    ] {
        for (scale, label) in [(1., "1x"), (2., "2x")] {
            let (_, destination) = stage_at(width, height, scale);
            for (scene, style) in heavy {
                let mut session = AboutSession::open(false, Demo::Starfield, Field::Ok, false);
                session.scene = scene;
                session.style = style;
                let mut scratch = Scratch::default();
                let mut samples = Vec::with_capacity(180);
                for frame in 0..180 {
                    let (milliseconds, returned) =
                        draw(&session, frame as f64 / 30., destination, scratch);
                    scratch = returned;
                    samples.push(milliseconds);
                }
                let raster = draw::raster(style, destination);
                eprintln!(
                    "ABOUT REVIEW viewport scale={label} viewport={width:.0}x{height:.0} device={}x{} style={style:?} scene={scene:?} raster={}x{} n={} p50_ms={:.3} p95_ms={:.3}",
                    destination.width,
                    destination.height,
                    raster.0,
                    raster.1,
                    samples.len(),
                    pct(&mut samples, 50),
                    pct(&mut samples, 95),
                );
            }
        }
    }
}

/// GPUI's own time to file a finished frame and draw the stage view, at 1× and
/// 2× in the headless test window: `finish` accepts the picture and wraps it,
/// and `window.draw` builds the element and calls `paint_image`. The test
/// window has no GPU texture upload; the native 2× window measures that.
#[gpui::test]
#[ignore = "release-mode measurement; run explicitly with --ignored"]
fn presentation_legs(cx: &mut TestAppContext) {
    for (scale, label) in [(1., "1x"), (2., "2x")] {
        let (view, cx) = cx.add_window_view(|_, _| FrameView::new());
        cx.update(|window, _| window.set_scale_factor(scale));
        let (_, destination) = stage_at(505., 627., scale);
        let mut session = AboutSession::open(false, Demo::Starfield, Field::Ok, false);
        session.style = Style::Vector;
        let mut finish = Vec::with_capacity(120);
        let mut draw_ms = Vec::with_capacity(120);
        for frame in 0..120 {
            let (frame, scratch) = draw::frame(
                FrameInput::of(&session, frame as f64 / 30.),
                destination,
                Scratch::default(),
            )
            .expect("the frame draws");
            let started = std::time::Instant::now();
            cx.update(|_, cx| {
                view.update(cx, |view, cx| view.finish(Ok((frame, scratch)), cx));
            });
            finish.push(started.elapsed().as_secs_f64() * 1000.);
            let started = std::time::Instant::now();
            cx.update(|window, cx| window.draw(cx).clear(cx));
            draw_ms.push(started.elapsed().as_secs_f64() * 1000.);
        }
        eprintln!(
            "ABOUT REVIEW presentation scale={label} method=headless_test_window device={}x{} n={} finish_p50_ms={:.3} finish_p95_ms={:.3} draw_p50_ms={:.3} draw_p95_ms={:.3}",
            destination.width,
            destination.height,
            finish.len(),
            pct(&mut finish, 50),
            pct(&mut finish, 95),
            pct(&mut draw_ms, 50),
            pct(&mut draw_ms, 95),
        );
    }
}

/// The supersampling reduction on its own, at one destination box: the same
/// scene and instant drawn on the full 1600 × 900 Vector raster and on the
/// reduced 800 × 450 one, both resampled to the reference 2× stage's 536 × 301
/// device box, 180 frames each.
#[test]
#[ignore = "release-mode measurement; run explicitly with --ignored"]
fn raster_cost() {
    let (_, destination) = stage_at(505., 627., 2.);
    for scene in Scene::ALL {
        let mut session = AboutSession::open(false, Demo::Starfield, Field::Ok, false);
        session.scene = scene;
        session.style = Style::Vector;
        for (raster, label) in [
            ((vector::WIDTH, vector::HEIGHT), "full_1600x900"),
            (
                (vector::REDUCED_WIDTH, vector::REDUCED_HEIGHT),
                "reduced_800x450",
            ),
        ] {
            let mut scratch = Scratch::default();
            let mut samples = Vec::with_capacity(180);
            for frame in 0..180 {
                let started = std::time::Instant::now();
                let (_, returned) = draw::frame_on(
                    FrameInput::of(&session, frame as f64 / 30.),
                    destination,
                    raster,
                    scratch,
                )
                .expect("the frame draws");
                scratch = returned;
                samples.push(started.elapsed().as_secs_f64() * 1000.);
            }
            eprintln!(
                "ABOUT REVIEW raster_cost scene={scene:?} raster={label} device={}x{} n={} p50_ms={:.3} p95_ms={:.3}",
                destination.width,
                destination.height,
                samples.len(),
                pct(&mut samples, 50),
                pct(&mut samples, 95),
            );
        }
    }
}
