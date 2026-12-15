use super::*;
use crate::sidebar::layout_tests::layout_host;
use spaceport_client::ConnectTarget;

#[gpui::test]
fn new_window_inherits_the_selected_session_or_falls_back_to_the_first(
    cx: &mut gpui::TestAppContext,
) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, _| {
        let first = view.endpoints[0].connection.target.clone();
        let selected = ConnectTarget::Ssh {
            target: "host.invalid".into(),
            session: "build".into(),
        };
        view.endpoints
            .push(layout_host("ssh:test", "Remote", selected.clone()));
        view.selected_endpoint = 1;
        assert_eq!(view.legacy_new_window_target(), Some(selected));

        view.selected_endpoint = view.endpoints.len();
        assert_eq!(view.legacy_new_window_target(), Some(first));
        view.endpoints.clear();
        assert_eq!(view.legacy_new_window_target(), None);
    });
}
