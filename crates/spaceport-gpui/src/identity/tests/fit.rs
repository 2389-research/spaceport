// ABOUTME: Pins LY-01's ladder, LY-02's restore clock and LY-03's yield in the pure model.
// ABOUTME: Every clock here is a synthetic Instant: nothing waits on the wall clock.
use super::*;

use display::{Density, Role};
use fixtures::{FIRST, commit};
// The module under test shares this file's name, so the path names the crate's.
use crate::identity::fit::{Decision, Fit, Inputs, RESTORE, SPARE};
use measure::Rect;
use state::Corner;
use std::time::{Duration, Instant};

/// The size every part of these lists is shaped at.
const TEXT_SIZE: f32 = 12.;

/// The three sizes LY-02 publishes, as the pane's usable bounds.
const WIDE: Rect = Rect {
    bottom: 720.,
    left: 0.,
    right: 1_200.,
    top: 0.,
};
const CALLSIGN_BUDGET: Rect = Rect {
    bottom: 360.,
    left: 0.,
    right: 620.,
    top: 0.,
};
const NARROW: Rect = Rect {
    bottom: 200.,
    left: 0.,
    right: 320.,
    top: 0.,
};

/// Seven logical pixels a character, as the other measure tests count it.
fn advance(_role: Role, text: &str, _size: f32) -> f32 {
    text.chars().count() as f32 * 7.
}

/// One frame's inputs for a pane of `usable` size, free of other surfaces, with
/// nothing folded by hand, at `now`.
fn frame<'a>(usable: Rect, now: Instant, start: Density) -> Inputs<'a> {
    Inputs {
        active: true,
        advance: &advance,
        corner: Corner::Free,
        manual: None,
        requested: false,
        now,
        obstacles: &[],
        rtl: false,
        start,
        text_size: TEXT_SIZE,
        usable,
    }
}

/// The same frame with `obstacles` holding part of the corner.
fn busy<'a>(usable: Rect, now: Instant, corner: Corner, obstacles: &'a [Rect]) -> Inputs<'a> {
    Inputs {
        obstacles,
        corner,
        ..frame(usable, now, Density::Expanded)
    }
}

/// The identity every case draws: a project, a machine, the tab the sidebar
/// numbers it and the code ID-02 gave it.
fn prepared() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"))
}

/// The rung `decision` draws, `None` where it draws nothing.
fn rung(decision: &Decision) -> Option<Density> {
    decision.density()
}

#[test]
fn the_three_published_sizes_select_full_fit_or_tab() {
    let identity = prepared();
    let now = Instant::now();
    let mut fit = Fit::default();
    // 1,200 × 720 leaves every full size its room.
    let wide = fit.observe(&identity, &frame(WIDE, now, Density::Expanded));
    assert_eq!(rung(&wide), Some(Density::Expanded));
    // 620 × 360 gives Callsign the 26,784 px² budget: the expanded plate takes
    // 283 × 78 = 22,074 px², so it fits here rather than folding.
    assert_eq!(620. * 360. * 0.12, 26_784.);
    let callsign = fit.observe(&identity, &frame(CALLSIGN_BUDGET, now, Density::Expanded));
    assert_eq!(rung(&callsign), Some(Density::Expanded));
    // 320 × 200 selects the tab, and the tab is measured, not assumed.
    let narrow = fit.observe(&identity, &frame(NARROW, now, Density::Expanded));
    assert_eq!(rung(&narrow), Some(Density::Tab));
    let plate = narrow.placement.expect("the tab is drawn").rect;
    assert_eq!(plate.top, 8., "the insets tighten under 406 px");
    assert_eq!(plate.right, 320. - 8.);
    assert!(plate.width() >= 112. && plate.width() <= 240.);
    // The starting size still decides what a pane that can hold both draws.
    let mut tabbed = Fit::default();
    let started = tabbed.observe(&identity, &frame(WIDE, now, Density::Tab));
    assert_eq!(rung(&started), Some(Density::Tab));
}

#[test]
fn a_fold_is_immediate_and_a_restore_waits_out_the_spare_and_the_window() {
    let identity = prepared();
    let start = Instant::now();
    let mut fit = Fit::default();
    assert_eq!(
        rung(&fit.observe(&identity, &frame(WIDE, start, Density::Expanded))),
        Some(Density::Expanded),
        "a first frame has no fold to recover from"
    );
    // A pane that no longer holds the expanded plate takes the tab on the frame
    // it stops fitting.
    let folded = fit.observe(&identity, &frame(NARROW, start, Density::Expanded));
    assert_eq!(rung(&folded), Some(Density::Tab));
    assert!(!folded.restoring);
    // Growing back leaves the tab while the restore window is unfinished, and
    // the corner says it is watching the clock.
    for elapsed in [0, 149] {
        let watched = fit.observe(
            &identity,
            &frame(
                WIDE,
                start + Duration::from_millis(elapsed),
                Density::Expanded,
            ),
        );
        assert_eq!(rung(&watched), Some(Density::Tab), "{elapsed} ms");
        assert!(watched.restoring, "{elapsed} ms is inside the window");
    }
    let restored = fit.observe(&identity, &frame(WIDE, start + RESTORE, Density::Expanded));
    assert_eq!(rung(&restored), Some(Density::Expanded));
    assert!(!restored.restoring);
    // A fit that drops inside the window starts it again: 150 ms of *stable*
    // fit is what LY-02 asks for.
    let short = fit.observe(&identity, &frame(NARROW, start, Density::Expanded));
    assert_eq!(rung(&short), Some(Density::Tab));
    let half = start + Duration::from_millis(100);
    assert!(
        fit.observe(&identity, &frame(WIDE, half, Density::Expanded))
            .restoring
    );
    assert!(
        !fit.observe(&identity, &frame(NARROW, half, Density::Expanded))
            .restoring
    );
    let again = half + Duration::from_millis(100);
    assert_eq!(
        rung(&fit.observe(&identity, &frame(WIDE, again, Density::Expanded))),
        Some(Density::Tab),
        "the interruption started the window over"
    );
}

#[test]
fn a_larger_rung_without_the_spare_width_is_never_restored() {
    let identity = prepared();
    let now = Instant::now();
    // 300 × 700 holds the 283 px plate with 5 px to spare, under LY-02's 12.
    let tight = Rect {
        bottom: 700.,
        left: 0.,
        right: 300.,
        top: 0.,
    };
    let mut fit = Fit::default();
    assert_eq!(
        rung(&fit.observe(&identity, &frame(tight, now, Density::Expanded))),
        Some(Density::Expanded),
        "a first frame takes the plate that fits, spare or not"
    );
    assert_eq!(
        rung(&fit.observe(&identity, &frame(NARROW, now, Density::Expanded))),
        Some(Density::Tab)
    );
    for elapsed in [0, 10_000] {
        let watched = fit.observe(
            &identity,
            &frame(
                tight,
                now + Duration::from_millis(elapsed),
                Density::Expanded,
            ),
        );
        assert_eq!(rung(&watched), Some(Density::Tab), "{elapsed} ms");
        assert!(!watched.restoring, "no spare, so no restore is pending");
    }
    // The plate fits there all the same: the spare is what LY-02 restores on.
    let placed = measure::fit(
        &identity,
        &measure::Inputs {
            advance: &advance,
            obstacles: &[],
            rtl: false,
            start: Density::Expanded,
            text_size: TEXT_SIZE,
            usable: tight,
        },
        Density::Expanded,
    )
    .expect("the expanded plate fits this pane");
    let free = measure::room(tight, &[]);
    let spare = free.width() - placed.rect.width();
    assert!(spare > 0. && spare < SPARE, "{spare} px spare");
}

#[test]
fn a_manual_fold_wins_and_stays_this_windows_own() {
    let identity = prepared();
    let start = Instant::now();
    let mut first = Fit::default();
    let manual = Inputs {
        manual: Some(Density::Tab),
        ..frame(WIDE, start, Density::Expanded)
    };
    // Manual tab mode always wins, even where the expanded plate fits.
    for elapsed in [0, 5_000] {
        let drawn = first.observe(
            &identity,
            &Inputs {
                now: start + Duration::from_millis(elapsed),
                ..manual
            },
        );
        assert_eq!(rung(&drawn), Some(Density::Tab), "{elapsed} ms");
        assert!(!drawn.restoring);
    }
    // A fold, a shrink and a grow leave the manual tab where it was: a fit
    // cannot raise the rung the reader chose.
    let kept = |now: Instant, usable: Rect| Inputs {
        manual: Some(Density::Tab),
        ..frame(usable, now, Density::Expanded)
    };
    assert_eq!(
        rung(&first.observe(&identity, &kept(start, NARROW))),
        Some(Density::Tab)
    );
    let grown = first.observe(&identity, &kept(start + Duration::from_millis(900), WIDE));
    assert_eq!(rung(&grown), Some(Density::Tab));
    assert!(!grown.restoring);
    // Another window keeps its own fold and follows the starting size.
    let mut second = Fit::default();
    assert_eq!(
        rung(&second.observe(&identity, &frame(WIDE, start, Density::Expanded))),
        Some(Density::Expanded),
        "one window's manual fold is not another's"
    );
}

#[test]
fn a_manual_expansion_is_honored_the_frame_it_fits() {
    let identity = prepared();
    let start = Instant::now();
    let mut fit = Fit::default();
    // The reader folds to the tab by hand.
    let folded = fit.observe(
        &identity,
        &Inputs {
            manual: Some(Density::Tab),
            ..frame(WIDE, start, Density::Expanded)
        },
    );
    assert_eq!(rung(&folded), Some(Density::Tab));
    // Asking for the plate again draws it on that frame: LY-02's restore
    // window is the ladder's, not the reader's.
    let asked = fit.observe(
        &identity,
        &Inputs {
            manual: Some(Density::Expanded),
            requested: true,
            ..frame(WIDE, start, Density::Expanded)
        },
    );
    assert_eq!(rung(&asked), Some(Density::Expanded));
    assert!(!asked.restoring);
    // The request is drawn and becomes the window's size choice: a fold the
    // ladder makes later waits out LY-02's restore window like any other.
    let folded = fit.observe(
        &identity,
        &Inputs {
            manual: Some(Density::Expanded),
            ..frame(NARROW, start, Density::Expanded)
        },
    );
    assert_eq!(rung(&folded), Some(Density::Tab));
    let watched = fit.observe(
        &identity,
        &Inputs {
            manual: Some(Density::Expanded),
            ..frame(WIDE, start + Duration::from_millis(100), Density::Expanded)
        },
    );
    assert_eq!(
        rung(&watched),
        Some(Density::Tab),
        "a fit-driven fold still waits out the restore window"
    );
    assert!(watched.restoring);
}

#[test]
fn an_inactive_window_keeps_its_badge_static() {
    let identity = prepared();
    let start = Instant::now();
    let mut fit = Fit::default();
    assert_eq!(
        rung(&fit.observe(&identity, &frame(WIDE, start, Density::Expanded))),
        Some(Density::Expanded)
    );
    assert_eq!(
        rung(&fit.observe(&identity, &frame(NARROW, start, Density::Expanded))),
        Some(Density::Tab)
    );
    // The reader looks elsewhere: the corner keeps the tab it has, however long
    // the larger rung has fitted, and asks for no frame to restore it.
    for elapsed in [0, 10_000] {
        let behind = fit.observe(
            &identity,
            &Inputs {
                active: false,
                ..frame(
                    WIDE,
                    start + Duration::from_millis(elapsed),
                    Density::Expanded,
                )
            },
        );
        assert_eq!(rung(&behind), Some(Density::Tab), "{elapsed} ms");
        assert!(!behind.restoring, "{elapsed} ms asks for no frame");
    }
    // Looking back starts the window then, not earlier.
    let seen = start + Duration::from_millis(10_000);
    assert!(
        fit.observe(&identity, &frame(WIDE, seen, Density::Expanded))
            .restoring
    );
    assert_eq!(
        rung(&fit.observe(&identity, &frame(WIDE, seen + RESTORE, Density::Expanded))),
        Some(Density::Expanded)
    );
}

#[test]
fn the_corner_yields_to_a_tab_at_the_same_anchor_then_hides() {
    let identity = prepared();
    let now = Instant::now();
    let usable = Rect {
        bottom: 600.,
        left: 0.,
        right: 800.,
        top: 0.,
    };
    // The find bar hangs at the pane's upper right, exactly where the plate
    // goes; a tab is tried at the same anchor, below it.
    let bars = [Rect::new(800. - 332., 0., 332., 46.)];
    let placed = busy(usable, now, Corner::Find, &bars);
    let yielded = Fit::default().observe(&identity, &placed);
    let tab = yielded.placement.expect("the tab fits below the bar");
    assert_eq!(tab.display.density, Density::Tab);
    assert_eq!(tab.rect.right, 800. - 12., "the anchor did not move");
    assert_eq!(tab.rect.top, 46., "the tab starts below what it yields to");
    assert!(!yielded.restoring);
    // Even the tab can fail, and then the overlay hides until the pane is clear.
    let crowded = [Rect::new(0., 0., 800., 61.)];
    for corner in [Corner::Find, Corner::Reconnect, Corner::Popup] {
        assert_eq!(
            rung(&Fit::default().observe(&identity, &busy(usable, now, corner, &crowded))),
            Some(Density::Tab),
            "{corner:?}"
        );
    }
    // A caret or a composition box that leaves no room for the tab hides it.
    let under_the_finder = Rect {
        bottom: 80.,
        left: 0.,
        right: 800.,
        top: 0.,
    };
    for corner in [Corner::Composition, Corner::SearchHit] {
        let hidden =
            Fit::default().observe(&identity, &busy(under_the_finder, now, corner, &crowded));
        assert_eq!(rung(&hidden), None, "{corner:?}");
        assert!(!hidden.restoring);
    }
}
