use super::*;

/// Rows with no worktree: each is its own top-level unit.
fn plain(ids: &[&str]) -> Vec<ClientShellWorkspace> {
    ids.iter().map(|id| workspace(id, None)).collect()
}

/// `order` with the move `block` lands, as the daemon would leave it.
fn moved(order: &[ClientShellWorkspace], block: &MoveBlock) -> Vec<ClientShellWorkspace> {
    let ids = apply(order, &block.reorder(order, false));
    ids.iter()
        .map(|id| {
            order
                .iter()
                .find(|workspace| &workspace.workspace_id == id)
                .unwrap()
                .clone()
        })
        .collect()
}

fn order(list: &[ClientShellWorkspace]) -> Vec<&str> {
    list.iter().map(|w| w.workspace_id.as_str()).collect()
}

#[test]
fn one_place_up_or_down_drops_in_the_gap_beside_the_row() {
    let list = plain(&["a", "b", "c"]);
    let plan = Plan::new(&list, "b").unwrap();
    assert_eq!(plan.up(&list), request(&["b"], Some("a")));
    // One place down puts `b` last, which needs no anchor.
    assert_eq!(plan.down(&list), request(&["b"], None));
    // Either end has nowhere to go, so the row stays where it is.
    let plan = Plan::new(&list, "a").unwrap();
    assert_eq!(plan.up(&list), None);
    assert_eq!(plan.down(&list), request(&["a"], Some("c")));
    let plan = Plan::new(&list, "c").unwrap();
    assert_eq!(plan.up(&list), request(&["c"], Some("b")));
    assert_eq!(plan.down(&list), None);
}

/// Pressing up until the row reaches the top, and down until it reaches the
/// end, walks the whole list rather than stopping short of it.
#[test]
fn one_place_at_a_time_walks_the_whole_list() {
    let list = plain(&["a", "b", "c", "d"]);
    let mut up = list.clone();
    for _ in 0..list.len() {
        let Some(block) = Plan::new(&up, "d").and_then(|plan| plan.up(&up)) else {
            break;
        };
        up = moved(&up, &block);
    }
    assert_eq!(order(&up), ["d", "a", "b", "c"]);
    let mut down = list;
    for _ in 0..down.len() {
        let Some(block) = Plan::new(&down, "a").and_then(|plan| plan.down(&down)) else {
            break;
        };
        down = moved(&down, &block);
    }
    assert_eq!(order(&down), ["b", "c", "d", "a"]);
}

/// A parent carries its group one place, as a drag of the same row does.
#[test]
fn one_place_carries_a_whole_group() {
    let list = list();
    let plan = Plan::new(&list, "a").unwrap();
    assert_eq!(plan.up(&list), None);
    assert_eq!(plan.down(&list), request(&["a", "a1", "a2"], Some("c")));
}

/// A linked worktree moves among its siblings only, so the row one place
/// down is its nearest sibling, not the next row the sidebar shows.
#[test]
fn one_place_moves_a_child_among_its_siblings_only() {
    let list = list();
    let plan = Plan::new(&list, "a1").unwrap();
    assert_eq!(plan.up(&list), None);
    assert_eq!(plan.down(&list), request(&["a1"], Some("c")));
}
