// ABOUTME: Pins MT-02's artwork ceilings: 8 MiB a window, 32 MiB the process, LRU out.
// ABOUTME: The budget is the accounting alone, so a test charges costs rather than painting.

// The module under test shares this file's name, so the path names the crate's.
use crate::identity::cache::{Budget, Cost, ENTRIES, PROCESS_BYTES, WINDOW_BYTES};

/// A million bytes, as the ceilings are stated in.
const MIB: u64 = 1024 * 1024;

/// What holding an entry costs: `cpu` MiB on the CPU pool and `gpu` on the GPU
/// one, which is how a treatment that keeps a raster is charged as well.
fn cost(cpu: u64, gpu: u64) -> Cost {
    Cost {
        cpu: cpu * MIB,
        gpu: gpu * MIB,
    }
}

#[test]
fn one_window_may_hold_eight_mib_and_not_a_byte_more() {
    let mut budget = Budget::default();
    let first = budget.charge(1, "a", cost(5, 0));
    assert!(first.held && first.dropped.is_empty());
    assert_eq!(budget.held_by(1), 5 * MIB);
    // A second path past the window's ceiling takes the first one's room: the
    // least recently used entry goes, not the window.
    let second = budget.charge(1, "b", cost(7, 0));
    assert!(second.held);
    assert_eq!(second.dropped, vec![(1, "a")]);
    assert_eq!(budget.held_by(1), 7 * MIB);
    assert_eq!(budget.total(), 7 * MIB);
    assert!(!budget.touch(1, &"a"), "a dropped entry is not held");
}

#[test]
fn the_least_recently_used_entry_of_a_window_goes_first() {
    let mut budget = Budget::default();
    for key in ["a", "b", "c"] {
        budget.charge(1, key, cost(3, 0));
    }
    assert_eq!(budget.held_by(1), 6 * MIB);
    // The third charge went past the window's ceiling, so "a" has already gone;
    // a use of "b" makes "c" the next to be shed.
    assert!(!budget.touch(1, &"a"));
    assert!(budget.touch(1, &"b"));
    let next = budget.charge(1, "d", cost(3, 0));
    assert_eq!(next.dropped, vec![(1, "c")]);
}

#[test]
fn the_process_ceiling_sheds_the_window_that_has_gone_longest() {
    let mut budget = Budget::default();
    // Four windows at 7 MiB are inside the process ceiling together.
    for window in 1..=4 {
        let charged = budget.charge(window, "path", cost(7, 0));
        assert!(
            charged.held && charged.dropped.is_empty(),
            "window {window}"
        );
    }
    assert_eq!(budget.total(), 28 * MIB);
    // The reader goes back to the first window, so the second is the one that
    // has gone longest without a use.
    assert!(budget.touch(1, &"path"));
    let fifth = budget.charge(5, "path", cost(7, 0));
    assert!(fifth.held);
    assert_eq!(
        fifth.dropped,
        vec![(2, "path")],
        "the oldest window gave way"
    );
    assert_eq!(budget.held_by(2), 0);
    assert_eq!(
        budget.held_by(1),
        7 * MIB,
        "the window in use kept its room"
    );
    assert!(budget.total() <= PROCESS_BYTES);
    // One more window takes the next oldest, which is the third.
    let sixth = budget.charge(6, "path", cost(7, 0));
    assert_eq!(sixth.dropped, vec![(3, "path")]);
    assert!(budget.total() <= PROCESS_BYTES);
}

#[test]
fn an_entry_past_a_ceiling_on_its_own_is_never_held() {
    let mut budget = Budget::default();
    let charged = budget.charge(1, "huge", cost(WINDOW_BYTES / MIB + 1, 0));
    assert!(!charged.held, "a path past the window is not held");
    assert!(
        charged.dropped.is_empty(),
        "and it emptied nothing for itself"
    );
    assert_eq!(budget.total(), 0);
    // The ceilings count both pools: a CPU buffer and its GPU allocation are
    // one entry's cost, and together they must fit.
    let both = budget.charge(1, "both", cost(4, 5));
    assert!(!both.held, "9 MiB across both pools is past one window's 8");
    let fitting = budget.charge(1, "fitting", cost(4, 4));
    assert!(fitting.held);
    assert_eq!(budget.held_by(1), WINDOW_BYTES);
}

#[test]
fn a_window_keeps_a_bounded_number_of_entries_whatever_they_cost() {
    let mut budget = Budget::default();
    for index in 0..=ENTRIES {
        let charged = budget.charge(1, index, cost(0, 0));
        if index < ENTRIES {
            assert!(charged.dropped.is_empty(), "entry {index} shed another");
        } else {
            assert_eq!(charged.dropped, vec![(1, 0)], "the oldest entry went");
        }
    }
    assert_eq!(budget.held_by(1), 0, "cheap entries cost nothing by bytes");
}

#[test]
fn a_travelled_entry_is_not_charged_twice() {
    let mut budget = Budget::default();
    budget.charge(1, "a", cost(2, 0));
    let again = budget.charge(1, "a", cost(2, 0));
    assert!(again.held && again.dropped.is_empty());
    assert_eq!(budget.held_by(1), 2 * MIB, "the entry was charged once");
}
