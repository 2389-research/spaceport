//! What one frame of each ambient style costs to build and to turn into the
//! paths the painter hands GPUI: the two halves of the ambient layer's work a
//! test can measure without a window.
//!
//! This is a measurement, not a regression test: it prints a table and asserts
//! nothing about time, because a busy machine must not fail a build. Run it in
//! release, and only when asking what the layer costs:
//!
//! ```text
//! cargo test --release --locked -p spaceport-sidebar --test ambient_cost -- --ignored --nocapture
//! ```
//!
//! The third cost, the cached sidebar view rebuilding itself under the
//! animation, needs a window: `just test-perf` measures a sidebar frame, and
//! the ambient layer's animation notifies the view it is drawn in, so it is
//! that frame's cost times the ambient rate.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use gpui::{Bounds, Pixels, point, px, size};
use spaceport_settings::Ambient;
use spaceport_sidebar::ambient::{
    Occupancy,
    draw::Draw,
    outline,
    study::{self, Scene},
};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

/// A panel a style is measured in, and the merged runs its rows occupy. The
/// sidebar is measured at its own default width, in a window tall enough for a
/// figure.
struct Panel {
    name: &'static str,
    width: f32,
    height: f32,
    bands: &'static [(f32, f32)],
}

/// The panels measured: a generous gap, which draws a study at full strength,
/// and the gap a sidebar with forty workspaces and an agents section leaves,
/// which fades the extra channels out.
const PANELS: [Panel; 2] = [
    Panel {
        name: "wide",
        width: 232.,
        height: 780.,
        bands: &[(0., 300.), (720., 780.)],
    },
    Panel {
        name: "forty",
        width: 232.,
        height: 780.,
        bands: &[(0., 300.), (470., 780.)],
    },
];

/// The phases of the loop a style is measured over: one loop, in tenths of a
/// second, which is nearer than frames arrive at the ambient rate.
const PHASES: usize = 120;

/// How many times the loop above is walked; the quickest walk is reported.
const SAMPLES: usize = 15;

/// One style's cost over the loop, in milliseconds a frame.
#[derive(Default)]
struct Cost {
    gen_ms: f64,
    stroke_ms: f64,
    fill_ms: f64,
    quads: usize,
    strokes: usize,
    fills: usize,
    points: usize,
    draws: usize,
}

impl Cost {
    fn build_ms(&self) -> f64 {
        self.stroke_ms + self.fill_ms
    }

    fn total_ms(&self) -> f64 {
        self.gen_ms + self.build_ms()
    }

    /// The share of one core a frame at this cost takes at the ambient rate.
    fn core_at_60(&self) -> f64 {
        self.total_ms() * 60. / 10.
    }

    /// These times, with `shape`'s counts of the shapes they were taken over.
    fn counted_by(self, shape: Self) -> Self {
        Self {
            quads: shape.quads,
            strokes: shape.strokes,
            fills: shape.fills,
            points: shape.points,
            draws: shape.draws,
            ..self
        }
    }
}

/// The study a style draws. The sidebar's own three scenes are measured
/// through [`spaceport_sidebar::ambient::marks`] instead, since they paint
/// quads rather than paths.
fn study_of(ambient: Ambient) -> Option<study::Study> {
    match study::scene(ambient)? {
        Scene::Study(study) => Some(study),
        Scene::Quad(_) => None,
    }
}

/// The style's cost in `panel`: the geometry [`study::frame`] generates, and
/// the paths [`outline`] builds from it, over one loop of the animation.
///
/// The loop is walked [`SAMPLES`] times and the quickest walk reported, since
/// another process on the machine only ever adds to a sample: a minimum is the
/// one statistic a noisy machine cannot inflate.
fn measure(study: study::Study, panel: &Panel) -> Cost {
    let origin = point(px(0.), px(0.));
    let mut best: Option<Cost> = None;
    for _ in 0..SAMPLES {
        let mut cost = Cost::default();
        for phase in 0..PHASES {
            let seconds = phase as f32 / 10.;
            let started = Instant::now();
            let frame = study::frame(study, panel.width, panel.height, seconds, panel.bands);
            cost.gen_ms += started.elapsed().as_secs_f64() * 1000.;
            let clip = frame.clip();
            for draw in black_box(&frame).draws.iter().skip(1) {
                let width = match draw {
                    Draw::Path { width, .. } => *width,
                    Draw::Quad { .. } => continue,
                };
                let started = Instant::now();
                let path = outline(black_box(draw), origin, clip);
                let elapsed = started.elapsed().as_secs_f64() * 1000.;
                if width > 0. {
                    cost.stroke_ms += elapsed;
                } else {
                    cost.fill_ms += elapsed;
                }
                black_box(path);
            }
        }
        cost.gen_ms /= PHASES as f64;
        cost.stroke_ms /= PHASES as f64;
        cost.fill_ms /= PHASES as f64;
        if best
            .as_ref()
            .is_none_or(|best| cost.total_ms() < best.total_ms())
        {
            best = Some(cost);
        }
    }
    best.expect("a sample")
}

/// The shapes one frame of `study` makes in `panel`, for the counts beside the
/// times.
fn counts(study: study::Study, panel: &Panel) -> Cost {
    let frame = study::frame(study, panel.width, panel.height, 0., panel.bands);
    let (mut quads, mut strokes, mut fills, mut points) = (1, 0, 0, 0);
    for draw in &frame.draws {
        match draw {
            Draw::Quad { .. } => quads += 1,
            Draw::Path {
                points: at, width, ..
            } => {
                points += at.len();
                if *width > 0. {
                    strokes += 1;
                } else {
                    fills += 1;
                }
            }
        }
    }
    Cost {
        quads,
        strokes,
        fills,
        points,
        draws: frame.draws.len(),
        ..Cost::default()
    }
}

#[test]
#[ignore = "a measurement, not a regression: run with --release --ignored --nocapture"]
fn what_a_frame_of_each_style_costs() {
    for panel in &PANELS {
        eprintln!(
            "COST panel={} {}x{} bands={:?}",
            panel.name, panel.width, panel.height, panel.bands
        );
        let mut worst = (Ambient::Off, Cost::default());
        for &ambient in Ambient::ALL {
            let Some(study) = study_of(ambient) else {
                continue;
            };
            let cost = measure(study, panel).counted_by(counts(study, panel));
            eprintln!(
                "COST   style={ambient:?} gen={:.3}ms stroke={:.3}ms fill={:.3}ms total={:.3}ms core60={:.1}% draws={} quads={} strokes={} fills={} points={}",
                cost.gen_ms,
                cost.stroke_ms,
                cost.fill_ms,
                cost.total_ms(),
                cost.core_at_60(),
                cost.draws,
                cost.quads,
                cost.strokes,
                cost.fills,
                cost.points,
            );
            if cost.total_ms() > worst.1.total_ms() {
                worst = (ambient, cost);
            }
        }
        eprintln!(
            "COST worst={:?} total={:.3}ms core60={:.1}%",
            worst.0,
            worst.1.total_ms(),
            worst.1.core_at_60()
        );
    }
}

/// The floor: a panel whose gap is too short for a figure, which keeps the
/// whole-panel quad alone.
#[test]
#[ignore = "a measurement, not a regression: run with --release --ignored --nocapture"]
fn what_a_panel_with_no_room_costs() {
    let panel = Panel {
        name: "quiet",
        width: 232.,
        height: 780.,
        bands: &[(0., 780.)],
    };
    let cost = measure(study_of(Ambient::Lock).expect("a study"), &panel);
    eprintln!(
        "COST quiet gen={:.4}ms build={:.4}ms draws={}",
        cost.gen_ms,
        cost.build_ms(),
        cost.draws
    );
}

/// What reading the sidebar's measurement costs: a forty-workspace panel's
/// rows merged and cut to the panel, once a frame.
#[test]
#[ignore = "a measurement, not a regression: run with --release --ignored --nocapture"]
fn what_reading_the_measurement_costs() {
    let occupancy = Occupancy::new();
    let panel = Bounds::new(point(px(0.), px(0.)), size(px(232.), px(780.)));
    let rows: Vec<Bounds<Pixels>> = (0..40)
        .map(|row| {
            Bounds::new(
                point(px(12.), px(26. + row as f32 * 20.)),
                size(px(200.), px(18.)),
            )
        })
        .collect();
    const FRAMES: usize = 200;
    occupancy.see_within(panel, &rows);
    let mut elapsed = Duration::ZERO;
    let mut bands = 0;
    for _ in 0..FRAMES {
        occupancy.begin();
        occupancy.see_panel(panel);
        let started = Instant::now();
        let seen = occupancy.occupied();
        elapsed += started.elapsed();
        bands = seen.map_or(0, |seen| seen.bands.len());
        occupancy.begin();
        occupancy.see_within(panel, &rows);
    }
    let per_frame = elapsed.as_secs_f64() * 1000. / FRAMES as f64;
    eprintln!(
        "COST occupancy rows={} bands={bands} read={per_frame:.4}ms core60={:.2}%",
        rows.len(),
        per_frame * 6.,
    );
}

/// The sidebar's own three scenes, which draw quads rather than paths: their
/// cost is the marks they build plus one quad each.
#[test]
#[ignore = "a measurement, not a regression: run with --release --ignored --nocapture"]
fn what_the_sidebar_scenes_cost() {
    let ink = spaceport_sidebar::ambient::Ink {
        star: 0x827e91,
        accent: 0xd581ff,
    };
    for ambient in [Ambient::Starfield, Ambient::Warp, Ambient::Orbit] {
        let mut elapsed = Duration::ZERO;
        let mut count = 0;
        for phase in 0..PHASES {
            let started = Instant::now();
            let marks =
                spaceport_sidebar::ambient::marks(ambient, 232., 780., phase as f32 / 10., &ink);
            elapsed += started.elapsed();
            count = marks.len();
            black_box(marks);
        }
        let per_frame = elapsed.as_secs_f64() * 1000. / PHASES as f64;
        eprintln!("COST scene={ambient:?} marks={count} gen={per_frame:.3}ms");
    }
}
