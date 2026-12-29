//! Concourse's hall: riders go round at the steps' own pace, held passengers
//! stand still at gates of their own, the lift calls at every floor and comes
//! home, no mark jumps, and a frame keeps to its budget.

use super::super::tests::depth::{in_a_berth, keeps_to_budget, never_jumps};
use super::*;
use crate::ambient::space::near;

const HALF: (f32, f32) = (116., 236.);

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(14, 5_600, 26_000);
}

#[test]
fn the_lift_calls_at_every_floor_and_comes_home() {
    in_a_berth(HALF, 13, |berth| {
        let car = |t: f32| Hall::at(t, 0.3, berth).car();
        let top = Hall::at(0., 0.3, berth).storeys;
        for floor in 0..=top {
            let stood = (0..480)
                .filter(|n| (car(*n as f32 / 480.) - floor as f32).abs() < 0.01)
                .count();
            assert!(stood > 8, "floor {floor}: {stood}");
        }
        assert!(car(0.).abs() < 0.001 && car(0.999).abs() < 0.001);
    });
}

#[test]
fn a_held_passenger_never_moves_and_a_rider_always_does() {
    in_a_berth(HALF, 13, |berth| {
        let (one, two) = (Hall::at(0.2, 0.3, berth), Hall::at(0.27, 0.3, berth));
        for (j, rider) in one.riders.iter().enumerate() {
            let gone = apart(one.stand(j), two.stand(j));
            assert_eq!(gone < 0.001, rider.held, "{j}: {gone}");
        }
        assert!(one.riders.iter().any(|rider| rider.held));
    });
}

/// Every passenger has a place of their own, whatever their storey carries.
#[test]
fn passengers_keep_clear_of_each_other_on_a_storey() {
    for n in [13, 40] {
        in_a_berth(HALF, n, |berth| {
            for step in 0..24 {
                let hall = Hall::at(step as f32 / 24., 1., berth);
                for a in 0..n {
                    for b in 0..a {
                        if hall.riders[a].storey == hall.riders[b].storey {
                            let gap = apart(hall.stand(a), hall.stand(b));
                            assert!(gap > 9., "{a} and {b} of {n}: {gap}");
                        }
                    }
                }
            }
        });
    }
}

#[test]
fn a_round_closes_and_runs_its_whole_length() {
    in_a_berth(HALF, 13, |berth| {
        let hall = Hall::at(0., 0.3, berth);
        let way = hall.round(1);
        assert!(apart(Hall::along(&way, 0.), Hall::along(&way, hall.long())) < 0.01);
    });
}

#[test]
fn no_mark_jumps_between_ticks() {
    for n in [1, 13, 40] {
        in_a_berth(HALF, n, |berth| {
            never_jumps(6., |t| {
                let hall = Hall::at(t, 1., berth);
                (0..n).map(|j| hall.mark(j)).collect()
            });
        });
    }
}

/// The hall leans less the taller it is, so nobody on its top floor is carried
/// out of the panel, nor anybody at its foot.
#[test]
fn every_passenger_stays_in_the_gap_however_tall_it_is() {
    for high in [120., 236., 330., 450., 650.] {
        in_a_berth((116., high), 40, |berth| {
            for step in 0..96 {
                let hall = Hall::at(step as f32 / 96., 1., berth);
                for j in 0..40 {
                    let at = hall.mark(j);
                    let (x, y) = (at[0] * near(at[2]), at[1] * near(at[2]));
                    assert!(x.abs() < 110. && y.abs() < high - 6., "{x} {y} of {high}");
                }
            }
        });
    }
}
