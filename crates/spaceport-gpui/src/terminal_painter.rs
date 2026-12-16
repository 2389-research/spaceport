//! Painting one terminal surface: the cells, their glyphs, the decorations
//! over them, and the images between and above them.
//!
//! Each layer's work is the module named for it; this file wires them together
//! and holds the `TerminalPainter` every paint borrows.

mod area;
mod backgrounds;
mod blink;
mod composition;
mod decorations;
mod diagnostics;
mod frame;
mod glyphs;
mod graphics;
mod grid;
mod highlight;
mod images;
mod links;
mod surface;
mod text;

pub(crate) use self::area::{Layer, Part, Span, cell_ranges, clip, covers};
pub(crate) use self::blink::CursorBlink;
pub(crate) use self::decorations::decoration_spans;
use self::diagnostics::PaintDiagnostics;
use self::glyphs::GlyphCache;
pub(crate) use self::graphics::CellSeparator;
pub(crate) use self::grid::Ground;
pub(crate) use self::highlight::{Highlight, Tint};
use self::images::ImageCache;
pub(crate) use self::images::{ImageTarget, PlacedImages};
pub(crate) use self::images::{fit_bgra, texture};

use crate::config::Theme;
use crate::terminal::{CELL_HEIGHT, FONT_SIZE};
use gpui::Font;
#[cfg(test)]
use gpui::{Bounds, Pixels, Rgba};
use std::time::Instant;

pub(crate) struct TerminalPainter {
    /// The cursor a program asked to blink, and whether it shows this frame.
    blink: CursorBlink,
    font_size: f32,
    cell_height: f32,
    theme: Theme,
    config: Option<Font>,
    // Resolved foreground includes reverse, dim and hidden; only bold/italic
    // affect shaping. Decorations remain at exact cell-grid coordinates.
    glyphs: GlyphCache,
    cell_width: Option<f32>,
    diagnostics: PaintDiagnostics,
    images: ImageCache,
    /// Each image painted, with its z, in paint order.
    #[cfg(test)]
    painted_images: Vec<(i32, Bounds<Pixels>)>,
    #[cfg(test)]
    painted_separators: Vec<(Bounds<Pixels>, Rgba)>,
    #[cfg(feature = "integration-test")]
    pub uncached: bool,
}

impl Default for TerminalPainter {
    fn default() -> Self {
        Self {
            blink: CursorBlink::default(),
            font_size: FONT_SIZE,
            cell_height: CELL_HEIGHT,
            theme: Theme::default(),
            config: None,
            glyphs: GlyphCache::default(),
            cell_width: None,
            diagnostics: PaintDiagnostics::new(Instant::now()),
            images: ImageCache::default(),
            #[cfg(test)]
            painted_images: Vec::new(),
            #[cfg(test)]
            painted_separators: Vec::new(),
            #[cfg(feature = "integration-test")]
            uncached: false,
        }
    }
}

impl TerminalPainter {
    /// Records that the user typed into the terminal at `now`, which holds a
    /// blinking cursor solid for [`blink::TYPE_HOLD`].
    pub(crate) fn typed(&mut self, now: Instant) {
        self.blink.typed(now);
    }

    /// Whether `frame`'s cursor's half of its blink turned since the last
    /// frame asked for, so the window draws again. A steady, hidden, or
    /// still cursor never asks, and neither does anything under reduced
    /// motion, which keeps the cursor solid.
    pub(crate) fn cursor_turned(
        &mut self,
        frame: &spaceport_client::protocol::FrameData,
        now: Instant,
        reduced: bool,
    ) -> bool {
        let Some(shape) = frame
            .cursor
            .as_ref()
            .filter(|cursor| cursor.visible)
            .map(|cursor| cursor.shape)
        else {
            return false;
        };
        self.blink.turn(shape, now, reduced)
    }
}

#[cfg(test)]
mod tests;
