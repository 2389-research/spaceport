// ABOUTME: Checks the pane's accessibility node: a Terminal role, one name for a screen reader, and no editing.
// ABOUTME: Keeps the pane's visible rows and cursor in the tree as a transcript a listener reads.
use super::*;
use gpui::{
    Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, VisualTestContext,
    Window, div,
};
use spaceport_client::protocol::CellData;
use std::sync::Arc;

/// The one pane a window draws, so the frame's tree holds the pane's own node
/// and nothing else.
struct Fixture {
    /// The window the pane's look and painter came from; this fixture draws the
    /// pane alone.
    _window: Entity<crate::SpaceportWindow>,
    pane: Entity<CoreTerminalView>,
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.pane.clone())
    }
}

/// A window drawing one pane, typing (`observe` false) or watching.
fn pane_window(
    cx: &mut TestAppContext,
    observe: bool,
) -> (
    Entity<Fixture>,
    Entity<CoreTerminalView>,
    &mut VisualTestContext,
) {
    let (fixture, cx) = cx.add_window_view(|window, cx| {
        let window_view = cx.new(|cx| crate::sidebar::layout_tests::fixture_window(window, cx));
        let (link, _queue) = Link::test_queue(4);
        let look = window_view.read(cx).core_look();
        let painter = window_view.read(cx).painter.clone();
        let pane = cx.new(|cx| {
            CoreTerminalView::new(
                TerminalId::new("term").unwrap(),
                link,
                look,
                painter,
                observe,
                cx,
            )
        });
        Fixture {
            _window: window_view,
            pane,
        }
    });
    let pane = fixture.read_with(cx, |fixture, _| fixture.pane.clone());
    (fixture, pane, cx)
}

/// The last frame's accessibility tree, drawn with accessibility on.
fn a11y_tree(cx: &mut VisualTestContext) -> String {
    cx.update(|window, cx| {
        crate::sidebar::layout_tests::full_draw(window, cx).clear(cx);
    });
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"))
}

/// One node of `tree`, from its `accesskit_id` to the next node's.
fn nodes(tree: &str) -> impl Iterator<Item = &str> {
    tree.split("\"accesskit_id\": \"").skip(1)
}

/// The one node a listener hears as `label`; two are two announcements of it.
fn announced<'a>(tree: &'a str, label: &str) -> &'a str {
    let label = format!("\"label\": \"{label}\"");
    let found = nodes(tree)
        .filter(|node| node.contains(&label))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{label} is announced {} times", found.len());
    found[0]
}

/// The one node a listener reads as `text`, which a row carries as its value.
fn read_as<'a>(tree: &'a str, text: &str) -> &'a str {
    let value = format!("\"value\": \"{text}\"");
    let found = nodes(tree)
        .filter(|node| node.contains(&value))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{value} is read {} times", found.len());
    found[0]
}

/// The actions the tree offers on one node.
fn actions(node: &str) -> Vec<&str> {
    let Some(list) = node
        .split("\"on_action\": [")
        .nth(1)
        .and_then(|rest| rest.split(']').next())
    else {
        return Vec::new();
    };
    list.split('"').skip(1).step_by(2).collect()
}

/// Text the panes below put in their frames.
const OUTPUT: &str = "quiet-output-marker";

/// Gives `pane` a frame with one row of `OUTPUT`, as a shell's echo would.
fn show_output(pane: &Entity<CoreTerminalView>, cx: &mut VisualTestContext) {
    let cells = OUTPUT
        .chars()
        .map(|symbol| CellData {
            symbol: symbol.to_string(),
            fg: 0,
            bg: 0,
            modifier: 0,
            skip: false,
            hyperlink: None,
        })
        .collect();
    let frame = spaceport_backend::FrameData {
        cells,
        width: u16::try_from(OUTPUT.len()).unwrap(),
        height: 1,
        cursor: None,
        hyperlinks: Vec::new(),
        graphics: Vec::new(),
    };
    pane.update(cx, |pane, _| pane.screen.frame = Some(Arc::new(frame)));
}

/// A pane offers focus and nothing that edits: its role is the Terminal the
/// window's own pane uses, without the insertion action that makes a value
/// settable. What it shows reads as its rows, under that node.
#[gpui::test]
fn a_pane_is_one_named_terminal_that_offers_no_editing(cx: &mut TestAppContext) {
    assert_terminal_accessibility(cx, false);
}

fn assert_terminal_accessibility(cx: &mut TestAppContext, observe: bool) {
    let (_fixture, pane, cx) = pane_window(cx, observe);
    show_output(&pane, cx);
    cx.simulate_accessibility_activation();
    let tree = a11y_tree(cx);

    let terminal = announced(&tree, "Terminal");
    assert!(
        terminal.contains("\"role\": \"Terminal\""),
        "the pane is a terminal: {terminal}"
    );
    let actions = actions(terminal);
    assert!(
        actions.contains(&"Focus"),
        "the pane takes focus: {terminal}"
    );
    for editing in [
        "SetValue",
        "SetTextSelection",
        "SetSelection",
        "ReplaceSelectedText",
    ] {
        assert!(
            !actions.contains(&editing),
            "{editing} would let a listener edit a terminal it cannot write: {terminal}"
        );
    }
    let row = read_as(&tree, OUTPUT);
    assert!(
        row.contains("\"role\": \"TextRun\""),
        "the pane's row is a text run: {row}"
    );
    assert!(
        terminal.contains("\"children\": ["),
        "the pane owns the rows read under it: {terminal}"
    );
}

/// A mirror watches a terminal another view types into, so its node is the same
/// named Terminal with no insertion action either.
#[gpui::test]
fn a_watching_pane_reads_the_same_and_offers_no_editing(cx: &mut TestAppContext) {
    assert_terminal_accessibility(cx, true);
}

/// A pane nobody is reading builds no transcript, even with rows to show: a
/// listener is what makes the rows, and activating accessibility brings them.
#[gpui::test]
fn a_pane_reads_nothing_for_a_client_that_is_not_listening(cx: &mut TestAppContext) {
    let (_fixture, pane, cx) = pane_window(cx, false);
    show_output(&pane, cx);
    // Laid out, so the pane has bounds to read its rows from.
    cx.update(|window, cx| {
        crate::sidebar::layout_tests::full_draw(window, cx).clear(cx);
    });
    let unread = transcript(&pane, cx);
    assert!(unread.is_none(), "no client is listening");

    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        crate::sidebar::layout_tests::full_draw(window, cx).clear(cx);
    });
    assert!(
        transcript(&pane, cx).is_some(),
        "a listening client reads the rows"
    );
}

/// What the pane lends a listener, as the window's last frame left it.
fn transcript(
    pane: &Entity<CoreTerminalView>,
    cx: &mut VisualTestContext,
) -> Option<super::super::accessibility::Transcript> {
    cx.update(|window, cx| pane.read(cx).accessible_transcript(window))
}
