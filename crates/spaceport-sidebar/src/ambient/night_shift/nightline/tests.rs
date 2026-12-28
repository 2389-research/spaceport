//! Nightline's cars: each one crosses, docks and returns without a jump, hangs
//! still while it is docked, and always has room for its riders.

use super::*;

#[test]
fn a_car_crosses_docks_and_comes_back_without_a_jump() {
    const STEPS: usize = 1200;
    for n in 0..STEPS {
        let (now, next) = (
            trip(n as f32 / STEPS as f32),
            trip(fract((n + 1) as f32 / STEPS as f32)),
        );
        assert!((now.0 - next.0).abs() < 0.01, "moved {now:?} to {next:?}");
        assert!((now.2 - next.2).abs() < 0.05, "pulled {now:?} to {next:?}");
    }
    assert_eq!(trip(0.).0, -1.);
    assert_eq!(trip(0.45), (1., 0., 0.));
}

/// A car near its near end is nearer the viewer than at its far one, whichever
/// side of the shaft that is on: the crossing is one in depth.
#[test]
fn a_crossing_comes_toward_the_viewer() {
    for side in SIDES {
        let (far, near) = (cable(0., side, -side * RUN), cable(0., side, side * RUN));
        assert!(near[2] - far[2] > 40.);
        assert!((near[0] - far[0]) * side > 0.);
    }
}
