use super::*;

/// Every drop of a lone row, top-level or child, is a `workspace.move`
/// where offered, and leaves the order the block move would have.
#[test]
fn a_lone_workspace_moves_singly_to_the_same_place() {
    let list = list();
    for pressed in ["b", "c", "a1", "a2"] {
        let plan = Plan::new(&list, pressed).unwrap();
        for slot in 0..=plan.unit_count() {
            let Some(request) = plan.request(&list, slot) else {
                continue;
            };
            let single = request.reorder(&list, true);
            let WorkspaceReorder::Move(params) = &single else {
                panic!("{pressed} to {slot} sent {single:?}");
            };
            assert_eq!(params.workspace_id, pressed);
            let block = request.reorder(&list, false);
            assert!(matches!(block, WorkspaceReorder::MoveBlock(_)));
            assert_eq!(
                apply(&list, &single),
                apply(&list, &block),
                "{pressed} {slot}"
            );
        }
    }
    // Concretely: `c` before `a` counts from `a`, and `b` last is the length.
    let plan = Plan::new(&list, "c").unwrap();
    assert_eq!(
        plan.request(&list, 0).unwrap().reorder(&list, true),
        WorkspaceReorder::Move(WorkspaceMoveParams {
            workspace_id: "c".into(),
            insert_index: 0,
        })
    );
    let plan = Plan::new(&list, "b").unwrap();
    assert_eq!(
        plan.request(&list, 3).unwrap().reorder(&list, true),
        WorkspaceReorder::Move(WorkspaceMoveParams {
            workspace_id: "b".into(),
            insert_index: 5,
        })
    );
}

#[test]
fn a_group_always_moves_as_a_block() {
    let list = list();
    let plan = Plan::new(&list, "a").unwrap();
    let request = plan.request(&list, 3).unwrap();
    assert_eq!(
        request.reorder(&list, true),
        WorkspaceReorder::MoveBlock(WorkspaceMoveBlockParams {
            workspace_ids: vec!["a".into(), "a1".into(), "a2".into()],
            before_workspace_id: None,
        })
    );
}

/// An anchor the current order no longer holds cannot become an index,
/// so the daemon resolves it by name instead.
#[test]
fn an_anchor_missing_from_the_order_falls_back_to_the_block_move() {
    let list = list();
    let request = Plan::new(&list, "c").unwrap().request(&list, 0).unwrap();
    let mut stale = list.clone();
    stale.retain(|w| w.workspace_id != "a");
    assert!(matches!(
        request.reorder(&stale, true),
        WorkspaceReorder::MoveBlock(_)
    ));
}
