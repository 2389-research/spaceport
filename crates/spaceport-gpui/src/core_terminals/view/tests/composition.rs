//! Text an input method is composing in a core terminal view: drawn at the
//! cursor until it is committed, whether or not the program shows its cursor.

use super::*;
use crate::core_terminals::worker::Queue;
use gpui::{
    Context, Entity, EntityInputHandler as _, IntoElement, ParentElement as _, Render, Styled as _,
    VisualTestContext, Window, div, point, px,
};
use spaceport_backend::{CursorState, FrameData};
use spaceport_client::protocol::CellData;
use std::sync::Arc;

const DRAWN: &str = "terminal-composition";

/// The one pane a window draws.
struct Fixture {
    _window: Entity<crate::SpaceportWindow>,
    pane: Entity<CoreTerminalView>,
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.pane.clone())
    }
}

fn cell() -> CellData {
    CellData {
        symbol: " ".into(),
        fg: 0,
        bg: 0,
        modifier: 0,
        skip: false,
        hyperlink: None,
    }
}

/// A window drawing one pane whose program left its cursor at column 4 of the
/// second row, shown or hidden.
fn at_cursor(
    cx: &mut TestAppContext,
    visible: bool,
) -> (Entity<CoreTerminalView>, Queue, &mut VisualTestContext) {
    let (link, queue) = Link::test_queue(4);
    let (fixture, cx) = cx.add_window_view(move |window, cx| {
        let window_view = cx.new(|cx| crate::sidebar::layout_tests::fixture_window(window, cx));
        let look = window_view.read(cx).core_look();
        let painter = window_view.read(cx).painter.clone();
        let pane = cx.new(|cx| {
            CoreTerminalView::new(
                TerminalId::new("term").unwrap(),
                link,
                look,
                painter,
                false,
                cx,
            )
        });
        Fixture {
            _window: window_view,
            pane,
        }
    });
    let pane = fixture.read_with(cx, |fixture, _| fixture.pane.clone());
    let frame = FrameData {
        cells: vec![cell(); 10 * 3],
        width: 10,
        height: 3,
        cursor: Some(CursorState {
            x: 4,
            y: 1,
            visible,
            shape: 0,
        }),
        hyperlinks: Vec::new(),
        graphics: Vec::new(),
    };
    pane.update(cx, |pane, _| pane.screen.frame = Some(Arc::new(frame)));
    draw(cx);
    (pane, queue, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn compose(pane: &Entity<CoreTerminalView>, cx: &mut VisualTestContext, text: &str) {
    cx.update(|window, cx| {
        pane.update(cx, |pane, cx| {
            pane.replace_and_mark_text_in_range(None, text, None, window, cx)
        })
    });
    draw(cx);
}

#[gpui::test]
fn composing_text_is_drawn_until_it_is_committed(cx: &mut TestAppContext) {
    let (pane, _queue, cx) = at_cursor(cx, true);
    assert!(cx.debug_bounds(DRAWN).is_none());
    compose(&pane, cx, "にほん");
    assert!(cx.debug_bounds(DRAWN).is_some());
    cx.update(|window, cx| {
        pane.update(cx, |pane, cx| {
            pane.replace_text_in_range(None, "日本", window, cx)
        })
    });
    draw(cx);
    assert!(cx.debug_bounds(DRAWN).is_none());
}

#[gpui::test]
fn canceling_a_composition_removes_it(cx: &mut TestAppContext) {
    let (pane, _queue, cx) = at_cursor(cx, true);
    compose(&pane, cx, "に");
    assert!(cx.debug_bounds(DRAWN).is_some());
    compose(&pane, cx, "");
    assert!(cx.debug_bounds(DRAWN).is_none());
}

/// Provisional input stays local: nothing goes to the terminal until the
/// input method commits it.
#[gpui::test]
fn a_composition_reaches_the_terminal_only_on_commit(cx: &mut TestAppContext) {
    let (pane, queue, cx) = at_cursor(cx, true);
    // The first draw sized the pane; whatever it queued is not the
    // composition's.
    let _ = queue.try_iter().count();
    compose(&pane, cx, "に");
    assert!(
        queue.try_recv().is_err(),
        "nothing was sent while composing"
    );
    cx.update(|window, cx| {
        pane.update(cx, |pane, cx| {
            pane.replace_text_in_range(None, "日本", window, cx)
        })
    });
    draw(cx);
    assert_eq!(
        queue.try_recv().unwrap(),
        Command::Input(ClientPaneInputEvent::TextCommit("日本".into()))
    );
}

/// Full-screen programs hide the terminal's cursor and draw their own, but
/// leave the hidden one where text goes in.
#[gpui::test]
fn a_hidden_cursor_still_places_the_composition(cx: &mut TestAppContext) {
    let (pane, _queue, cx) = at_cursor(cx, false);
    compose(&pane, cx, "に");
    assert!(cx.debug_bounds(DRAWN).is_some());
    pane.read_with(cx, |pane, _| {
        let bounds = pane.bounds().unwrap();
        let look = pane.look.clone();
        assert_eq!(
            pane.composition_cursor().unwrap().origin,
            bounds.origin + point(px(4. * look.cell_width), px(look.cell_height))
        );
    });
}

/// The candidate window opens under the clause being converted, not always
/// at the cursor.
#[gpui::test]
fn the_candidate_window_follows_the_converted_clause(cx: &mut TestAppContext) {
    let (pane, _queue, cx) = at_cursor(cx, true);
    // Romaji: the headless text system gives CJK glyphs next to no advance.
    compose(&pane, cx, "kan");
    cx.update(|window, cx| {
        pane.update(cx, |pane, cx| {
            let cursor = pane.composition_cursor().unwrap();
            let mut at = |range| {
                pane.bounds_for_range(range, cursor, window, cx)
                    .unwrap()
                    .origin
            };
            assert_eq!(at(0..1), cursor.origin);
            assert!(at(1..2).x > cursor.origin.x);
        })
    });
}
