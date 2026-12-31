#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::ambient::{
    draw::Frame,
    garden, preview_fleet,
    study::{self, scene},
};
use gpui::{point, px};
use spaceport_settings::Ambient;

const FRAME: Duration = Duration::from_millis(16);
const PANEL: (f32, f32) = (232., 600.);

/// A scene with a clock of its own and a hand to throw it with.
struct Stand {
    momentum: Momentum,
    now: Instant,
}

impl Stand {
    fn new(kind: Kind) -> Self {
        Self::under(kind, false)
    }

    fn under(kind: Kind, reduced: bool) -> Self {
        let momentum = Momentum::new(kind, reduced, |_| {});
        let now = Instant::now();
        momentum.advance(now);
        Self { momentum, now }
    }

    fn run(&mut self, frames: usize) {
        for _ in 0..frames {
            self.now += FRAME;
            self.momentum.advance(self.now);
        }
    }

    fn press(&self, at: (f32, f32)) {
        let place = point(px(at.0), px(at.1));
        self.momentum.state.borrow_mut().press(Some((place, at)));
    }

    fn drag(&self, at: (f32, f32)) {
        let reduced = self.momentum.reduced;
        let place = point(px(at.0), px(at.1));
        self.momentum.state.borrow_mut().drag(place, at, reduced);
    }

    fn release(&self) {
        let reduced = self.momentum.reduced;
        self.momentum.state.borrow_mut().release(None, reduced);
    }

    /// A quick flick to the right, `y` from the middle.
    fn flick(&mut self, y: f32) {
        self.press((-60., y));
        for step in 1..=8 {
            self.drag((-60. + 18. * step as f32, y));
            self.run(1);
        }
        self.release();
        self.run(1);
    }

    fn speed(&self) -> f32 {
        self.momentum.whirl().speed
    }

    /// The seconds it takes to stop, at most `most`.
    fn stops_in(&mut self, most: f32) -> f32 {
        let frames = (most / FRAME.as_secs_f32()) as usize;
        let ran = (0..frames)
            .find(|_| {
                self.run(1);
                self.momentum.at_rest()
            })
            .unwrap_or_else(|| panic!("still moving after {most} seconds"));
        ran as f32 * FRAME.as_secs_f32()
    }
}

/// The frame `ambient` draws with `momentum` in it.
fn drawn(ambient: Ambient, momentum: &Momentum) -> Frame {
    let scene = scene(ambient).unwrap();
    let fleet = preview_fleet(scene);
    let (w, h) = PANEL;
    match momentum.air() {
        Some(air) => {
            let input = garden::Input {
                air: Some(air),
                ..garden::Input::default()
            };
            garden::played(&fleet, w, h, 3., &[], input, None).frame
        }
        None => {
            study::frame_retaining_in(scene, w, h, 3., &[], &fleet, None, None, &momentum.whirl())
        }
    }
}

const TURNING: [(Kind, Ambient); 2] = [
    (Kind::Towers, Ambient::Flashover),
    (Kind::Specimen, Ambient::Xenotype),
];
const ALL: [(Kind, Ambient); 3] = [TURNING[0], TURNING[1], (Kind::Garden, Ambient::Garden)];

#[test]
fn only_the_three_styles_can_be_thrown() {
    for ambient in Ambient::ALL.iter().copied() {
        let wanted = ALL.iter().find(|(_, style)| *style == ambient);
        assert_eq!(Kind::of(ambient), wanted.map(|(kind, _)| *kind));
    }
}

#[test]
fn a_still_figure_is_the_one_drawn_with_no_hand() {
    for (kind, ambient) in TURNING {
        let stand = Stand::new(kind);
        let scene = scene(ambient).unwrap();
        let plain = study::frame(scene, PANEL.0, PANEL.1, 3., &[], &preview_fleet(scene));
        assert_eq!(drawn(ambient, &stand.momentum).draws, plain.draws);
    }
}

#[test]
fn flicks_add_up_and_the_heavy_scene_needs_more_of_them() {
    let mut towers = Stand::new(Kind::Towers);
    let mut specimen = Stand::new(Kind::Specimen);
    towers.flick(0.);
    specimen.flick(0.);
    let first = towers.speed();
    assert!(first > 1., "one flick turns the towers: {first}");
    assert!(specimen.speed() > 2. * first, "the light one starts faster");
    for _ in 0..3 {
        let before = towers.speed();
        towers.flick(0.);
        assert!(towers.speed() > before, "a flick with the turn adds to it");
    }
}

#[test]
fn a_flick_the_other_way_turns_it_the_other_way() {
    let mut stand = Stand::new(Kind::Specimen);
    stand.press((60., 0.));
    for step in 1..=8 {
        stand.drag((60. - 18. * step as f32, 0.));
        stand.run(1);
    }
    stand.release();
    stand.run(1);
    assert!(stand.speed() < -2., "{}", stand.speed());
}

#[test]
fn a_throw_that_ends_before_the_next_frame_still_counts() {
    let mut stand = Stand::new(Kind::Specimen);
    stand.press((-60., 0.));
    stand.drag((60., 0.));
    stand.release();
    stand.run(2);
    // The fingers have hardly closed by then, so it is a nudge rather than a throw.
    assert!(stand.speed() > 0.1, "{}", stand.speed());
}

#[test]
fn loose_parts_lag_a_start_and_run_on_past_a_stop() {
    let mut stand = Stand::new(Kind::Specimen);
    stand.flick(0.);
    let lag = stand.momentum.whirl().sweep;
    assert!(lag < -0.1, "they lag the body: {lag}");
    for _ in 0..3 {
        stand.flick(0.);
    }
    stand.press((0., 0.));
    let ahead = (0..40)
        .map(|_| {
            stand.run(1);
            stand.momentum.whirl().sweep
        })
        .fold(f32::MIN, f32::max);
    assert!(ahead > 0.4, "they swing past it once caught: {ahead}");
}

#[test]
fn a_hand_catches_a_turning_scene_and_that_is_no_click() {
    for (kind, _) in TURNING {
        let mut stand = Stand::new(kind);
        stand.press((0., 0.));
        assert!(!stand.momentum.played(), "a press on a still scene");
        stand.release();
        for _ in 0..3 {
            stand.flick(0.);
        }
        stand.run(5);
        stand.press((0., 0.));
        assert!(stand.momentum.played(), "{kind:?} was caught");
        stand.run(180);
        assert!(stand.speed().abs() < 0.5, "{kind:?}: {}", stand.speed());
    }
}

#[test]
fn a_press_is_a_click_until_it_wanders() {
    let stand = Stand::new(Kind::Garden);
    stand.press((0., 0.));
    stand.drag((4., 0.));
    assert!(!stand.momentum.played());
    stand.drag((40., 0.));
    stand.drag((0., 0.));
    assert!(stand.momentum.played(), "coming back does not undo a drag");
    stand.release();
    stand.press((0., 0.));
    assert!(!stand.momentum.played(), "the next press starts again");
}

#[test]
fn a_pull_off_the_middle_tips_the_axis() {
    let lean = |y: f32| {
        let mut stand = Stand::new(Kind::Specimen);
        stand.flick(y);
        let whirl = stand.momentum.whirl();
        whirl.pitch.hypot(whirl.roll)
    };
    assert!(lean(-90.) > 4. * lean(15.), "{} {}", lean(-90.), lean(15.));
}

#[test]
fn every_scene_runs_down_to_its_own_frame_and_sleeps() {
    for (kind, ambient) in ALL {
        let mut stand = Stand::new(kind);
        let still = drawn(ambient, &stand.momentum).draws;
        for _ in 0..4 {
            stand.flick(-60.);
        }
        assert_ne!(drawn(ambient, &stand.momentum).draws, still, "{kind:?}");
        let ran = stand.stops_in(60.);
        assert!(ran > 2., "{kind:?} coasts, and stopped in {ran}");
        assert_eq!(stand.momentum.whirl(), Whirl::default(), "{kind:?}");
        if kind != Kind::Garden {
            assert_eq!(drawn(ambient, &stand.momentum).draws, still, "{kind:?}");
        }
        let before = stand.momentum.air();
        stand.run(60);
        assert_eq!(
            stand.momentum.air(),
            before,
            "a scene at rest takes no step"
        );
    }
}

#[test]
fn a_wild_hand_leaves_every_shape_finite() {
    for (kind, ambient) in ALL {
        let mut stand = Stand::new(kind);
        stand.press((0., 0.));
        for step in 0..240 {
            let far = if step % 2 == 0 { 1e5 } else { -1e5 };
            stand.drag((far, -far));
            stand.run(1);
            let whirl = stand.momentum.whirl();
            assert!(whirl.speed.is_finite() && whirl.speed.abs() < 60.);
        }
        stand.release();
        for draw in &drawn(ambient, &stand.momentum).draws {
            if let crate::ambient::draw::Draw::Path { points, .. } = draw {
                assert!(points.iter().all(|(x, y)| x.is_finite() && y.is_finite()));
            }
        }
        stand.stops_in(120.);
    }
}

#[test]
fn a_hidden_window_does_not_run_its_absence_at_once() {
    let mut stand = Stand::new(Kind::Specimen);
    stand.flick(0.);
    let before = stand.momentum.whirl().spin;
    stand.now += Duration::from_secs(3600);
    stand.momentum.advance(stand.now);
    let turned = stand.momentum.whirl().spin - before;
    assert!(turned > 0. && turned < 1.5, "{turned}");
}

#[test]
fn reduced_motion_follows_the_hand_and_goes_back() {
    for (kind, _) in TURNING {
        let mut stand = Stand::under(kind, true);
        stand.press((0., 0.));
        stand.drag((75., 0.));
        let held = stand.momentum.whirl();
        assert!((held.spin - 1.).abs() < 1e-4, "it turns with the hand");
        stand.run(30);
        assert_eq!(stand.momentum.whirl(), held, "nothing moves on its own");
        stand.release();
        assert_eq!(stand.momentum.whirl(), Whirl::default());
    }
    let mut garden = Stand::under(Kind::Garden, true);
    let still = garden.momentum.air();
    garden.flick(0.);
    garden.run(30);
    assert_eq!(garden.momentum.air(), still, "the air stays still");
}

#[test]
fn wind_bends_the_grass_where_the_hand_passes_and_lifts_leaves() {
    let mut stand = Stand::new(Kind::Garden);
    stand.press((-60., 0.));
    for step in 1..=8 {
        stand.drag((-60. + 18. * step as f32, 0.));
        stand.run(1);
    }
    let air = stand.momentum.air().unwrap();
    assert!(air.lean((40., 0.))[0] > 3., "{:?}", air.lean((40., 0.)));
    assert!(air.lean((40., 190.))[0].abs() < 1., "far grass stands");
    stand.release();
    let mut high: f32 = 0.;
    for _ in 0..90 {
        stand.run(1);
        let air = stand.momentum.air().unwrap();
        high = air
            .leaves
            .iter()
            .map(|leaf| leaf.at[2])
            .fold(high, f32::max);
    }
    assert!(high > 5., "leaves lift: {high}");
}

/// A creature leans in the wind, and the pointer has to find it where it leans.
#[test]
fn the_pointer_finds_a_creature_where_the_wind_leans_it() {
    let fleet = garden::preview_fleet();
    let mut stand = Stand::new(Kind::Garden);
    let glyphs = |air| {
        let input = garden::Input {
            air,
            ..garden::Input::default()
        };
        garden::played(&fleet, PANEL.0, PANEL.1, 3., &[], input, None).glyphs
    };
    let still = glyphs(stand.momentum.air());
    for y in [-200., -100., 0., 100., 200.] {
        stand.flick(y);
    }
    let blown = glyphs(stand.momentum.air());
    assert_ne!(still, blown, "the outlines lean too");
    for (still, blown) in still.iter().zip(blown.iter()) {
        assert_eq!(still.at, blown.at, "its feet stay where they were");
    }
}

/// What a thrown scene costs beside the same scene at rest. A measurement, which
/// holds nothing to a time because a busy machine must not fail it.
#[test]
#[ignore = "a measurement, not a regression: run with --release --ignored --nocapture"]
fn what_a_throw_costs() {
    const TICKS: usize = 240;
    let spent = |stand: &mut Stand, ambient: Ambient| {
        let mut cost = [0.; 2];
        for _ in 0..TICKS {
            let started = Instant::now();
            stand.run(1);
            cost[0] += started.elapsed().as_secs_f64() * 1e6 / TICKS as f64;
            let started = Instant::now();
            std::hint::black_box(drawn(ambient, &stand.momentum));
            cost[1] += started.elapsed().as_secs_f64() * 1e6 / TICKS as f64;
        }
        cost
    };
    for (kind, ambient) in ALL {
        let mut best = [f64::MAX; 4];
        for _ in 0..10 {
            let mut stand = Stand::new(kind);
            let still = spent(&mut stand, ambient);
            for _ in 0..4 {
                stand.flick(-60.);
            }
            let thrown = spent(&mut stand, ambient);
            for (best, now) in best.iter_mut().zip([still, thrown].concat()) {
                *best = best.min(now);
            }
        }
        let [asleep, still, steps, thrown] = best;
        println!(
            "{ambient:?}: at rest {asleep:.2} + {still:.0} us, thrown {steps:.2} + {thrown:.0} us"
        );
    }
}
