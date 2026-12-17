#![allow(clippy::unwrap_used)]
use super::*;
use crate::control::protocol::ErrorCode;
use crate::control::server::instance;

mod closed_tab;
mod online_target;

/// A caller in workspace `workspace` of the fixture window's daemon.
fn caller(workspace: Option<&str>) -> Caller {
    Caller {
        workspace_id: workspace.map(str::to_owned),
        ..Caller::default()
    }
}

/// The layout fixture in a window, with w0 focused as a daemon reports it.
fn window(
    cx: &mut gpui::TestAppContext,
) -> (
    gpui::Entity<crate::SpaceportWindow>,
    &mut gpui::VisualTestContext,
) {
    cx.add_window_view(|window, cx| {
        let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
        if let Some(snapshot) = &view.live.snapshot {
            let mut snapshot = (**snapshot).clone();
            snapshot.focused_workspace_id = Some("w0".into());
            view.live.snapshot = Some(std::sync::Arc::new(snapshot));
        }
        view
    })
}

fn error_code(response: &Response) -> Option<ErrorCode> {
    match response {
        Response::Error { code, .. } => Some(*code),
        _ => None,
    }
}

#[test]
fn readers_get_what_came_after_their_sequence_number() {
    let mut log = Log::default();
    log.push(EventKind::TabOpened, "1", Some("w_1".into()));
    log.push(EventKind::Note, "w_1:p1", None);
    log.push(EventKind::TabClosed, "1", Some("w_1".into()));
    let all = log.after(0, &[]);
    assert_eq!(
        all.iter().map(|event| event.seq).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert_eq!(log.after(2, &[]).len(), 1);
    let tabs = log.after(0, &[EventKind::TabOpened, EventKind::TabClosed]);
    assert_eq!(
        tabs.iter().map(|event| event.seq).collect::<Vec<_>>(),
        [1, 3]
    );
    assert!(log.after(3, &[]).is_empty());
}

#[test]
fn the_log_is_bounded_and_keeps_counting() {
    let mut log = Log::default();
    for index in 0..KEEP + 10 {
        log.push(EventKind::Note, index.to_string(), None);
    }
    assert_eq!(log.events.len(), KEEP);
    assert_eq!(log.seq, (KEEP + 10) as u64);
    // The oldest are gone; a reader that fell behind gets what is left.
    assert_eq!(log.after(0, &[]).first().unwrap().seq, 11);
    assert_eq!(log.after(0, &[]).len(), BATCH);
}

#[test]
fn changes_between_ticks_become_events() {
    let mut log = Log::default();
    let before = Seen {
        windows: vec![1],
        tabs: [(5, "w_1".to_owned())].into(),
        hosts: [((1, "local".to_owned()), "online".to_owned())].into(),
        ..Seen::default()
    };
    let now = Seen {
        windows: vec![1, 2],
        active: Some(2),
        tabs: [(6, "w_2".to_owned())].into(),
        notes: 3,
        hosts: [((1, "local".to_owned()), "reconnecting".to_owned())].into(),
    };
    compare(&mut log, &before, &now);
    let kinds: Vec<_> = log
        .after(0, &[])
        .into_iter()
        .map(|event| (event.kind, event.subject))
        .collect();
    assert_eq!(
        kinds,
        [
            (EventKind::WindowOpened, "2".to_owned()),
            (EventKind::WindowFocused, "2".to_owned()),
            (EventKind::TabOpened, "6".to_owned()),
            (EventKind::TabClosed, "5".to_owned()),
            (EventKind::Note, "3".to_owned()),
            (EventKind::Host, "local".to_owned()),
        ]
    );
}

#[test]
fn a_poll_from_another_app_run_gets_everything_this_run_kept() {
    // Numbers from this run continue where they left off.
    assert_eq!(start(Some(7), Some(instance()), 40), 7);
    assert_eq!(start(Some(7), None, 40), 7);
    // Another run's 900 means nothing here: start from the beginning.
    assert_eq!(start(Some(900), Some(instance() ^ 1), 40), 0);
    // No number: only what happens from now on.
    assert_eq!(start(None, None, 40), 40);
}
