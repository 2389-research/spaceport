// ABOUTME: Photon's plain geometry: the shape list, the workspace wiring, the controls, the bevels, the meter bars and the folded grid.
// ABOUTME: Raw stops and coordinates only: the inks and GPUI paints live beside this file.

use super::*;

/// One painted primitive of the Photon branch, in sheet pixels: a filled
/// rectangle or a rounded rectangle with a vertical two-stop gradient and an
/// optional 1 px stroke. The geometry returns these raw stops; the painter
/// maps them to the session dye, colour mode and AX-02 floors.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Shape {
    /// A filled axis-aligned rectangle.
    Rect {
        /// The left edge.
        x: f32,
        /// The top edge.
        y: f32,
        /// The width.
        width: f32,
        /// The height.
        height: f32,
        /// The raw ink.
        ink: u32,
    },
    /// A rounded rectangle filled with a top-to-bottom two-stop gradient and
    /// stroked 1 px wide.
    RoundRect {
        /// The left edge.
        x: f32,
        /// The top edge.
        y: f32,
        /// The width.
        width: f32,
        /// The height.
        height: f32,
        /// The corner radius.
        radius: f32,
        /// The raw gradient's top stop.
        top: u32,
        /// The raw gradient's bottom stop.
        bottom: u32,
        /// The raw 1 px stroke ink.
        stroke: u32,
    },
}

impl Shape {
    /// The raw inks this shape paints, in painting order.
    #[cfg(test)]
    pub(crate) fn inks(&self) -> Vec<u32> {
        match self {
            Self::Rect { ink, .. } => vec![*ink],
            Self::RoundRect {
                top,
                bottom,
                stroke,
                ..
            } => vec![*top, *bottom, *stroke],
        }
    }
}

/// A filled rectangle pushed onto `out`.
fn rect(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, ink: u32) {
    out.push(Shape::Rect {
        x,
        y,
        width,
        height,
        ink,
    });
}

/// A rounded rectangle with a vertical gradient and stroke pushed onto `out`:
/// `bounds` is `(x, y, width, height)`.
fn round_rect(
    out: &mut Vec<Shape>,
    bounds: (f32, f32, f32, f32),
    radius: f32,
    top: u32,
    bottom: u32,
    stroke: u32,
) {
    let (x, y, width, height) = bounds;
    out.push(Shape::RoundRect {
        x,
        y,
        width,
        height,
        radius,
        top,
        bottom,
        stroke,
    });
}

/// The Atlas `rail(x, y, w, h, light, shade, 1)`: the one-unit light top/left
/// and the one-unit shade bottom/right.
fn rail(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, light: u32, shade: u32) {
    rect(out, x, y, width, 1., light);
    rect(out, x, y, 1., height, light);
    rect(out, x + width - 1., y, 1., height, shade);
    rect(out, x, y + height - 1., width, 1., shade);
}

/// The Atlas `bevel(x, y, w, h, v, down)`: the fill, the outer rail and the
/// inner rail `1` unit in.
fn bevel(out: &mut Vec<Shape>, x: f32, y: f32, width: f32, height: f32, v: u32, down: bool) {
    rect(out, x, y, width, height, v);
    rail(
        out,
        x,
        y,
        width,
        height,
        if down { GREY } else { WHITE },
        if down { WHITE } else { BLACK },
    );
    rail(
        out,
        x + 1.,
        y + 1.,
        width - 2.,
        height - 2.,
        if down { INK } else { PANEL_LIGHT },
        if down { BEVEL_SHADE } else { GREY },
    );
}

/// The expanded plate's field: `rect(2, header, W − 4, H − header − 2,
/// #d6d8de)` and its `rail(2, header, W − 4, H − header − 2, L, V)`.
pub(crate) fn expanded_plate_shapes(text_size: f32, width: f32, height: f32) -> Vec<Shape> {
    let header = header_height(text_size);
    let field_height = height - header - FIELD_BOTTOM;
    let mut out = Vec::new();
    rect(
        &mut out,
        FIELD_LEFT,
        header,
        width - 2. * FIELD_LEFT,
        field_height,
        FIELD,
    );
    rail(
        &mut out,
        FIELD_LEFT,
        header,
        width - 2. * FIELD_LEFT,
        field_height,
        WHITE,
        GREY,
    );
    out
}

/// The expanded plate's art for `form`, `cut` at `text_size` on a
/// `width × height` plate: the three controls and shade bar, the recessed host
/// field, the Workplace panel with its World View header and nine cells, and
/// the eight activity bars at `elapsed` seconds.
pub(crate) fn expanded_shapes(
    form: u8,
    cut: u8,
    text_size: f32,
    width: f32,
    _height: f32,
    elapsed: f64,
) -> Vec<Shape> {
    let mut out = Vec::new();
    let header = header_height(text_size);
    for index in 0..CONTROL_COUNT {
        let x = width - CONTROL_START_RIGHT + CONTROL_PITCH * index as f32;
        round_rect(
            &mut out,
            (x, CONTROL_TOP, CONTROL_WIDTH, CONTROL_HEIGHT),
            CONTROL_RADIUS,
            WHITE,
            CONTROL_BOTTOM,
            CONTROL_EDGE,
        );
    }
    rect(
        &mut out,
        width - SHADE_RIGHT,
        SHADE_TOP,
        SHADE_WIDTH,
        SHADE_HEIGHT,
        CONTROL_EDGE,
    );
    let field_top = header + HOST_FIELD_TOP;
    bevel(
        &mut out,
        HOST_FIELD_LEFT,
        field_top,
        HOST_FIELD_WIDTH,
        host_field_height(text_size),
        HOST_FILL,
        true,
    );
    let panel_y = header + PANEL_TOP;
    bevel(
        &mut out,
        PANEL_LEFT,
        panel_y,
        PANEL_WIDTH,
        PANEL_HEIGHT,
        FIELD,
        false,
    );
    rect(
        &mut out,
        PANEL_LEFT + WORLD_VIEW_LEFT,
        panel_y + WORLD_VIEW_TOP,
        WORLD_VIEW_WIDTH,
        WORLD_VIEW_HEIGHT,
        BLUE,
    );
    let index = wiring_index(form, cut);
    for cell in 0..CELL_COUNT {
        let column = cell % GRID_COLUMNS;
        let row = cell / GRID_COLUMNS;
        let x = PANEL_LEFT + GRID_LEFT + CELL_PITCH_X * column as f32;
        let y = panel_y + GRID_TOP + CELL_PITCH_Y * row as f32;
        let active = cell_active(index, cell);
        bevel(
            &mut out,
            x,
            y,
            CELL_WIDTH,
            CELL_HEIGHT,
            if active { BLUE } else { FIELD },
            active,
        );
        if active {
            rect(
                &mut out,
                x + CELL_INSET_LEFT,
                y + CELL_INSET_TOP,
                CELL_INSET_WIDTH,
                CELL_INSET_HEIGHT,
                WHITE,
            );
        }
    }
    let base = field_top + BAR_BASE;
    for bar in 0..BAR_COUNT {
        let height = bar_height(form, elapsed, bar);
        rect(
            &mut out,
            BAR_X + BAR_PITCH * bar as f32,
            base - height,
            BAR_WIDTH,
            height,
            bar_ink(form, bar),
        );
    }
    out
}

/// The folded tab's strip art for a `width × height` tab: the trailing control
/// `(width − 22, 9, 16, 14, 4)` and its `(width − 18, 18, 8, 2)` shade bar.
pub(crate) fn tab_shapes(width: f32, _height: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    round_rect(
        &mut out,
        (width - TAB_CONTROL_RIGHT, 9., CONTROL_WIDTH, CONTROL_HEIGHT),
        CONTROL_RADIUS,
        WHITE,
        CONTROL_BOTTOM,
        CONTROL_EDGE,
    );
    rect(
        &mut out,
        width - SHADE_RIGHT,
        SHADE_TOP_TAB,
        SHADE_WIDTH,
        SHADE_HEIGHT,
        CONTROL_EDGE,
    );
    out
}

/// The folded tab's nine-cell grid in the Atlas 20 × 20 box: 6 × 6 squares on
/// a 7 px pitch from (0, 0), bright `L` for the `wiring` indices and the dark
/// `#18283d` ground for the rest.
pub(crate) fn tab_grid_shapes(form: u8, cut: u8) -> Vec<Shape> {
    let index = wiring_index(form, cut);
    let mut out = Vec::new();
    for cell in 0..CELL_COUNT {
        let column = cell % GRID_COLUMNS;
        let row = cell / GRID_COLUMNS;
        rect(
            &mut out,
            MINI_PITCH * column as f32,
            MINI_PITCH * row as f32,
            MINI_CELL,
            MINI_CELL,
            if cell_active(index, cell) {
                WHITE
            } else {
                DARK
            },
        );
    }
    out
}

/// The drawing operations one expanded plate paints at most, at the standard
/// text size: the field rail, three controls, shade bar, host and panel
/// bevels, World View header, the nine cells with every active inset, and the
/// eight meter bars. An explicit bounded proxy, not a frame time.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 126;

/// How many draw operations one plate paints for `density`: the expanded
/// plate's field and art shapes at the standard plate, or the folded tab's
/// strip and grid shapes. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => {
            expanded_plate_shapes(LINE_SIZE, PLATE_WIDTH, PLATE_HEIGHT).len()
                + expanded_shapes(form, cut, LINE_SIZE, PLATE_WIDTH, PLATE_HEIGHT, 0.).len()
        }
        Density::Tab => tab_shapes(TAB.width, TAB.height).len() + tab_grid_shapes(form, cut).len(),
    }
}
