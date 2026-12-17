//! The text a Core pane shows a screen reader: the rows it paints as AccessKit
//! text runs, and the cursor or the selection on them.
//!
//! A Core pane paints its cells, which assistive technology never sees, so a
//! listener reads the rows a copy reads, through the window terminal's own cell
//! reading: concealed cells as blanks, a wide grapheme once, and no trailing
//! padding. Only the rows that fit the pane are exposed. Without a selection
//! the pane reports the terminal's cursor as its caret, so a listener knows
//! where typing goes. The rows are built while GPUI prepaints, and only while
//! an assistive client has activated accessibility.

use crate::{
    core_terminals::selection::Selection,
    terminal::accessibility::{Caret, Line, runs, text_selection},
};
use gpui::{A11ySubtreeBuilder, accesskit::NodeId};
use spaceport_backend::FrameData;

/// The exposed rows of one pane, and the part of them selected, or where the
/// terminal's cursor sits when nothing is.
#[derive(Debug)]
pub(crate) struct Transcript {
    lines: Vec<Line>,
    selection: Option<(Caret, Caret)>,
    /// Where the terminal draws its cursor, read as the caret so a listener
    /// knows where typing goes. Unset while a selection is read in its place.
    caret: Option<Caret>,
    /// Where the pane's first cell is painted, in logical pixels, and the
    /// width of its rows.
    origin: (f32, f32),
    width: f32,
    /// The size of a cell, in logical pixels.
    cell: (f32, f32),
}

impl Transcript {
    /// Reads the `rows` of `frame` that fit the pane. `cell` is the size of a
    /// cell and `origin` where the first one is painted, both in logical
    /// pixels. `shows_cursor` is whether the pane paints its cursor: a veiled
    /// pane of a split hides it.
    pub(crate) fn read(
        frame: &FrameData,
        selection: Option<&Selection>,
        rows: u16,
        cell: (f32, f32),
        origin: (f32, f32),
        shows_cursor: bool,
    ) -> Option<Self> {
        let height = rows.min(frame.height);
        let lines = (0..height)
            .map(|row| Line::read(frame, row, 0..frame.width))
            .collect::<Option<Vec<_>>>()?;
        let selected = selection
            .map(|selection| selection.rows(frame.width))
            .filter(|rows| !rows.is_empty());
        let selection = selected.and_then(|rows| {
            let (first, first_columns) = rows.first()?;
            let (last, last_columns) = rows.last()?;
            let caret = |row: u16, column: u16| {
                let line = lines.iter().position(|line| line.row == row)?;
                Some(Caret {
                    line,
                    character: lines[line].character(column),
                })
            };
            Some((
                caret(*first, first_columns.start)?,
                caret(*last, last_columns.end)?,
            ))
        });
        let caret = selection
            .is_none()
            .then(|| cursor_caret(frame, height, &lines, shows_cursor))
            .flatten();
        Some(Self {
            lines,
            selection,
            caret,
            origin,
            width: f32::from(frame.width) * cell.0,
            cell,
        })
    }

    /// Adds the rows as text runs under the pane's node, and the selection or
    /// the caret to that node. `scale` is the window's scale factor: AccessKit
    /// bounds are in device pixels from the window's top-left corner, like the
    /// pane node's own.
    pub(crate) fn expose(&self, builder: &mut A11ySubtreeBuilder, scale: f32) {
        let ids: Vec<NodeId> = (0..self.lines.len())
            .map(|line| builder.synthetic_node_id(line))
            .collect();
        let runs = runs(&self.lines, self.origin, self.width, self.cell, scale);
        for (&id, node) in ids.iter().zip(runs) {
            builder.push_child(id, node);
        }
        let ends = self.selection.or(self.caret.map(|caret| (caret, caret)));
        if let Some(selection) = text_selection(&ids, ends) {
            builder.parent_node().set_text_selection(selection);
        }
    }
}

/// Where the terminal draws its cursor among the rows the pane shows, read as
/// the caret: a cursor the pane hides, or one on a row it does not show, is no
/// caret.
fn cursor_caret(
    frame: &FrameData,
    height: u16,
    lines: &[Line],
    shows_cursor: bool,
) -> Option<Caret> {
    if !shows_cursor {
        return None;
    }
    let cursor = frame.cursor.as_ref().filter(|cursor| cursor.visible)?;
    if cursor.y >= height {
        return None;
    }
    let line = lines.iter().position(|line| line.row == cursor.y)?;
    Some(Caret {
        line,
        character: lines[line].character(cursor.x),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
