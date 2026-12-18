// ABOUTME: Check a pane that resumed at its oldest row says the history is gone.
// ABOUTME: Keep that note behind what a pane says of a lost or ended program.
use super::*;

#[gpui::test]
fn a_pane_that_lost_its_history_says_so(cx: &mut TestAppContext) {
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
            pane.screen.history_expired = true;
            assert_eq!(
                pane.status(),
                Some(crate::i18n::fl!("core-terminals-history-expired"))
            );
            // A program that ended says that instead: its last screen is what
            // the pane shows, so where it sat in history no longer reads.
            pane.screen.ended = Some(spaceport_backend::Exit { code: None });
            assert_eq!(
                pane.status(),
                Some(crate::i18n::fl!("core-terminals-ended"))
            );
            // Nothing left to say once the worker's own scroll clears it.
            pane.screen.ended = None;
            pane.screen.history_expired = false;
            assert_eq!(pane.status(), None);
        });
    })
    .unwrap();
}
