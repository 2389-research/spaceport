//! Dispatch's sheet: its labels fit the pleat they are printed on and clear the
//! margin, and the stamp is down on a pleat exactly when that pleat is struck.

use super::*;
use crate::ambient::night_shift::support::marks;

fn lot(high: f32) -> Lot {
    Lot {
        i: 0,
        at: (0., 0.),
        half: (116., high),
        c: marks(&[AgentStatus::Idle; 6], 0, 1),
    }
}

#[test]
fn labels_stay_on_their_pleat_and_out_of_the_margin() {
    for most in 1..=20 {
        let form = Form::of(most, 32.);
        let half = form.side() / 2.;
        for n in 0..most {
            let (x, y) = form.place(n);
            assert!(x + half <= PRINTED.1 + 0.01, "{n} of {most}: {x}");
            assert!(y.abs() + half <= 32., "{n} of {most}: {y}");
        }
        assert!(form.side() > 9., "{most} labels leave {}", form.side());
    }
}

#[test]
fn the_stamp_is_down_on_each_pleat_as_it_is_struck() {
    for high in [120., 242.] {
        let still = Desk::at(0., 0., &lot(high));
        let step = (still.foot - still.top) / still.pleats as f32;
        for k in 0..still.pleats {
            let desk = Desk::at(still.struck(k), 0., &lot(high));
            let (_, y, lift) = desk.riding();
            assert!(lift < 0.01, "{k}: {lift}");
            assert!((y - still.top - step * (k as f32 + 0.5)).abs() < 0.5);
            assert!(desk.kick(k) > 0.95);
        }
    }
}

/// The run back up has to end where the first pleat's turn begins, or the stamp
/// would jump as the loop closes.
#[test]
fn the_stamp_never_jumps() {
    let at = |f: usize| Desk::at((f % 960) as f32 / 960., 0., &lot(242.)).riding();
    for f in 0..960 {
        let ((x, y, lift), (u, v, rise)) = (at(f), at(f + 1));
        assert!((x - u).abs() < 3. && (y - v).abs() < 14., "{f}");
        assert!((lift - rise).abs() < 0.2, "{f}: {lift} to {rise}");
    }
}
