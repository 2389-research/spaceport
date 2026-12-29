//! Orchard's crown: lanterns share it without covering each other, and the gust
//! leans on the near side first and leaves the tree standing where it was.

use super::*;
use crate::ambient::night_shift::support::marks;

fn tree(t: f32, high: f32) -> Tree {
    let lot = Lot {
        i: 0,
        at: (0., 0.),
        half: (116., high),
        c: marks(&[AgentStatus::Idle; 6], 0, 1),
    };
    Tree::at(t, 0., &lot)
}

#[test]
fn lanterns_share_the_crown_without_covering_each_others_marks() {
    for high in [120., 242.] {
        let still = tree(0., high);
        for n in [2, 13, 40] {
            let hung: Vec<(V3, f32)> = (0..n).map(|j| still.hung(j, n)).collect();
            for (j, (a, r)) in hung.iter().enumerate() {
                for (b, _) in &hung[j + 1..] {
                    let apart = (a[0] - b[0]).hypot(a[1] - b[1]);
                    assert!(apart > 1.25 * r, "{n} at {high}: {apart} for {r}");
                }
            }
        }
    }
}

#[test]
fn the_gust_reaches_the_near_side_first_and_is_spent_when_the_loop_closes() {
    let peak = |x: f32| {
        (0..240)
            .max_by(|&a, &b| {
                let push = |f: i32| tree(f as f32 / 240., 242.).wind(x).0;
                push(a).total_cmp(&push(b))
            })
            .unwrap_or_default()
    };
    assert!(peak(-80.) + 20 < peak(80.));
    for x in [-80., 0., 80.] {
        for t in [0., 0.999] {
            let (push, swing) = tree(t, 242.).wind(x);
            assert!(push.abs() < 0.01 && swing.abs() < 0.03, "{x} at {t}");
        }
    }
}

#[test]
fn the_roots_and_the_foot_of_the_trunk_do_not_blow_about() {
    let still = tree(0., 242.);
    let foot = still.trunk(0.);
    for f in 0..24 {
        let now = tree(f as f32 / 24., 242.);
        let turned = now.root.place(foot);
        let blown = now.blown(foot);
        assert!((turned[0] - blown[0]).abs() < 0.01);
    }
}
