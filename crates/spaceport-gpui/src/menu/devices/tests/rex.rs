// ABOUTME: Exercise both SSH runtimes in the existing Add Device dialog.
// ABOUTME: Keep target, label and Core session distinct across keyboard and mouse changes.
use super::*;
use gpui::{px, size};

#[gpui::test]
fn both_backends_share_one_form(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        crate::core_feature::install(true, cx);
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(800.), px(650.)));
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        view.open_device_setup(window, cx);
        let form = view.menu.device_setup.as_ref().unwrap();
        for (field, text) in form.fields.iter().zip(["user@lab.example", "Lab", "work"]) {
            field.update(cx, |f, cx| f.set_text_at(text, 0, cx));
        }
    });
    cx.run_until_parked();
    let button = cx.debug_bounds("device-setup-rex").unwrap();
    cx.simulate_click(button.center(), gpui::Modifiers::default());
    cx.simulate_keystrokes("tab tab");
    view.read_with(cx, |view, cx| {
        let setup = view.menu.device_setup.as_ref().unwrap();
        assert_eq!(setup.fields[0].read(cx).text(), "user@lab.example");
        assert_eq!(setup.fields[1].read(cx).text(), "Lab");
    });
    cx.update(|window, cx| {
        let form = view.read(cx).menu.device_setup.as_ref().unwrap();
        assert!(form.fields[0].read(cx).focus.is_focused(window));
    });
    cx.simulate_keystrokes("ctrl-tab tab tab");
    cx.update(|window, cx| {
        let form = view.read(cx).menu.device_setup.as_ref().unwrap();
        assert!(form.fields[2].read(cx).focus.is_focused(window));
        assert_eq!(form.fields[2].read(cx).text(), "work");
    });
}

#[gpui::test]
fn rex_only_uses_the_same_entry_and_refuses_invalid_targets(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| crate::rex_feature::install(true, cx));
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target =
            spaceport_client::ConnectTarget::Socket("/example".into());
        view.open_device_setup(window, cx);
        assert!(view.menu.device_setup.is_none());
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        view.open_device_setup(window, cx);
        assert_eq!(view.menu.page, Some(Page::AddDevice));
        let setup = view.menu.device_setup.as_ref().unwrap();
        setup.fields[0].update(cx, |f, cx| f.set_text_at("-invalid", 0, cx));
    });
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |view, _| {
        let form = view.menu.device_setup.as_ref().unwrap();
        assert!(form.error.is_some());
        assert!(matches!(form.step, Step::Form));
    });
}

#[gpui::test]
fn local_retry_keeps_the_ssh_form_but_detach_closes_it(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| crate::rex_feature::install(true, cx));
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update_in(cx, |view, window, cx| {
        // Allow the form to open. Only the fixture's missing socket may reconnect.
        let socket = std::mem::replace(
            &mut view.endpoints[0].connection.target,
            spaceport_client::ConnectTarget::Local,
        );
        view.open_device_setup(window, cx);
        view.endpoints[0].connection.target = socket;
        let field = view.menu.device_setup.as_ref().unwrap().fields[0].clone();
        field.update(cx, |f, cx| f.set_text_at("dev.example", 0, cx));
        view.endpoints[0].generation += 1;
        view.poll_endpoints(cx);
        assert_eq!(view.menu.page, Some(Page::AddDevice));
        view.reconnect(cx);
        let form = view.menu.device_setup.as_ref().unwrap();
        assert_eq!(form.fields[0].read(cx).text(), "dev.example");
        assert!(form.fields[0].read(cx).focus.is_focused(window));
        view.detach_endpoint(cx);
        assert!(view.menu.device_setup.is_none());
    });
}
