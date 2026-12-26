//! Text an input method is composing, drawn over the cells at the cursor. It
//! is a layer of its own above the cells, so composing repaints none of them,
//! and nothing reaches the terminal until the input method commits.

use super::CoreTerminalView;
use crate::config::Theme;
use crate::terminal::CellMetrics;
use gpui::{prelude::*, *};
use std::ops::Range;

/// Where the composition goes when the cells are painted in some bounds: the
/// cursor's cell, the grid it clips to, and the painter's appearance for this
/// pane there.
struct Placed {
    appearance: Option<(f32, f32, Theme)>,
    cursor: Bounds<Pixels>,
    grid: Bounds<Pixels>,
}

impl CoreTerminalView {
    /// The cursor's cell where the cells were last painted, or `None` while
    /// no frame has been drawn. A program that hides its cursor to draw its
    /// own still leaves it where text goes in, so a hidden one counts.
    pub(crate) fn composition_cursor(&self) -> Option<Bounds<Pixels>> {
        self.composition_cursor_at(self.bounds?)
    }

    fn composition_cursor_at(&self, bounds: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
        let cursor = self.screen.frame.as_ref()?.cursor.as_ref()?;
        let (origin, scale) = self.cell_layout(bounds);
        let look = self
            .look
            .clone()
            .with_graphics(self.screen.graphics.as_deref());
        let metrics = CellMetrics::new(look.cell_width * scale, look.cell_height * scale);
        Some(Bounds::new(
            origin + metrics.origin(cursor.x, cursor.y),
            metrics.cell(),
        ))
    }

    /// The painter's appearance for this pane at `scale`: another pane may
    /// have set the shared painter to its own size since this one painted.
    fn appearance(&self, scale: f32) -> Option<(f32, f32, Theme)> {
        let (font_size, theme) = self.shared_grid.clone()?;
        Some((font_size * scale, self.look.cell_height * scale, theme))
    }

    /// Where the composition goes in `bounds`, from the cursor's current row
    /// and the shared layout's current scale — a resize moves both.
    fn placed(&self, bounds: Bounds<Pixels>) -> Option<Placed> {
        let cursor = self.composition_cursor_at(bounds)?;
        let (_, scale) = self.cell_layout(bounds);
        Some(Placed {
            appearance: self.appearance(scale),
            cursor,
            grid: self.look.grid(bounds, self.screen.scroll).0,
        })
    }

    /// The composition's layer over the cells, while there is one to draw.
    pub(super) fn render_composition(
        &self,
        cx: &Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        if self.marked.is_empty() {
            return None;
        }
        self.composition_cursor()?;
        let preparing = cx.entity();
        let painter = self.painter.clone();
        let text = self.marked.clone();
        let font = self.look.font.clone();
        Some(
            div()
                .debug_selector(|| "terminal-composition".into())
                .absolute()
                .inset_0()
                .child(
                    canvas(
                        move |bounds, _, cx| preparing.update(cx, |view, _| view.placed(bounds)),
                        move |_, placed, window, _| {
                            let Some(placed) = placed else { return };
                            let mut painter = painter.borrow_mut();
                            if let Some((font_size, cell_height, theme)) = placed.appearance {
                                painter.set_appearance(font_size, cell_height, theme);
                            }
                            painter.paint_composition(
                                &text,
                                placed.cursor.origin,
                                placed.grid,
                                &font,
                                window,
                            );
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
        let bounds = self.bounds?;
        let grid = self.look.grid(bounds, self.screen.scroll).0;
        let (_, scale) = self.cell_layout(bounds);
        let mut painter = self.painter.borrow_mut();
        if let Some((font_size, cell_height, theme)) = self.appearance(scale) {
            painter.set_appearance(font_size, cell_height, theme);
        }
        Some(painter.composition_bounds(&self.marked, range, cursor, grid, &self.look.font, window))
    }
}
