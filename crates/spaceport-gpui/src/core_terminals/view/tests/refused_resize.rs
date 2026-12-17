// ABOUTME: Check a pane keeps its screen when its host turns a resize down.
// ABOUTME: Say what the host refused in the pane's own status line.
use super::*;
use spaceport_backend::Refusal;

#[gpui::test]
fn a_refused_resize_says_so_and_keeps_the_screen(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, _, cx| {
        let (link, _queue) = Link::test_queue(4);
        let pane = cx.new(|cx| {
            CoreTerminalView::new(
                TerminalId::new("term").unwrap(),
                link,
                view.core_look(),
                view.painter.clone(),
                false,
                cx,
            )
        });
        pane.update(cx, |pane, _| {
            assert_eq!(pane.status(), None);
            pane.screen.refused = Some(Refusal::Unsupported);
            assert!(
                pane.live_screen().is_some(),
                "a refusal is not a lost terminal"
            );
            assert_eq!(
                pane.status(),
                Some(crate::i18n::fl!("core-terminals-resize-unsupported"))
            );
            pane.screen.refused = Some(Refusal::Denied);
            assert_eq!(
                pane.status(),
                Some(crate::i18n::fl!("core-terminals-resize-denied"))
            );
            // A size the host takes leaves nothing to say.
            pane.screen.refused = None;
            assert_eq!(pane.status(), None);
        });
    })
    .unwrap();
}
