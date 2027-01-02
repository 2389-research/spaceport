// ABOUTME: Border Load's painter: the ground, paper, header, rainbow corner, pet, pixel words, loading border and folded strip.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 47's painted plate (PRD §72, Atlas `vintageArt` `i = 11`), inside
//! [`super`]'s constants and in the Atlas branch's painting order: the black
//! ground, the white display paper, the black project header, the diagonal
//! rainbow corner, the pet glyph, the oversized host, the `TAB ` line and the
//! loading border of shifted scanlines; and the folded tab's black strip, its
//! reverse-polarity pet, its rainbow corner and the shared line.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super::inks`]'s branch
//! mapping, every shape from [`super::shapes`] and every size from the
//! supermodule's constants: this module chooses none of them. Only the loading
//! border reads a clock, through [`super::clock`], which stands at zero where
//! the plate may not animate and which the folded tab never reads.
//!
//! The Atlas sets the plate's words in its 5 × 7 bitmap `pix` face. This
//! painter draws each run as pixels when every character is in the transcribed
//! [`GLYPHS`](super::super::pixfont::GLYPHS) table, and falls back to the
//! configured project or mono face for the whole run when it is not (a CJK
//! headline, an emoji, an elided run the table lacks); the word layers carry
//! the display list's own debug selectors, so the fitted words keep their roles
//! at either size. Where the workspace holds every slot there is no dye to draw
//! the paper or the header on (H-06): the words then take the reading's own
//! `text` and `muted` over the plate's ground, and no canvas is painted.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Window, canvas, div, fill, point, prelude::*, px,
    rgb, size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Display, Metrics, Part, Role};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, selector};
use super::super::palette::Reading;
use super::*;

/// Everything one plate's canvases paint, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the mask family (the original figures or a ROM row).
    cut: u8,
    /// The loading border's clock in seconds: the expanded plate's motion, zero
    /// where it may not animate and never read in the folded tab.
    elapsed: f64,
    /// `F`: the session's form, which places the pet through `(F + 3) % 5` and
    /// phases the border through `F · 7`.
    form: u8,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The tint hue a tinted plate's ramp means.
    hue: u32,
    /// The plate's colour mode.
    mode: ColorMode,
    /// The reading the branch's raw stops and held inks read.
    reading: Reading,
}

impl Strokes {
    /// The branch inks for `reading` in `ink`'s colour mode and tint.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        Self {
            hue: hue(ink.tint, ink.theme),
            mode: ink.color_mode,
            reading,
        }
    }

    /// One shape's final painted colour: a branch raw stop or held word ink
    /// through [`super::paint_ink`], [`project_ink`] and [`word_ink`].
    fn paint(&self, tone: Tone) -> u32 {
        match tone {
            Tone::Raw(raw) => paint_ink(raw, self.reading, self.mode, self.hue),
            Tone::Project => project_ink(self.reading, self.mode, self.hue),
            Tone::Word => word_ink(self.reading, self.mode, self.hue),
        }
    }

    /// The project's ink: the held white on a dyed plate's black header, or the
    /// reading's own text where no dye drew the header (H-06).
    fn project(&self, dyed: bool) -> u32 {
        if dyed {
            project_ink(self.reading, self.mode, self.hue)
        } else {
            self.reading.text
        }
    }

    /// The host's and `TAB ` label's ink: the held dark ink on a dyed plate's
    /// white paper, or the reading's own muted ink where no dye drew the paper
    /// (H-06).
    fn word(&self, dyed: bool) -> u32 {
        if dyed {
            word_ink(self.reading, self.mode, self.hue)
        } else {
            self.reading.muted
        }
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no study to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        elapsed: clock(ink.animates, display.density),
        form: inputs.form,
    })
}

/// The Border Load body inside `paint::badge`'s plate: the paper and header
/// canvas and the words on the expanded plate, the black strip, pet box,
/// rainbow corner and shared line on the folded tab.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    match placement.display.density {
        Density::Expanded => expanded(placement, reading, ink, plate),
        Density::Tab => tab(placement, metrics, reading, ink, plate),
    }
}

/// The inner plate's box in the badge's content coordinates: the badge's 1 px
/// border shifts absolute children inward, so every absolute layer subtracts
/// it to sit on the box the measure step returned.
fn inner_mask(placement: &Placement, plate: Rect) -> Rect {
    let mask = placement.mask;
    Rect::new(
        mask.left - plate.left - BORDER,
        mask.top - plate.top - BORDER,
        mask.width(),
        mask.height(),
    )
}

/// The expanded plate: the study's canvas when the workspace holds a slot, then
/// the project, host and `TAB ` line.
fn expanded(placement: &Placement, reading: Reading, ink: &Ink<'_>, plate: Rect) -> AnyElement {
    let rect = placement.rect;
    let area = inner_mask(placement, plate);
    let scene = scene(placement, ink);
    let strokes = Strokes::of(reading, ink);
    let mut layers: Vec<AnyElement> = Vec::with_capacity(2);
    if let Some(scene) = scene {
        let shapes = plate_shapes(
            scene.form,
            scene.cut,
            ink.text_size,
            rect.width(),
            rect.height(),
            scene.elapsed,
        );
        let canvas = art_layer(
            Rect::new(0., 0., area.width(), area.height()),
            shapes,
            strokes,
            "identity-borderload",
        );
        layers.push(
            div()
                .debug_selector(|| "identity-mark".into())
                .absolute()
                .left(px(area.left))
                .top(px(area.top))
                .w(px(area.width()))
                .h(px(area.height()))
                .child(canvas)
                .into_any_element(),
        );
    }
    layers.push(expanded_words(placement, scene, strokes, ink, plate));
    div().children(layers).into_any_element()
}

/// The expanded plate's words: the project, the oversized host and the `TAB `
/// line, each as pixels when the run is in the table on a dyed plate and in the
/// configured faces otherwise (or when there is no dye to draw the paper on).
fn expanded_words(
    placement: &Placement,
    scene: Option<Scene>,
    strokes: Strokes,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let rect = placement.rect;
    let origin = (rect.left - plate.left, rect.top - plate.top);
    let display = &placement.display;
    let mut nodes: Vec<AnyElement> = Vec::with_capacity(3);
    if let Some(node) = project_word(display, scene, strokes, ink, origin) {
        nodes.push(node);
    }
    if let Some(node) = host_word(display, scene, strokes, ink, origin) {
        nodes.push(node);
    }
    if let Some(node) = tab_word(display, scene, strokes, ink, origin) {
        nodes.push(node);
    }
    div().children(nodes).into_any_element()
}

/// The project word: pixels when the model's own run is in the table on a dyed
/// plate, the native project face otherwise (or with no dye).
fn project_word(
    display: &Display,
    scene: Option<Scene>,
    strokes: Strokes,
    ink: &Ink<'_>,
    origin: (f32, f32),
) -> Option<AnyElement> {
    let project = display.project.as_ref()?;
    if scene.is_some() && project_bitmap_supports(project) {
        let (left, top, width, height) = project_box(project, ink.text_size);
        return Some(word_layer(
            left - BORDER + origin.0,
            top - BORDER + origin.1,
            width,
            height,
            project_shapes(project, ink.text_size, 0., 0.),
            strokes,
            "identity-project",
        ));
    }
    let (left, top, width, height) = project_fallback_box(ink.text_size);
    Some(project_native(
        project,
        strokes,
        ink,
        scene.is_some(),
        (
            left - BORDER + origin.0,
            top - BORDER + origin.1,
            width,
            height,
        ),
    ))
}

/// The oversized host word: pixels when the uppercased run is in the table on
/// a dyed plate, the native mono face otherwise (or with no dye).
fn host_word(
    display: &Display,
    scene: Option<Scene>,
    strokes: Strokes,
    ink: &Ink<'_>,
    origin: (f32, f32),
) -> Option<AnyElement> {
    let host = display.line.iter().find(|part| part.role == Role::Host)?;
    if scene.is_some() && host_bitmap_supports(&host.text) {
        let (left, top, width, height) = host_box(&host.text, ink.text_size);
        return Some(word_layer(
            left - BORDER + origin.0,
            top - BORDER + origin.1,
            width,
            height,
            host_shapes(&host.text, ink.text_size, 0., 0.),
            strokes,
            selector(Role::Host),
        ));
    }
    let (left, top, width, height) = host_fallback_box(ink.text_size);
    Some(host_native(
        host,
        strokes,
        ink,
        scene.is_some(),
        (
            left - BORDER + origin.0,
            top - BORDER + origin.1,
            width,
            height,
        ),
    ))
}

/// The `TAB ` line: pixels when the run fits its 112-unit room on a dyed plate,
/// the native mono face otherwise (or with no dye).
fn tab_word(
    display: &Display,
    scene: Option<Scene>,
    strokes: Strokes,
    ink: &Ink<'_>,
    origin: (f32, f32),
) -> Option<AnyElement> {
    let ordinal = display
        .line
        .iter()
        .find(|part| part.role == Role::Ordinal)?;
    if scene.is_some() && tab_line_bitmap_fits(&ordinal.text, ink.text_size) {
        let (left, top, width, height) = tab_line_box(&ordinal.text, ink.text_size);
        return Some(word_layer(
            left - BORDER + origin.0,
            top - BORDER + origin.1,
            width,
            height,
            tab_line_shapes(&ordinal.text, ink.text_size, 0., 0.),
            strokes,
            selector(Role::Ordinal),
        ));
    }
    let (left, top, width, height) = tab_line_fallback_box(ink.text_size);
    Some(tab_line_native(
        ordinal,
        strokes,
        ink,
        scene.is_some(),
        (
            left - BORDER + origin.0,
            top - BORDER + origin.1,
            width,
            height,
        ),
    ))
}

/// The native project fallback: the fitted project in the configured project
/// face at [`project_size`], left-aligned on the Atlas lead.
fn project_native(
    project: &str,
    strokes: Strokes,
    ink: &Ink<'_>,
    dyed: bool,
    rect: (f32, f32, f32, f32),
) -> AnyElement {
    let (left, top, width, height) = rect;
    let size = project_size(ink.text_size);
    div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .overflow_hidden()
        .child(
            div()
                .debug_selector(|| "identity-project".into())
                .flex_none()
                .text_size(px(size))
                .line_height(px(size))
                .text_font(ink.project)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(strokes.project(dyed)))
                .whitespace_nowrap()
                .child(crate::sidebar::label_text(project))
                .into_any_element(),
        )
        .into_any_element()
}

/// The native host fallback, in the configured mono face at [`host_size`].
fn host_native(
    part: &Part,
    strokes: Strokes,
    ink: &Ink<'_>,
    dyed: bool,
    rect: (f32, f32, f32, f32),
) -> AnyElement {
    let (left, top, width, height) = rect;
    let size = host_size(ink.text_size);
    let content = part.shaped();
    div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .overflow_hidden()
        .child(
            div()
                .debug_selector(|| selector(Role::Host).into())
                .flex_none()
                .text_size(px(size))
                .line_height(px(size))
                .text_font(ink.mono)
                .font_weight(crate::config::font_for(ink.mono).weight)
                .text_color(rgb(strokes.word(dyed)))
                .whitespace_nowrap()
                .child(crate::sidebar::label_text(&content))
                .into_any_element(),
        )
        .into_any_element()
}

/// The native `TAB ` fallback: the static `TAB ` label and the display's
/// literal `#n` ordinal in the configured mono face at the body size.
fn tab_line_native(
    part: &Part,
    strokes: Strokes,
    ink: &Ink<'_>,
    dyed: bool,
    rect: (f32, f32, f32, f32),
) -> AnyElement {
    let (left, top, width, height) = rect;
    let size = ink.text_size;
    let content = part.shaped();
    let label = div()
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(strokes.word(dyed)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text("TAB "));
    let ordinal = div()
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(if dyed {
            word_ink(strokes.reading, strokes.mode, strokes.hue)
        } else {
            strokes.reading.text
        }))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content));
    div()
        .debug_selector(|| selector(Role::Ordinal).into())
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .overflow_hidden()
        .child(label)
        .child(ordinal)
        .into_any_element()
}

/// The folded tab: the black strip across the tab, the 26 px pet box at the
/// leading inset holding the same 2 × 2 pet reversed to light pixels, the
/// rainbow corner at the title column's lead and the shared line in the column
/// it leaves.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let ox = rect.left - plate.left;
    let oy = rect.top - plate.top;
    let scene = scene(placement, ink);
    let strokes = Strokes::of(reading, ink);
    let area = Rect::new(
        ox,
        oy,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    );
    let mask = inner_mask(placement, plate);
    let mut layers: Vec<AnyElement> = Vec::with_capacity(4);
    if let Some(scene) = scene {
        let shapes = tab_shapes(rect.width(), rect.height());
        layers.push(art_layer(area, shapes, strokes, "identity-borderload-tab"));
        layers.push(
            div()
                .debug_selector(|| "identity-mark".into())
                .absolute()
                .left(px(mask.left))
                .top(px(mask.top))
                .w(px(mask.width()))
                .h(px(mask.height()))
                .overflow_hidden()
                .child(icon_layer(
                    tab_icon_shapes(scene.form, scene.cut),
                    strokes,
                    metrics,
                ))
                .into_any_element(),
        );
        if tab_keeps_corner(rect.width()) {
            let (left, top, width, height) = tab_rainbow_box();
            layers.push(word_layer(
                left - BORDER + ox,
                top - BORDER + oy,
                width,
                height,
                tab_rainbow_shapes(),
                strokes,
                "identity-borderload-corner",
            ));
        }
    } else {
        layers.push(
            div()
                .debug_selector(|| "identity-mark".into())
                .absolute()
                .left(px(mask.left))
                .top(px(mask.top))
                .w(px(mask.width()))
                .h(px(mask.height()))
                .overflow_hidden()
                .into_any_element(),
        );
    }
    let (line_x, line_w) = tab_column_box(rect.width());
    let line = div()
        .flex()
        .items_center()
        .gap(px(metrics.gap))
        .children(display.line.iter().map(|part| tab_part(part, reading, ink)));
    let words = div()
        .absolute()
        .left(px(line_x - BORDER + ox))
        .top(px(oy - BORDER))
        .w(px(line_w))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .child(line);
    layers.push(words.into_any_element());
    div().children(layers).into_any_element()
}

/// One part of the folded tab's shared line: the mono face at the body size in
/// the shared role ink held over the black strip.
fn tab_part(part: &Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let role = part.role;
    let content = part.shaped();
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(ink.text_size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(line_ink(role, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// One word canvas over the plate at `(left, top)` and `width × height`: the
/// shapes are local, painted from the canvas's own origin, and the layer
/// carries `name` as its debug selector.
fn word_layer(
    left: f32,
    top: f32,
    width: f32,
    height: f32,
    shapes: Vec<Shape>,
    strokes: Strokes,
    name: &'static str,
) -> AnyElement {
    div()
        .debug_selector(move || name.into())
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(height))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let frame = Frame::expanded(Rect::new(
                        f32::from(bounds.origin.x),
                        f32::from(bounds.origin.y),
                        f32::from(bounds.size.width),
                        f32::from(bounds.size.height),
                    ));
                    paint_shapes(window, &frame, &shapes, strokes);
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// One canvas layer over `area` (the badge's content coordinates) painting
/// `shapes` under `name`: its frame expands by the badge's 1 px border back to
/// the plate the shapes are stated in.
fn art_layer(area: Rect, shapes: Vec<Shape>, strokes: Strokes, name: &'static str) -> AnyElement {
    div()
        .debug_selector(move || name.into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    let frame = Frame::expanded(Rect::new(
                        ox - BORDER,
                        oy - BORDER,
                        f32::from(bounds.size.width) + 2. * BORDER,
                        f32::from(bounds.size.height) + 2. * BORDER,
                    ));
                    paint_shapes(window, &frame, &shapes, strokes);
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The folded tab's pet canvas inside the `identity-mark` box: the 26 px box at
/// one unit per pixel.
fn icon_layer(shapes: Vec<Shape>, strokes: Strokes, metrics: Metrics) -> AnyElement {
    div()
        .debug_selector(|| "identity-borderload-icon".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let frame = Frame::tab(metrics)
                        .at(f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    paint_shapes(window, &frame, &shapes, strokes);
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// Paints `shapes` through `frame` in the window's own coordinates.
fn paint_shapes(window: &mut Window, frame: &Frame, shapes: &[Shape], strokes: Strokes) {
    for shape in shapes {
        match shape {
            Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => {
                let (left, top) = frame.point(*x, *y);
                let (w, h) = (width * frame.ux, height * frame.uy);
                if w <= 0. || h <= 0. {
                    continue;
                }
                window.paint_quad(fill(
                    Bounds::new(point(px(left), px(top)), size(px(w), px(h))),
                    rgb(strokes.paint(*ink)),
                ));
            }
            Shape::Quad { points, ink } => fill_points(window, frame, points, strokes.paint(*ink)),
        }
    }
}

/// Fills the quadrilateral `points` — sheet coordinates, mapped through `frame`
/// into the window's own pixels — in `colour`.
fn fill_points(window: &mut Window, frame: &Frame, points: &[(f32, f32); 4], colour: u32) {
    let mut builder = PathBuilder::fill();
    for (index, &(x, y)) in points.iter().enumerate() {
        let (x, y) = frame.point(x, y);
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}
