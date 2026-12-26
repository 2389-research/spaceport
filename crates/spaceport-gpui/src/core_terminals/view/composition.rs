//! Text an input method is composing, drawn over the cells at the cursor. It
//! is a layer of its own above the cells, so composing repaints none of them,
//! and nothing reaches the terminal until the input method commits.

use super::CoreTerminalView;
use crate::terminal::CellMetrics;
use gpui::{prelude::*, *};
use std::ops::Range;

impl CoreTerminalView {
    /// The cursor's cell where the cells were last painted, or `None` while
    /// no frame has been drawn. A program that hides its cursor to draw its
    /// own still leaves it where text goes in, so a hidden one counts.
    pub(crate) fn composition_cursor(&self) -> Option<Bounds<Pixels>> {
        let bounds = self.bounds?;
        let cursor = self.screen.frame.as_ref()?.cursor.as_ref()?;
        let look = self
            .look
            .clone()
            .with_graphics(self.screen.graphics.as_deref());
        let (origin, scale) = self.cell_layout(bounds);
        let metrics = CellMetrics::new(look.cell_width * scale, look.cell_height * scale);
        Some(Bounds::new(
            origin + metrics.origin(cursor.x, cursor.y),
            metrics.cell(),
        ))
    }

    /// The composition's layer over the cells, while there is one to draw.
    pub(super) fn render_composition(&self) -> Option<impl IntoElement + use<>> {
        if self.marked.is_empty() {
            return None;
        }
        let cursor = self.composition_cursor()?;
        let view = self.bounds?;
        let painter = self.painter.clone();
        let text = self.marked.clone();
        let font = self.look.font.clone();
        let look = self.look.clone();
        let scroll = self.screen.scroll;
        Some(
            div()
                .debug_selector(|| "terminal-composition".into())
                .absolute()
                .inset_0()
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            // Placed in the bounds painted now: a resize moves
                            // them after this was built.
                            let grid = look.grid(bounds, scroll).0;
                            let cursor = cursor.origin - view.origin + bounds.origin;
                            painter
                                .borrow()
                                .paint_composition(&text, cursor, grid, &font, window);
                        },
                    )
                    .size_full(),
                ),
        )
    }

    /// Where `range` (UTF-16) of the composition is drawn, so the candidate
    /// window opens beside the clause being converted.
    pub(super) fn composition_range(
        &self,
        range: Range<usize>,
        window: &Window,
    ) -> Option<Bounds<Pixels>> {
        let cursor = self.composition_cursor()?;
        let grid = self.look.grid(self.bounds?, self.screen.scroll).0;
        Some(self.painter.borrow().composition_bounds(
            &self.marked,
            range,
            cursor,
            grid,
            &self.look.font,
            window,
        ))
    }
}
