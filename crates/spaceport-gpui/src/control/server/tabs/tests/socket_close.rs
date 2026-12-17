// ABOUTME: Checks that a control-socket close closes a driving Core tab at once.
// ABOUTME: Checks that the command's own reply, not a dialog, is its confirmation.
use super::*;
use spaceport_backend::TerminalId;
use spaceport_panes::Panes;

#[gpui::test]
fn a_socket_close_closes_a_driving_core_tab_without_asking(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| crate::core_feature::install(true, cx));
    let (view, cx) = window(cx);
    let panes = Panes::single(TerminalId::new("t1").unwrap());
    let tab = open(
        &view,
        cx,
        "w0",
        Some(Location::CoreTerminal {
            panes,
            observe: false,
            name: None,
        }),
    );
    cx.cx.update(|cx| {
        assert!(matches!(
            close(&Caller::default(), tab.into(), cx),
            Response::Done { .. }
        ));
        assert!(
            cx.global::<Store>().get(tab).is_none(),
            "the command that names the tab is its confirmation"
        );
        assert!(
            view.read(cx).menu.page.is_none(),
            "so a scripted close asks nothing of the window"
        );
    });
}
