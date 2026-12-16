// ABOUTME: Draw attached terminals and passive panes through the same grid and cell painter.
// ABOUTME: Keep the scroll track outside the program's grid for both painting and input.
use super::Look;
use crate::{
    config::Theme,
    core_terminals::Graphics,
    terminal::Scrollbar,
    terminal_painter::{Highlight, TerminalPainter},
};
use gpui::{App, Bounds, Pixels, Window, point, px, size};
use spaceport_backend::{FrameData, PaneSurfaceScrollMetrics};
use std::sync::Arc;

pub(crate) struct PanePaint {
    pub(crate) frame: Arc<FrameData>,
    pub(crate) graphics: Option<Arc<Graphics>>,
    pub(crate) scroll: Option<PaneSurfaceScrollMetrics>,
    pub(crate) show_cursor: bool,
}

impl Look {
    pub(super) fn grid(
        &self,
        mut bounds: Bounds<Pixels>,
        scroll: Option<PaneSurfaceScrollMetrics>,
    ) -> (Bounds<Pixels>, Option<Scrollbar>) {
        let width = px(self.cell_width);
        let bar = scroll
            .filter(|_| bounds.size.width >= width * 3.)
            .and_then(|scroll| {
                Scrollbar::for_track(
                    Bounds::new(
                        point(bounds.right() - width, bounds.top()),
                        size(width, bounds.size.height),
                    ),
                    scroll,
                )
            });
        if bar.is_some() {
            bounds.size.width -= width;
        }
        (bounds, bar)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn paint_terminal(
        &self,
        painter: &mut TerminalPainter,
        pane: &PanePaint,
        bounds: Bounds<Pixels>,
        shared: Option<(f32, Theme)>,
        highlights: &[Highlight],
        window: &mut Window,
        cx: &mut App,
    ) {
        let (bounds, bar) = self.grid(bounds, pane.scroll);
        let (origin, scale) = if let Some((font_size, theme)) = shared {
            let (origin, scale) = self.shared_layout(&pane.frame, bounds, pane.graphics.is_some());
            if !scale.is_finite() || scale <= 0. {
                return;
            }
            painter.set_appearance(font_size * scale, self.cell_height * scale, theme);
            (origin, scale)
        } else {
            (bounds.origin, 1.)
        };
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            painter.paint_cells(
                &pane.frame,
                pane.show_cursor,
                origin,
                Some(bounds.size),
                self.ground,
                self.cell_width * scale,
                &self.font,
                highlights,
                &[],
                None,
                pane.graphics.as_deref().map(Graphics::placed),
                window,
                cx,
            );
        });
        if let Some(bar) = bar {
            painter.paint_scrollbar(bar, Default::default(), window);
        }
    }
}
