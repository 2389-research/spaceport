use super::*;
use crate::sidebar::layout_tests::{fixture_window, layout_host};

#[gpui::test]
fn new_window_prefers_named_selection_then_explicit_socket_then_frontmost_selection(
    cx: &mut gpui::TestAppContext,
) {
    cx.add_window(fixture_window);
    cx.add_window(fixture_window);
    cx.update(|cx| {
        let windows = main_windows(cx);
        let front = ConnectTarget::Socket("/unused-front.sock".into());
        let other = ConnectTarget::Socket("/unused-other.sock".into());
        for (window, target) in windows.iter().zip([front.clone(), other.clone()]) {
            window
                .update(cx, |view, _, _| {
                    view.endpoints.push(layout_host("second", "Second", target));
                    view.selected_endpoint = 1;
                })
                .unwrap();
        }
        let socket = Caller {
            daemon_socket: Some("/unused-explicit.sock".into()),
            ..Caller::default()
        };
        let named = Caller {
            window: Some(windows[1].window_id().as_u64()),
            ..socket.clone()
        };
        assert_eq!(
            new_window_target(&named, cx).unwrap(),
            WindowLaunch::Legacy(other)
        );
        assert_eq!(
            new_window_target(&Caller::default(), cx).unwrap(),
            WindowLaunch::Legacy(front)
        );
        assert_eq!(
            new_window_target(&socket, cx).unwrap(),
            WindowLaunch::Legacy(ConnectTarget::Socket("/unused-explicit.sock".into()))
        );
    });
}
