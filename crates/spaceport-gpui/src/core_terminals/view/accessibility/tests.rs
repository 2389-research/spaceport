use super::*;
use crate::{
    core_terminals::selection::{Cell, Selection},
    terminal::HIDDEN,
};
use gpui::accesskit::Node;
use spaceport_backend::CursorState;
use spaceport_client::protocol::CellData;

const CELL: (f32, f32) = (10., 20.);

fn cell(symbol: &str) -> CellData {
    CellData {
        symbol: symbol.into(),
        fg: 0,
        bg: 0,
        modifier: 0,
        skip: false,
        hyperlink: None,
    }
}

/// A frame whose rows are `rows`, one cell per character, padded with blanks
/// to the longest of them.
fn frame(rows: &[&str]) -> FrameData {
    let width = rows
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or_default();
    let cells = rows
        .iter()
        .flat_map(|row| {
            let mut symbols: Vec<String> = row.chars().map(String::from).collect();
            symbols.resize(width, " ".into());
            symbols
        })
        .map(|symbol| cell(&symbol))
        .collect();
    FrameData {
        cells,
        width: width as u16,
        height: rows.len() as u16,
        cursor: None,
        hyperlinks: Vec::new(),
        graphics: Vec::new(),
    }
}

fn read(frame: &FrameData, selection: Option<&Selection>, rows: u16) -> Transcript {
    Transcript::read(frame, selection, rows, CELL, (0., 0.), true).unwrap()
}

/// The transcript's text runs, in device pixels at `scale`.
fn nodes(transcript: &Transcript, scale: f32) -> Vec<Node> {
    runs(
        &transcript.lines,
        transcript.origin,
        transcript.width,
        transcript.cell,
        scale,
    )
    .collect()
}

/// The text of every run, joined as a reader joins them.
fn text(transcript: &Transcript) -> String {
    nodes(transcript, 1.)
        .iter()
        .map(|node| node.value().unwrap().to_owned())
        .collect()
}

/// The selected text, as a reader resolves the selection's two ends.
fn selected(transcript: &Transcript) -> String {
    let (start, end) = transcript.selection.unwrap();
    let nodes = nodes(transcript, 1.);
    let offset = |caret: Caret| {
        let before: usize = nodes[..caret.line]
            .iter()
            .map(|node| node.value().unwrap().len())
            .sum();
        let within: usize = nodes[caret.line].character_lengths()[..caret.character]
            .iter()
            .copied()
            .map(usize::from)
            .sum();
        before + within
    };
    let all: String = nodes.iter().map(|node| node.value().unwrap()).collect();
    all[offset(start)..offset(end)].to_owned()
}

/// The caret the transcript reports, as the ends a listener resolves: an empty
/// selection is the insertion point.
fn caret(transcript: &Transcript) -> Option<(u64, usize)> {
    let ends = transcript
        .selection
        .or(transcript.caret.map(|caret| (caret, caret)))?;
    let ids: Vec<NodeId> = (0..transcript.lines.len())
        .map(|line| NodeId(line as u64))
        .collect();
    let ends = text_selection(&ids, Some(ends))?;
    assert_eq!(ends.anchor, ends.focus, "a caret selects nothing");
    Some((ends.anchor.node.0, ends.anchor.character_index))
}

/// Puts the terminal's cursor at column `x`, row `y` of `frame`.
fn put_cursor(frame: &mut FrameData, x: u16, y: u16, visible: bool) {
    frame.cursor = Some(CursorState {
        x,
        y,
        visible,
        shape: 0,
    });
}

/// What a pane shows reads as a copy of it does: a row's padding the user
/// never typed is left out, and rows are joined the way a copy joins them.
#[test]
fn a_pane_reads_its_rows_without_trailing_padding() {
    let grid = frame(&["ab   ", "  cd "]);
    let transcript = read(&grid, None, 2);
    assert_eq!(text(&transcript), "ab\n  cd");
    assert_eq!(transcript.selection, None);
}

/// Only the rows that fit the pane are exposed; a pane read whole shows every
/// row its frame holds.
#[test]
fn rows_the_pane_cannot_show_are_not_exposed() {
    let grid = frame(&["one", "two", "three"]);
    assert_eq!(text(&read(&grid, None, 2)), "one\ntwo");
    assert_eq!(text(&read(&grid, None, 9)), "one\ntwo\nthree");
}

/// A pane that draws no selection still reports where typing goes: the
/// terminal's cursor, read as a caret between two characters of its row.
#[test]
fn without_a_selection_the_cursor_is_the_caret() {
    let mut grid = frame(&["ab", "cd"]);
    put_cursor(&mut grid, 1, 1, true);
    let transcript = read(&grid, None, 2);
    assert_eq!(transcript.selection, None);
    assert_eq!(
        transcript.caret,
        Some(Caret {
            line: 1,
            character: 1
        })
    );
    // Node `1` is the second exposed row, one character into it.
    assert_eq!(caret(&transcript), Some((1, 1)));
}

/// A cursor in the pane's trailing padding reads at the end of the text it
/// follows, which is where the next character typed lands.
#[test]
fn a_cursor_past_the_text_is_the_caret_after_it() {
    let mut grid = frame(&["ab  "]);
    put_cursor(&mut grid, 4, 0, true);
    let transcript = read(&grid, None, 1);
    assert_eq!(text(&transcript), "ab");
    assert_eq!(
        transcript.caret,
        Some(Caret {
            line: 0,
            character: 2
        })
    );
}

/// A cursor the program hid, a row the pane does not show, and a pane that
/// paints no cursor are all no caret.
#[test]
fn a_hidden_cursor_or_a_hidden_pane_is_no_caret() {
    let mut grid = frame(&["ab"]);
    put_cursor(&mut grid, 0, 0, false);
    assert_eq!(read(&grid, None, 1).caret, None, "a hidden cursor");

    let mut grid = frame(&["ab", "cd"]);
    put_cursor(&mut grid, 0, 1, true);
    assert_eq!(read(&grid, None, 1).caret, None, "a row no run covers");

    let mut grid = frame(&["ab"]);
    put_cursor(&mut grid, 0, 0, true);
    let veiled = Transcript::read(&grid, None, 1, CELL, (0., 0.), false).unwrap();
    assert_eq!(veiled.caret, None, "a pane that paints no cursor");
}

/// A selection is what a listener reads while one is drawn: the caret would
/// hide the part of it that was chosen.
#[test]
fn a_selection_is_read_instead_of_the_caret() {
    let mut grid = frame(&["abcd"]);
    put_cursor(&mut grid, 1, 0, true);
    let mut selection = Selection::at(Cell { row: 0, column: 1 });
    selection.extend(Cell { row: 0, column: 3 });
    let transcript = read(&grid, Some(&selection), 1);
    assert_eq!(transcript.caret, None);
    assert_eq!(selected(&transcript), "bcd");
    assert_eq!(selected(&transcript), selection.text(&grid));
}

/// A press that chose no cell exposes the pane unselected.
#[test]
fn a_press_that_chose_no_cell_is_no_selection() {
    let grid = frame(&["abcd"]);
    let press = Selection::at(Cell { row: 0, column: 2 });
    assert_eq!(read(&grid, Some(&press), 1).selection, None);
}

#[test]
fn wide_concealed_and_overlong_cells_read_as_a_copy_does() {
    let mut grid = frame(&["xxxxx"]);
    let cells = &mut grid.cells;
    cells[0] = cell("界");
    cells[1] = CellData {
        skip: true,
        ..cell(" ")
    };
    cells[2] = CellData {
        modifier: HIDDEN,
        ..cell("s")
    };
    cells[3] = cell(&"e\u{301}".repeat(200));
    cells[4] = cell("");
    let transcript = read(&grid, None, 1);
    let run = nodes(&transcript, 1.).remove(0);
    assert_eq!(run.value(), Some("界 \u{fffd}"));
    assert_eq!(run.character_lengths(), [3, 1, 3]);
    assert_eq!(run.character_positions(), Some(&[0., 20., 30.][..]));
    assert_eq!(run.character_widths(), Some(&[20., 10., 20.][..]));
}

/// Each row is placed on the cells it paints: one cell down the pane per row,
/// from where the pane's first cell is.
#[test]
fn runs_are_placed_on_the_cells_in_device_pixels() {
    let grid = frame(&["ab", "c"]);
    let transcript = Transcript::read(&grid, None, 2, CELL, (100., 40.), true).unwrap();
    let runs = nodes(&transcript, 2.);
    let bounds = runs[1].bounds().unwrap();
    assert_eq!((bounds.x0, bounds.y0), (200., 120.));
    assert_eq!((bounds.x1, bounds.y1), (240., 160.));
    // The first row's break sits after its text and paints nothing.
    assert_eq!(runs[0].value(), Some("ab\n"));
    assert_eq!(runs[0].character_positions(), Some(&[0., 20., 40.][..]));
    assert_eq!(runs[0].character_widths(), Some(&[20., 20., 0.][..]));
}
