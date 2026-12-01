//! Evening out the panes side by side along a split, whatever shares a drag
//! or a resize left.

use super::*;

/// `count` panes named `prefix`0, `prefix`1, and on.
fn names(prefix: &str, count: usize) -> Vec<String> {
    (0..count).map(|index| format!("{prefix}{index}")).collect()
}

/// `names` split off one another along `axis`, as a split off the last one
/// makes them.
fn chain(axis: Axis, names: &[String]) -> Panes {
    let mut panes = Panes::single(id(&names[0]));
    for pair in names.windows(2) {
        panes.split(&id(&pair[0]), axis, id(&pair[1])).unwrap();
    }
    panes
}

#[test]
fn equalize_gives_the_panes_along_a_split_equal_parts() {
    for (axis, count) in [
        (Axis::Row, 2),
        (Axis::Row, 3),
        (Axis::Column, 3),
        // Every pane in one row: the outer shares of such a chain would
        // fall below the smallest a split may take.
        (Axis::Row, 16),
    ] {
        let names = names("p", count);
        let mut panes = chain(axis, &names);
        let direction = match axis {
            Axis::Row => Direction::Right,
            Axis::Column => Direction::Down,
        };
        for _ in 0..3 {
            assert!(panes.resize(&id(&names[0]), direction));
        }
        assert!(panes.equalize(), "{axis:?} of {count}");
        for (pane, rect) in panes.rects() {
            let part = match axis {
                Axis::Row => rect.width,
                Axis::Column => rect.height,
            };
            assert!(
                (part - 1. / count as f32).abs() < 0.01,
                "{axis:?} of {count}: {pane} takes {part}"
            );
        }
        assert_eq!(
            (panes.terminals())
                .into_iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            names,
            "the panes keep their order"
        );
        assert!(!panes.equalize(), "{axis:?} of {count} is already even");
    }
}

#[test]
fn a_pane_stacked_beside_others_counts_once_across() {
    let mut panes = three();
    assert!(panes.resize(&id("t1"), Direction::Right));
    assert!(panes.resize(&id("t2"), Direction::Down));
    assert!(panes.equalize());
    assert_eq!(panes, three());
}

#[test]
fn equalize_leaves_a_single_pane_alone() {
    assert!(!Panes::single(id("t1")).equalize());
}
