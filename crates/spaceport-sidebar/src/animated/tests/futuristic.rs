//! The 2389 sets: each of their five statuses draws its own mark inside its
//! slot, the marks that move start on the frame GPUI holds under reduced
//! motion, and the assets behind them are all embedded.

use super::*;
use crate::agents::status_key;
use gpui::AssetSource;
use spaceport_icons::Icons;

/// The sets this file covers, and the selector each status of them draws.
/// One table, so a mark that lost its name fails here rather than in a row.
const SETS: [(StatusIcons, [(&str, AgentStatus); 5]); 3] = [
    (
        StatusIcons::Warp,
        [
            ("status-warp", AgentStatus::Working),
            ("status-warp-prism", AgentStatus::Blocked),
            ("status-warp-star", AgentStatus::Done),
            ("status-warp-cryo", AgentStatus::Idle),
            ("status-warp-static", AgentStatus::Unknown),
        ],
    ),
    (
        StatusIcons::Radar,
        [
            ("status-radar", AgentStatus::Working),
            ("status-radar-lock", AgentStatus::Blocked),
            ("status-radar-check", AgentStatus::Done),
            ("status-radar-standby", AgentStatus::Idle),
            ("status-radar-lost", AgentStatus::Unknown),
        ],
    ),
    (
        StatusIcons::Saucer,
        [
            ("status-saucer", AgentStatus::Working),
            ("status-saucer-beacon", AgentStatus::Blocked),
            ("status-saucer-docked", AgentStatus::Done),
            ("status-saucer-hover", AgentStatus::Idle),
            ("status-saucer-crop", AgentStatus::Unknown),
        ],
    ),
];

struct SizedMark {
    set: StatusIcons,
    status: AgentStatus,
    size: f32,
}

impl Render for SizedMark {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size(px(self.size))
            .flex()
            .items_center()
            .justify_center()
            .child(mark(self.set, self.status, self.size, 0xf9e2af))
    }
}

/// Every mark of the three sets fills its slot and no more, at the size a row
/// draws a 12px compact row and a 16px comfortable one, so all five states of
/// a set show at sidebar scale.
#[gpui::test]
fn every_2389_mark_draws_inside_its_slot(cx: &mut TestAppContext) {
    for side in [12., 16.] {
        for (set, marks) in SETS {
            for (selector, status) in marks {
                let (_, cx) = cx.add_window_view(|_, _| SizedMark {
                    set,
                    status,
                    size: side,
                });
                cx.update(|window, cx| window.draw(cx).clear(cx));
                let slot = size(px(side), px(side));
                let drawn = cx
                    .debug_bounds(selector)
                    .unwrap_or_else(|| panic!("{set:?} {status:?} draws no {selector}"));
                let case = format!("{set:?} {status:?} drawing {selector}");
                assert_eq!(drawn.size, slot, "{case}");
                assert_eq!(
                    (drawn.center().x, drawn.center().y),
                    (px(side / 2.), px(side / 2.)),
                    "{case} is not centered in its slot"
                );
            }
        }
    }
}

/// A mark whose animation GPUI holds under reduced motion keeps the loop's
/// first frame, so that frame has to be the whole mark: a pulse at full size
/// and opacity, and a saucer level rather than tilted.
#[test]
fn every_moving_2389_mark_starts_on_its_whole_frame() {
    assert_eq!(swell(0.), 1.);
    assert_eq!(saucer::rock(0.), 0.);
}

/// A pulse breathes between two bounds a blocked row still reads at, and its
/// loop returns to where it began.
#[test]
fn a_pulse_breathes_within_its_bounds() {
    let values = (0..100)
        .map(|step| swell(step as f32 / 100.))
        .collect::<Vec<_>>();
    assert!(
        values.iter().all(|value| (0. ..=1.).contains(value)),
        "{values:?}"
    );
    assert_eq!(values[0], 1.);
    // Half way round is the smallest, and never less than the floor.
    assert!(values[50] < 0.0001, "{}", values[50]);
    assert!((PULSE_MIN + (1. - PULSE_MIN) * values[50] - PULSE_MIN).abs() < 0.0001);
    assert!(values[..51].windows(2).all(|pair| pair[0] >= pair[1]));
    assert!(values[50..].windows(2).all(|pair| pair[0] <= pair[1]));
}

/// A saucer rocks level, then as far as its limit either side, so the wobble
/// reads as hovering and stays inside the slot it is drawn in.
#[test]
fn a_saucer_rocks_level_and_within_its_limit() {
    let rock = (0..100)
        .map(|step| saucer::rock(step as f32 / 100.))
        .collect::<Vec<_>>();
    assert!(
        rock.iter()
            .all(|degrees| degrees.abs() <= saucer::ROCK_DEGREES)
    );
    assert!(
        rock.iter()
            .any(|degrees| *degrees > saucer::ROCK_DEGREES * 0.9)
    );
    assert!(
        rock.iter()
            .any(|degrees| *degrees < -saucer::ROCK_DEGREES * 0.9)
    );
    assert!(rock[0].abs() < 0.0001);
    // Half a loop round, it is level again the other way through.
    assert!(rock[50].abs() < 0.0001);
}

/// No 2389 loop is so quick that a mark flickers, or so slow that a busy row
/// reads as still, and every blocked mark pulses faster than its set's working
/// mark turns, so an agent that needs you reads as more urgent than a busy one.
#[test]
fn every_2389_loop_stays_within_the_motion_budget() {
    let blocked = [warp::PULSE_MS, radar::PULSE_MS, saucer::BEACON_MS];
    let working = [warp::TURN_MS, radar::SWEEP_MS, saucer::WOBBLE_MS];
    for period in blocked.into_iter().chain(working) {
        assert!((500..=2000).contains(&period), "{period}ms");
    }
    assert!(
        blocked.into_iter().zip(working).all(|pair| pair.0 < pair.1),
        "{blocked:?} is not faster than {working:?}"
    );
}

/// Each of the three sets draws `icons/status-<set>-<status>.svg`, and every
/// one of those assets is embedded, so no mark of a set can ship as nothing.
#[test]
fn every_2389_mark_asset_is_embedded() {
    for (set, marks) in SETS {
        for (_, status) in marks {
            let path = format!("icons/status-{}-{}.svg", set.as_str(), status_key(status));
            assert!(
                Icons.load(&path).unwrap().is_some(),
                "{path} is not embedded"
            );
        }
    }
}
