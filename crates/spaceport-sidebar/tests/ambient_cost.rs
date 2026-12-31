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
use spaceport_client::protocol::AgentStatus;
use spaceport_motion::AMBIENT_MAX_FPS;
use spaceport_settings::Ambient;
use spaceport_sidebar::ambient::{
    self, Creature, Fleet, FleetCounts, LOOP, Occupancy, draw::Draw, garden, outline, study,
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

/// The slots the Nearfield's table holds, in the handoff's order: the family's
/// ten studies, one per slot. An index past the family's table lays out at the
/// first study's span, so the walk stops at the table's own length.
const NEARFIELD_SLOTS: usize = 10;

/// The handoff's own row for each Nearfield study, in the family's order: the
/// pack's name for the study, and the mean and p95 milliseconds a frame's
/// geometry took in its `core.js`. The pack took them over 1,440 samples a study
/// in Node at 232 x 780 with forty mixed records.
const NEARFIELD_HANDOFF: [(&str, f64, f64); NEARFIELD_SLOTS] = [
    ("Keel", 0.928, 2.536),
    ("Sounder", 0.586, 0.939),
    ("Cantor", 0.820, 1.512),
    ("Flashover", 0.690, 1.069),
    ("Transfer", 0.748, 1.407),
    ("Chit", 0.399, 0.574),
    ("Pinion", 0.274, 0.366),
    ("Caldera", 0.684, 0.999),
    ("Cascade", 0.160, 0.297),
    ("Ward", 0.132, 0.221),
];

/// The handoff's own target for one frame's geometry: a fifth of a millisecond,
/// which eight of its ten Nearfield studies spend more than.
const HANDOFF_TARGET_MS: f64 = 0.2;

/// How many ticks a cartridge's game is measured over: one whole loop at the
/// ambient rate, so every phase of the loop is ticked and no part of it is
/// measured more than another.
const TICKS: usize = (LOOP * AMBIENT_MAX_FPS) as usize;

/// The budget one tick of a game keeps: a fifth of a millisecond, which at the
/// ambient rate is a little over one percent of a core. A game whose tick costs
/// more than this spends more on its own bookkeeping than the scene does on
/// everything it draws.
const TICK_BUDGET_MS: f64 = 0.2;

/// The budget one frame of a study keeps: about two milliseconds, which at the
/// ambient rate is a little over a tenth of one core. It is the handoff's own
/// target for a frame, and what the three new families were composed to hold.
const STUDY_BUDGET_MS: f64 = 2.0;

/// How many ticks the measured pointer takes to cross the panel's width: one
/// second at the ambient rate.
const CROSS: usize = AMBIENT_MAX_FPS as usize;

/// The agents a frame is measured against: two blocked ones, so the beacon is
/// measured lit rather than dark, and a cast of twelve in mixed states, which is
/// what a fleet garden draws in the gap a sidebar with twelve agents leaves. The
/// studies read none of it.
fn fleet() -> Fleet {
    let statuses = [
        AgentStatus::Blocked,
        AgentStatus::Blocked,
        AgentStatus::Working,
        AgentStatus::Working,
        AgentStatus::Working,
        AgentStatus::Working,
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::Idle,
        AgentStatus::Idle,
        AgentStatus::Done,
        AgentStatus::Done,
    ];
    Fleet::new(
        statuses
            .iter()
            .enumerate()
            .map(|(index, status)| Creature {
                endpoint: "local".into(),
                pane: format!("p{index}").into(),
                status: *status,
            })
            .collect(),
    )
}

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

/// The scene a style draws, or none for Off.
fn scene_of(ambient: Ambient) -> Option<study::Scene> {
    study::scene(ambient)
}

/// The scene's cost in `panel`: the geometry [`study::frame`] generates, and
/// the paths [`outline`] builds from it, over one loop of the animation.
///
/// The loop is walked [`SAMPLES`] times and the quickest walk reported, since
/// another process on the machine only ever adds to a sample: a minimum is the
/// one statistic a noisy machine cannot inflate.
fn measure(scene: study::Scene, panel: &Panel) -> Cost {
    let origin = point(px(0.), px(0.));
    let mut best: Option<Cost> = None;
    for _ in 0..SAMPLES {
        let mut cost = Cost::default();
        for phase in 0..PHASES {
            let seconds = phase as f32 / 10.;
            let started = Instant::now();
            let frame = study::frame(
                scene,
                panel.width,
                panel.height,
                seconds,
                panel.bands,
                &fleet(),
            );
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

/// The shapes one frame of `scene` makes in `panel`, for the counts beside the
/// times.
fn counts(scene: study::Scene, panel: &Panel) -> Cost {
    let frame = study::frame(scene, panel.width, panel.height, 0., panel.bands, &fleet());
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
            let Some(scene) = scene_of(ambient) else {
                continue;
            };
            let cost = measure(scene, panel).counted_by(counts(scene, panel));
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

/// Which handoff a study was ported from, in the order its package lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    DutyCycle,
    FarReach,
    NightShift,
}

impl Family {
    /// How many studies the package ports: the Duty Cycle's three watch-count
    /// designs are the Night Shift's, so its seven are the decorative ones.
    fn studies(self) -> usize {
        match self {
            Self::DutyCycle => 7,
            Self::FarReach => 20,
            Self::NightShift => 10,
        }
    }
}

/// The thirty-seven new studies and the family each came from, in each family's own
/// order: the Duty Cycle's seven decorative figures, the Far Reach's twenty and
/// the Night Shift's ten.
fn new_studies() -> Vec<(Family, Ambient, study::Scene)> {
    let mut studies = Vec::new();
    for &ambient in Ambient::ALL {
        let Some(scene) = scene_of(ambient) else {
            continue;
        };
        let family = match scene {
            study::Scene::Study(study::Study::DutyCycle(_)) => Family::DutyCycle,
            study::Scene::Study(study::Study::FarReach(_)) => Family::FarReach,
            study::Scene::Study(study::Study::NightShift(_)) => Family::NightShift,
            _ => continue,
        };
        studies.push((family, ambient, scene));
    }
    studies
}

/// What one frame of each of the three new families' studies costs, against the
/// handoff's own budget: a row per study, the slowest of each family, and the
/// slowest of all, so the study to cache first is named rather than guessed.
#[test]
#[ignore = "a measurement, not a regression: run with --release --ignored --nocapture"]
fn what_each_new_study_costs_against_the_handoffs_budget() {
    let panel = &PANELS[0];
    let mut studied = Vec::new();
    for (family, ambient, scene) in new_studies() {
        let cost = measure(scene, panel).counted_by(counts(scene, panel));
        eprintln!(
            "COST   study={ambient:?} family={family:?} gen={:.3}ms stroke={:.3}ms fill={:.3}ms total={:.3}ms core60={:.1}% draws={} quads={} strokes={} fills={} points={}",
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
        studied.push((family, ambient, cost));
    }
    for family in [Family::DutyCycle, Family::FarReach, Family::NightShift] {
        let mut count = 0;
        let mut worst: Option<(Ambient, &Cost)> = None;
        for (of_family, ambient, cost) in &studied {
            if *of_family != family {
                continue;
            }
            count += 1;
            if worst.is_none_or(|(_, best)| cost.total_ms() > best.total_ms()) {
                worst = Some((*ambient, cost));
            }
        }
        assert_eq!(count, family.studies(), "{family:?} has no row");
        if let Some((ambient, cost)) = worst {
            eprintln!(
                "COST family={family:?} studies={count} slowest={ambient:?} total={:.3}ms core60={:.1}%",
                cost.total_ms(),
                cost.core_at_60(),
            );
        }
    }
    let (_, slowest, cost) = studied
        .iter()
        .max_by(|a, b| a.2.total_ms().total_cmp(&b.2.total_ms()))
        .expect("a study");
    eprintln!(
        "COST studies={} budget={STUDY_BUDGET_MS:.3}ms slowest={slowest:?} total={:.3}ms headroom={:.3}ms",
        studied.len(),
        cost.total_ms(),
        STUDY_BUDGET_MS - cost.total_ms(),
    );
}

/// The Nearfield's studies, listed in the family's own order: the rows belong
/// beside the styles' own because the family's cost gate is still open. A slot
/// the family has not filled yet draws the floor alone and has no row.
///
/// Each row carries the handoff's own number for the same study beside it, so
/// the row reads as the port's cost against the pack's rather than on its own.
/// The two are different machines and different languages — Node with allocation
/// and garbage collection, at 232 x 780 with forty mixed records — so the pair is
/// the shape of the cost, not a ratio to hold anyone to.
///
/// #1321's safe default is to hold each study to the 0.75 ms average across the
/// existing studies at 232 x 780, and to start the cached-geometry pass on the
/// slowest one named here only if it exceeds that.
#[test]
#[ignore = "a measurement, not a regression: run with --release --ignored --nocapture"]
fn what_a_frame_of_each_nearfield_study_costs() {
    let mut slowest: Option<(usize, f64)> = None;
    for panel in &PANELS {
        let mut studied = Vec::new();
        for (i, &(name, handoff_mean, handoff_p95)) in NEARFIELD_HANDOFF.iter().enumerate() {
            let scene = study::Scene::Study(study::Study::Nearfield(i));
            let probe = study::frame(scene, panel.width, panel.height, 0., panel.bands, &fleet());
            if probe.draws.len() <= 1 {
                continue;
            }
            let cost = measure(scene, panel).counted_by(counts(scene, panel));
            eprintln!(
                "COST   study=Nearfield({i}) name={name} panel={} {}x{} gen={:.3}ms \
                 stroke={:.3}ms fill={:.3}ms total={:.3}ms core60={:.1}% draws={} quads={} \
                 strokes={} fills={} points={} handoff={handoff_mean:.3}ms/{handoff_p95:.3}ms \
                 p95 overTarget={}",
                panel.name,
                panel.width,
                panel.height,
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
                handoff_mean > HANDOFF_TARGET_MS,
            );
            if slowest.is_none_or(|(_, best)| cost.total_ms() > best) {
                slowest = Some((i, cost.total_ms()));
            }
            studied.push((i, name, cost));
        }
        let (slot, name, cost) = studied
            .iter()
            .max_by(|a, b| a.2.total_ms().total_cmp(&b.2.total_ms()))
            .expect("a ported study");
        eprintln!(
            "COST panel={} nearfield={} slowest=Nearfield({slot}) {name} total={:.3}ms core60={:.1}%",
            panel.name,
            studied.len(),
            cost.total_ms(),
            cost.core_at_60(),
        );
    }
    // The slowest study over every panel measured, and how many of the ten spend
    // more than the handoff's own geometry target: the two numbers #1321 asks a
    // reader to see before it decides whether to cache a figure's geometry.
    let (slot, total) = slowest.expect("a ported study");
    let over = NEARFIELD_HANDOFF
        .iter()
        .filter(|(_, mean, _)| *mean > HANDOFF_TARGET_MS)
        .count();
    eprintln!(
        "COST nearfield={NEARFIELD_SLOTS} slowest=Nearfield({slot}) {} total={total:.3}ms \
         handoffTarget={HANDOFF_TARGET_MS:.3}ms over={over} of {NEARFIELD_SLOTS}",
        NEARFIELD_HANDOFF[slot].0,
    );
}

/// What one tick of each cartridge's game costs, against the budget a tick
/// keeps: the frame the game's own tick entry point draws from the fleet, the
/// panel's gap, the loop's seconds, and a pointer crossing the gap.
///
/// A cartridge is a style that is a game rather than a study, and its row is the
/// cost of one tick of it as the sidebar plays it. The fleet garden is the only
/// one there is; a game added beside it gets its own row here, and is measured
/// through its own tick rather than through `study::frame`.
#[test]
#[ignore = "a measurement, not a regression: run with --release --ignored --nocapture"]
fn what_a_tick_of_each_cartridge_costs() {
    let panel = &PANELS[0];
    let fleet = fleet();
    // The pointer crosses at the height a creature stands at, so it meets one.
    let level = garden::played(
        &fleet,
        panel.width,
        panel.height,
        0.,
        panel.bands,
        garden::Input::default(),
        None,
    )
    .glyphs
    .first()
    .expect("a fleet with agents has creatures")
    .at
    .1;
    let mut best = f64::MAX;
    let mut draws = 0;
    let mut hovered = 0;
    for _ in 0..SAMPLES {
        let mut elapsed = 0.;
        for tick in 0..TICKS {
            let seconds = tick as f32 / AMBIENT_MAX_FPS;
            let at = pointer_at(panel, level, tick);
            let started = Instant::now();
            let played = garden::played(
                &fleet,
                panel.width,
                panel.height,
                seconds,
                panel.bands,
                garden::Input {
                    at: Some(at),
                    touch: None,
                    air: None,
                },
                None,
            );
            elapsed += started.elapsed().as_secs_f64() * 1000.;
            let played = black_box(&played);
            draws = played.frame.draws.len();
            if played.glyphs.iter().any(|glyph| glyph.holds(at)) {
                hovered += 1;
            }
        }
        best = best.min(elapsed / TICKS as f64);
    }
    assert!(
        hovered > 0,
        "the sweep never hovered a creature, so the row does not measure the \
         hover ring it claims to: {hovered} of {SAMPLES} * {TICKS} ticks"
    );
    eprintln!(
        "COST cartridge=Garden ticks={TICKS} tick={best:.4}ms budget={TICK_BUDGET_MS:.3}ms \
         core60={:.2}% draws={draws} hover={hovered}",
        best * 60. / 10.,
    );
}

/// Where the pointer is `tick` ticks into the loop, in `panel`: it crosses the
/// panel's width once a second at `level`, so every tick pays for the hit test
/// and the hover ring a pointer in the gap costs. The test counts the ticks whose
/// creature the pointer is on and fails when the sweep never hovers one, instead
/// of silently measuring a no-hover tick.
fn pointer_at(panel: &Panel, level: f32, tick: usize) -> (f32, f32) {
    let across = (tick % CROSS) as f32 / CROSS as f32;
    (12. + across * (panel.width - 24.), level)
}

/// The fleets the fleet weather is measured over: an empty house, one agent of
/// every state, the harness's own mixed twelve, a full lattice of twenty-four
/// and a sixty-four-agent fleet past the lattice's slots.
fn weather_fleets() -> [(&'static str, FleetCounts); 5] {
    [
        ("empty", FleetCounts::default()),
        (
            "one-each",
            FleetCounts {
                blocked: 1,
                done: 1,
                idle: 1,
                unknown: 1,
                working: 1,
            },
        ),
        ("mixed-12", fleet().counts()),
        (
            "full-24",
            FleetCounts {
                blocked: 2,
                done: 4,
                idle: 6,
                unknown: 0,
                working: 12,
            },
        ),
        (
            "fleet-64",
            FleetCounts {
                blocked: 2,
                done: 8,
                idle: 14,
                unknown: 0,
                working: 40,
            },
        ),
    ]
}

/// What one frame of the fleet weather costs across the fleets its lattice was
/// capped for: a row per fleet at the sidebar's own width, walking one loop of
/// the animation through its own entry point, with the counts the caller builds
/// from the fleet.
///
/// Each row reports the draws one frame made, so the lattice's own ceiling — the
/// country and one weather system per slot, whatever the fleet's size — is read
/// beside the time it cost. The weather is a whole figure, so it answers to a
/// study's budget.
#[test]
#[ignore = "a measurement, not a regression: run with --release --ignored --nocapture"]
fn what_a_frame_of_the_fleet_weather_costs() {
    let panel = &PANELS[0];
    for (name, counts) in weather_fleets() {
        let mut best = f64::MAX;
        let mut draws = 0;
        for _ in 0..SAMPLES {
            let mut elapsed = 0.;
            for phase in 0..PHASES {
                let seconds = phase as f32 / 10.;
                let started = Instant::now();
                let frame =
                    ambient::fleet::frame(panel.width, panel.height, seconds, panel.bands, counts);
                elapsed += started.elapsed().as_secs_f64() * 1000.;
                draws = black_box(&frame).draws.len();
            }
            best = best.min(elapsed / PHASES as f64);
        }
        eprintln!(
            "COST weather={name} agents={} frame={best:.4}ms budget={STUDY_BUDGET_MS:.3}ms \
             core60={:.2}% draws={draws}",
            counts.total(),
            best * 60. / 10.,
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
    let cost = measure(scene_of(Ambient::Lock).expect("a study"), &panel);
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
