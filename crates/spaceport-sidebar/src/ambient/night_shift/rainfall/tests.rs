//! Rainfall's storm: the lightning takes the city's windows and the floors come
//! back from the street up, and the block turns without a jump.

use super::*;

/// The windows of a floor `up` of the way up are lit until the strike, dark right
/// after it, and lit again before the loop closes, a lower floor sooner.
#[test]
fn the_strike_puts_the_windows_out_and_the_floors_come_back_in_order() {
    for up in [0.1, 0.5, 0.95] {
        assert_eq!(powered(STRIKE - 0.01, up), 1.);
        assert!(powered(STRIKE + 0.03, up) < 0.1);
        assert_eq!(powered(RELIT + 0.03, up), 1.);
    }
    let halfway = STRIKE + 0.24;
    assert!(powered(halfway, 0.1) > 0.99 && powered(halfway, 0.95) < 0.1);
}

/// The storm is quiet at the seam, and the bolt is only ever a short one.
#[test]
fn the_lightning_is_brief_and_gone_before_the_loop_closes() {
    let lit = (0..1200)
        .filter(|n| flash(*n as f32 / 1200.) > 0.05)
        .count();
    assert!((20..180).contains(&lit), "lit for {lit} of 1200");
    assert_eq!(flash(0.), 0.);
    assert_eq!(flash(1.), 0.);
}
