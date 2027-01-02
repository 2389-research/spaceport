// ABOUTME: Filer's painter: the stone stipple, warm bar, bevel buttons, white directory, desktop object, path header, project, tag, scroll thumb and folded strip.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 49's painted plate (PRD §74, Atlas `vintageArt` `i = 13`), inside
//! [`super`]'s constants and in the Atlas branch's painting order: the stone
//! field and its stipple, the plate edge, the warm title bar, the four bevel
//! buttons with their glyphs and xmark, the path header, the white directory
//! and its edge, the desktop object, the project, the tag, and the scroll
//! column with its moving thumb; and the folded tab's stone strip, stipple,
//! warm bar, leading object bevel, trailing depth bevel and shared line.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super::inks`]'s branch
//! mapping, every shape from [`super::shapes`] and every size from the
//! supermodule's constants: this module chooses none of them. Only the thumb
//! reads a clock, through [`super::clock`], which stands at zero where the
//! plate may not animate and which the folded tab never reads.
//!
//! The Atlas sets the path header, the project and the tag in its `'UI'` face;
//! the app draws them in the configured mono, project and mono faces
//! respectively, at the branch's own sizes, weights and leads (`ctr` and `txt`
//! default to 700, so the path header and the tag are bold and the project is
//! the 400 the branch states). The tag is measured in the window's own text
//! system and scaled down as far as its 70-unit box needs rather than clipped
//! (AX-02). Where the workspace holds every slot there is
//! no dye to draw the plate on (H-06): the words then take the reading's own
//! `text` and `muted` over the plate's ground, and no canvas is painted.

use gpui::{
    AnyElement, Bounds, Font, FontWeight, PathBuilder, Pixels, ShapedLine, SharedString, TextRun,
    Window, canvas, div, fill, point, prelude::*, px, rgb, size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Display, Metrics, Part, Role};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, selector};
use super::super::palette::Reading;
use super::*;

/// How many points a disc is sampled into.
const CIRCLE_SAMPLES: usize = 64;

/// Everything one plate's canvases paint, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the object class the Atlas `desktopIcon` bank selects.
    cut: u8,
    /// `D`: the Park-Miller seed the stipple is drawn from.
    detail: u32,
    /// The thumb's clock in seconds: the expanded plate's motion, zero where it
    /// may not animate and never read in the folded tab.
    elapsed: f64,
    /// `F`: the session's form, which selects the object inside the class.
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

    /// One shape's final painted colour: a branch raw stop through
    /// [`super::paint_ink`], or a stop held to the graphic floor over the white
    /// directory through [`super::held_ink`].
    fn paint(&self, tone: Tone) -> u32 {
        match tone {
            Tone::Raw(raw) => paint_ink(raw, self.reading, self.mode, self.hue),
            Tone::Held(raw) => held_ink(raw, self.reading, self.mode, self.hue),
        }
    }

    /// The project's ink: the branch's held dark ink on a dyed plate, or the
    /// reading's own text where no dye drew the plate (H-06).
    fn project(&self, dyed: bool) -> u32 {
        if dyed {
            word_ink(self.reading, self.mode, self.hue)
        } else {
            self.reading.text
        }
    }

    /// The path header's ink: the branch's dark ink held over the warm bar on a
    /// dyed plate, or the reading's own muted ink where no dye drew the plate
    /// (H-06).
    fn header(&self, dyed: bool) -> u32 {
        if dyed {
            bar_ink(self.reading, self.mode, self.hue)
        } else {
            self.reading.muted
        }
    }

    /// The tag's ink: the branch's held dark ink on a dyed plate, or the
    /// reading's own muted ink where no dye drew the plate (H-06).
    fn tag(&self, dyed: bool) -> u32 {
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
        detail: inputs.detail,
        elapsed: clock(ink.animates, display.density),
        form: inputs.form,
    })
}

/// The Filer body inside `paint::badge`'s plate: the stone window, directory,
/// object, words and scroll column on the expanded plate, the stone strip,
/// object bevel, depth bevel and shared line on the folded tab.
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
/// the path header, the project and the tag.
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
            scene.detail,
            ink.text_size,
            rect.width(),
            rect.height(),
            scene.elapsed,
        );
        let canvas = art_layer(
            Rect::new(0., 0., area.width(), area.height()),
            shapes,
            strokes,
            "identity-filer",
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

/// The expanded plate's words: the path header centred in the warm bar, the
/// project and the tag in the white directory, each in the configured faces on
/// a dyed plate and in the reading's own inks otherwise (or when there is no
/// dye to draw the plate on).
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
    if let Some(node) = header_word(display, rect.width(), scene, strokes, ink, origin) {
        nodes.push(node);
    }
    if let Some(node) = project_word(display, scene, strokes, ink, origin) {
        nodes.push(node);
    }
    if let Some(node) = tag_word(display, scene, strokes, ink, origin) {
        nodes.push(node);
    }
    div().children(nodes).into_any_element()
}

/// The path header `ADFS::<host>.$`, centred in the warm title bar in the
/// configured mono face at the Atlas's 15 px basic line.
fn header_word(
    display: &Display,
    plate_width: f32,
    scene: Option<Scene>,
    strokes: Strokes,
    ink: &Ink<'_>,
    origin: (f32, f32),
) -> Option<AnyElement> {
    let host = display.line.iter().find(|part| part.role == Role::Host)?;
    let (left, top, width, height) = header_box(plate_width, ink.text_size);
    let size = host_size(ink.text_size);
    let path = path_string(&host.text);
    Some(
        div()
            .absolute()
            .left(px(left - BORDER + origin.0))
            .top(px(top - BORDER + origin.1))
            .w(px(width))
            .h(px(height))
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .child(
                div()
                    .debug_selector(|| selector(Role::Host).into())
                    .flex_none()
                    .text_size(px(size))
                    .line_height(px(size))
                    .text_font(ink.mono)
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(strokes.header(scene.is_some())))
                    .whitespace_nowrap()
                    .child(crate::sidebar::label_text(&path))
                    .into_any_element(),
            )
            .into_any_element(),
    )
}

/// The project: the configured project face at [`project_size`], left-aligned
/// at the Atlas lead and elided by the measure step to the 193 units clear of
/// the tag.
fn project_word(
    display: &Display,
    scene: Option<Scene>,
    strokes: Strokes,
    ink: &Ink<'_>,
    origin: (f32, f32),
) -> Option<AnyElement> {
    let project = display.project.as_ref()?;
    let (left, top, width, height) = project_box(ink.text_size);
    let size = project_size(ink.text_size);
    Some(
        div()
            .debug_selector(|| "identity-project".into())
            .absolute()
            .left(px(left - BORDER + origin.0))
            .top(px(top - BORDER + origin.1))
            .w(px(width))
            .h(px(height))
            .flex()
            .items_center()
            .overflow_hidden()
            .child(
                div()
                    .flex_none()
                    .text_size(px(size))
                    .line_height(px(size))
                    .text_font(ink.project)
                    .font_weight(FontWeight::NORMAL)
                    .text_color(rgb(strokes.project(scene.is_some())))
                    .whitespace_nowrap()
                    .child(crate::sidebar::label_text(project))
                    .into_any_element(),
            )
            .into_any_element(),
    )
}

/// The tag: the display's literal `#n` ordinal in its 70-unit box at the Atlas
/// lead, shaped in the configured mono face at [`ordinal_size`] and scaled down
/// as far as the box needs (AX-02).
fn tag_word(
    display: &Display,
    scene: Option<Scene>,
    strokes: Strokes,
    ink: &Ink<'_>,
    origin: (f32, f32),
) -> Option<AnyElement> {
    let part = display
        .line
        .iter()
        .find(|part| part.role == Role::Ordinal)?;
    let (left, top, width, height) = tag_box(ink.text_size);
    let text = part.shaped();
    // The Atlas sets the tag at weight 700, as every `txt` call without a
    // weight is.
    let font = Font {
        weight: FontWeight::BOLD,
        ..crate::config::font_for(ink.mono)
    };
    let natural = ordinal_size(ink.text_size);
    let colour = strokes.tag(scene.is_some());
    Some(
        div()
            .debug_selector(|| selector(Role::Ordinal).into())
            .absolute()
            .left(px(left - BORDER + origin.0))
            .top(px(top - BORDER + origin.1))
            .w(px(width))
            .h(px(height))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        paint_tag(window, bounds, &text, &font, natural, colour);
                    },
                )
                .absolute()
                .size_full(),
            )
            .into_any_element(),
    )
}

/// The ordinal shaped in the app's own text system at `size`.
fn shape(window: &Window, font: &Font, text: &str, size: f32) -> ShapedLine {
    window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(size),
        &[TextRun {
            len: text.len(),
            font: font.clone(),
            color: rgb(0xffffff).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }],
        None,
    )
}

/// Paints the tag left-aligned in its box, scaled only as far as the Atlas's
/// [`TAG_MAX_WIDTH`] needs (AX-02).
fn paint_tag(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    text: &str,
    font: &Font,
    natural: f32,
    colour: u32,
) {
    if text.is_empty() || natural <= 0. {
        return;
    }
    let line = shape(&*window, font, text, natural);
    let width = line.width().as_f32();
    let scale = tag_fit(width);
    let fitted = natural * scale;
    if fitted <= 0. || width <= 0. {
        return;
    }
    let left = f32::from(bounds.origin.x);
    let ascent = line.ascent.as_f32() * scale;
    let descent = line.descent.as_f32() * scale;
    let baseline = f32::from(bounds.origin.y) + (natural - ascent - descent) / 2. + ascent;
    let colour = rgb(colour).into();
    for run in &line.runs {
        for glyph in &run.glyphs {
            if glyph.is_emoji {
                continue;
            }
            let x = left + glyph.position.x.as_f32() * scale;
            let _ = window.paint_glyph(
                point(px(x), px(baseline)),
                run.font_id,
                glyph.id,
                px(fitted),
                colour,
            );
        }
    }
}

/// The folded tab: the stone strip and stipple over the whole height with the
/// warm bar, the leading 23 px object bevel holding the same bank-2 object at
/// 0.91×, the trailing depth bevel while the tab keeps its preferred width, and
/// the shared line in the column between them.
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
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    if let Some(scene) = scene {
        let shapes = tab_shapes(rect.width(), rect.height(), scene.detail);
        layers.push(art_layer(area, shapes, strokes, "identity-filer-tab"));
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
                    tab_icon_shapes(scene.form, scene.cut, rect.height()),
                    strokes,
                    metrics,
                ))
                .into_any_element(),
        );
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
        .children(display.line.iter().map(|part| tab_part(part, strokes, ink)));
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
/// the shared role ink held over the warm bar.
fn tab_part(part: &Part, strokes: Strokes, ink: &Ink<'_>) -> AnyElement {
    let role = part.role;
    let content = part.shaped();
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(ink.text_size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(line_ink(
            role,
            strokes.reading,
            strokes.mode,
            strokes.hue,
        )))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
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

/// The folded tab's object canvas inside the `identity-mark` box: the leading
/// bevel at one unit per pixel.
fn icon_layer(shapes: Vec<Shape>, strokes: Strokes, metrics: Metrics) -> AnyElement {
    div()
        .debug_selector(|| "identity-filer-icon".into())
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
            Shape::Line {
                from,
                to,
                ink,
                width,
            } => stroke_points(
                window,
                frame,
                &[*from, *to],
                strokes.paint(*ink),
                *width,
                false,
            ),
            Shape::Polyline { points, ink, width } => {
                stroke_points(window, frame, points, strokes.paint(*ink), *width, false)
            }
            Shape::Polygon { points, ink } => {
                fill_points(window, frame, points, strokes.paint(*ink));
            }
            Shape::Disc {
                centre,
                radius,
                fill,
                stroke,
            } => {
                let points = circle_points(*centre, *radius);
                if let Some(ink) = fill {
                    fill_points(window, frame, &points, strokes.paint(*ink));
                }
                if let Some((ink, width)) = stroke {
                    stroke_points(window, frame, &points, strokes.paint(*ink), *width, true);
                }
            }
        }
    }
}

/// A full circle of `radius` about `centre` in sheet coordinates, sampled from
/// angle zero.
fn circle_points(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / CIRCLE_SAMPLES as f32;
            (
                centre.0 + radius * turn.cos(),
                centre.1 + radius * turn.sin(),
            )
        })
        .collect()
}

/// Fills the closed path `points` — sheet coordinates, mapped through `frame`
/// into the window's own pixels — in `colour`.
fn fill_points(window: &mut Window, frame: &Frame, points: &[(f32, f32)], colour: u32) {
    if points.len() < 3 {
        return;
    }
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

/// Strokes the path `points` — sheet coordinates, mapped through `frame` into
/// the window's own pixels — in `colour`, `width` wide, closing it when
/// `closed`.
fn stroke_points(
    window: &mut Window,
    frame: &Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
    closed: bool,
) {
    if points.len() < 2 || width <= 0. {
        return;
    }
    let mut builder = PathBuilder::stroke(px(width * frame.ux));
    for (index, &(x, y)) in points.iter().enumerate() {
        let (x, y) = frame.point(x, y);
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    if closed {
        builder.close();
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}
