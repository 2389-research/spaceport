// ABOUTME: Reads a terminal link's own text around a cell and compares it to its address.
// ABOUTME: The rule that decides whether that text breaks its promise is shared in `crate::disguise`.
use super::{
    super::selection::{continuations, shown},
    RowTarget, frame_link,
    wrap::MAX_WRAPPED_ROWS,
};
use crate::{
    browser::WebUrl,
    disguise::{DisguisedLink, Row},
};
use spaceport_client::protocol::FrameData;
use std::ops::Range;

/// The explicit link at cell (`column`, `row`) of the pane or popup that
/// covers `columns` and `rows`, when its text breaks a promise.
pub(super) fn disguise_in(
    frame: &FrameData,
    column: u16,
    row: u16,
    columns: Range<u16>,
    rows: Range<u16>,
) -> Option<DisguisedLink> {
    let link = frame_link(frame, column, row, columns.clone(), rows.clone())?;
    let RowTarget::Web(url) = link.target else {
        return None;
    };
    let url = WebUrl::try_from(url).ok()?;
    let area = LinkArea::new(frame, column, row, columns, rows)?;
    let start = usize::from(link.columns.start - area.columns.start);
    let piece = area.piece(row, start)?;
    let text = area.text(row, &piece);
    DisguisedLink::from_rows(&text, &url)
}

/// The part of a link on one row.
struct Piece {
    text: String,
    /// Whether nothing but blanks comes before it, and after it.
    first: bool,
    last: bool,
    /// Whether it reaches the last column.
    full: bool,
}

impl Piece {
    fn row(&self) -> Row {
        Row::new(self.text.trim().to_owned(), self.full)
    }
}

/// The rows a link to `destination` may span.
struct LinkArea<'a> {
    frame: &'a FrameData,
    columns: Range<u16>,
    rows: Range<u16>,
    destination: &'a str,
}

impl<'a> LinkArea<'a> {
    fn new(
        frame: &'a FrameData,
        column: u16,
        row: u16,
        columns: Range<u16>,
        rows: Range<u16>,
    ) -> Option<Self> {
        let offset = usize::from(row) * usize::from(frame.width);
        let line = frame
            .cells
            .get(offset + usize::from(columns.start)..=offset + usize::from(column))?;
        // A wide glyph's continuation may leave the link to the glyph.
        let index = line.iter().rev().take(2).find_map(|cell| cell.hyperlink)?;
        Some(Self {
            destination: frame.hyperlinks.get(index as usize)?,
            frame,
            columns,
            rows,
        })
    }

    /// The part of the link around cell `at` of `row`.
    fn piece(&self, row: u16, at: usize) -> Option<Piece> {
        let offset = usize::from(row) * usize::from(self.frame.width);
        let cells = self.frame.cells.get(
            offset + usize::from(self.columns.start)..offset + usize::from(self.columns.end),
        )?;
        let continuing = continuations(cells);
        let linked = |i: &usize| {
            continuing[*i]
                || cells[*i]
                    .hyperlink
                    .and_then(|index| self.frame.hyperlinks.get(index as usize))
                    .is_some_and(|target| target == self.destination)
        };
        if at >= cells.len() || !linked(&at) {
            return None;
        }
        let start = (0..=at).rev().take_while(linked).last()?;
        let end = (at..cells.len()).take_while(linked).last()? + 1;
        let blank = |range: Range<usize>| {
            range
                .filter(|&i| !continuing[i])
                .all(|i| shown(&cells[i]).trim().is_empty())
        };
        Some(Piece {
            text: (start..end)
                .filter(|&i| !continuing[i])
                .map(|i| shown(&cells[i]))
                .collect(),
            first: blank(0..start),
            last: blank(end..cells.len()),
            // Linked blanks after the text do not wrap it.
            full: (start..cells.len())
                .rev()
                .find(|&i| !continuing[i])
                .is_some_and(|i| i < end && !shown(&cells[i]).trim().is_empty()),
        })
    }

    /// The piece that ends `row`, or starts it, when the link goes on there.
    fn edge(&self, row: u16, end: bool) -> Option<Piece> {
        if !self.rows.contains(&row) {
            return None;
        }
        let width = usize::from(self.columns.end - self.columns.start);
        let offset =
            usize::from(row) * usize::from(self.frame.width) + usize::from(self.columns.start);
        let cells = self.frame.cells.get(offset..offset + width)?;
        let text = |cell: &_| !shown(cell).trim().is_empty();
        let at = if end {
            cells.iter().rposition(text)
        } else {
            cells.iter().position(text)
        };
        self.piece(row, at?)
    }

    /// The rows of text of the link `piece` of `row` belongs to. A terminal
    /// wraps at the edge and a program may indent what follows, so a link goes
    /// on where one row's last text and the next row's first are both its own.
    fn text(&self, row: u16, piece: &Piece) -> Vec<Row> {
        let mut text = vec![piece.row()];
        let (mut above, mut first) = (row, piece.first);
        while first && row - above < MAX_WRAPPED_ROWS {
            let Some(next) = above.checked_sub(1).and_then(|row| self.edge(row, true)) else {
                break;
            };
            text.insert(0, next.row());
            above -= 1;
            first = next.first;
        }
        let (mut below, mut last) = (row, piece.last);
        while last && below - row < MAX_WRAPPED_ROWS {
            let Some(next) = below.checked_add(1).and_then(|row| self.edge(row, false)) else {
                break;
            };
            text.push(next.row());
            below += 1;
            last = next.last;
        }
        text
    }
}
