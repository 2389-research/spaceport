// ABOUTME: Checks the agent evidence returned by the running window's control socket.
// ABOUTME: Exercises private labels, the selected host and the sidebar's section order.
use super::*;

#[gpui::test]
fn agent_diagnostics_explain_done_and_first_seen_idle_without_labels(cx: &mut TestAppContext) {
    let view = showing(cx, vec![hosting("private-host", snapshot("old", &[], &[]))]);
    cx.update(|cx| {
        view.update(cx, |view, _| {
            view.agent_sort = crate::preferences::AgentSort::Priority;
            let mut snap = snapshot(
                "private-boot",
                &[],
                &[
                    ("private-one", "private-name", AgentStatus::Working),
                    ("private-two", "private-title", AgentStatus::Idle),
                ],
            );
            view.live
                .idle_tracker
                .observe(&snap, spaceport_client::agent_idle::now_ms());
            snap.revision += 1;
            snap.agents[0].agent_status = AgentStatus::Done;
            snap.agents[0].state_change_seq = 2;
            snap.agents[0].tokens.push((
                "spaceport_osc7501".into(),
                r#"["working",null,null,42,"idle"]"#.into(),
            ));
            snap.agents[1].tokens.push((
                "spaceport_osc7501".into(),
                r#"{"state":"working","observed_ms":42,"msg":"private-secret"}"#.into(),
            ));
            view.live.apply(
                spaceport_client::ClientEvent::Snapshot(std::sync::Arc::new(snap)),
                crate::state::describe,
                crate::state::localize,
            );
        })
    });
    let mut read = |offset, status| {
        let response = observed(
            cx,
            Caller::default(),
            ObserveOp::Agents {
                offset,
                limit: 1,
                status,
            },
        );
        assert!(
            !serde_json::to_string(&response)
                .unwrap()
                .contains("private-")
        );
        let Response::Observe {
            reply:
                Reply::Agents {
                    agents,
                    total,
                    next,
                },
        } = response
        else {
            panic!("{response:?}");
        };
        (agents, total, next)
    };
    let (first, total, next) = read(0, None);
    assert_eq!((total, next), (2, Some(1)));
    assert_eq!(first.len(), 1);
    let done = &first[0];
    assert_eq!(done.section, "agents-done");
    assert_eq!(done.status, AgentStatus::Done);
    let evidence = serde_json::to_value(done).unwrap();
    assert_eq!(evidence["osc7501"]["state"], "working");
    assert_eq!(evidence["osc7501"]["previous"], "idle");
    assert_eq!(done.sequence, 2);
    assert_eq!(
        done.change.unwrap().previous.unwrap().status,
        AgentStatus::Working
    );
    let (second, _, next) = read(1, None);
    assert_eq!(next, None);
    assert_eq!(second[0].section, "agents-recent");
    assert!(serde_json::to_value(&second[0]).unwrap()["osc7501"].is_null());
    assert!(!second[0].idle.unwrap().onset_observed);
    let (filtered, total, _) = read(0, Some(AgentStatus::Idle));
    assert_eq!(total, 1);
    assert_eq!(filtered[0].target, second[0].target);
    assert_ne!(filtered[0].target, done.target);
    let session = shown(observed(
        cx,
        Caller::default(),
        ObserveOp::Show {
            target: done.target.clone(),
        },
    ));
    assert_eq!(session.status, Some(done.status));
    assert_eq!(session.revision, done.revision);
}
