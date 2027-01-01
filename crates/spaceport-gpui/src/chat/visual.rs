//! Pictures and diagrams a chat draws: the agent's images and its Mermaid
//! fences, turned into textures off the UI thread. Both come from the
//! program and are untrusted: an image is decoded with the same pixel and
//! memory caps as a pane's graphics, and a diagram's source is bounded and
//! drawn by a renderer that loads nothing it names.
//!
//! The values these draw from — a visual's identity, its source, the bounds
//! that admit it, and a diagram's theme — are [`spaceport_chat_core::visual`]'s;
//! this module paints them.
//!
//! Each visual is keyed by a hash of what it draws, so a message that keeps
//! streaming does not redraw a diagram it already finished. Diagrams follow
//! the theme: a theme change redraws them while the old texture stays up.

use base64::Engine as _;
use gpui::{RenderImage, SvgRenderer};
use image::{ImageFormat, ImageReader, Limits};
use spaceport_chat_protocol::{Image, ImageType};
mod remote;

// The visual model below the app's views, at the paths the rest of the chat
// reads it at.
pub(crate) use spaceport_chat_core::visual::{
    DiagramStyle, MAX_MATH_TEXTURE_BYTES, MAX_OTHER_TEXTURE_BYTES, MAX_OTHER_VISUALS,
    MAX_RICH_VISUALS, Source, VisualId,
};
use spaceport_chat_core::visual::{Kind, MAX_RUNNING, MathMode};

use std::{
    collections::{HashMap, HashSet},
    io::Cursor,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::Arc,
};

/// Decoded bytes one image may allocate.
const MAX_DECODE_BYTES: u64 = 128 * 1024 * 1024;
/// Pixels on a side of a decoded image.
const MAX_IMAGE_SIDE: u32 = 8_192;
/// Textures are scaled to fit this side, which every GPUI atlas accepts.
const MAX_TEXTURE_SIDE: f32 = 4_096.;
/// Device pixels per diagram point, so labels stay sharp on dense screens.
const DIAGRAM_SCALE: f32 = 2.;
/// Most nodes (or equivalent items) a Mermaid diagram may lay out.
const MAX_DIAGRAM_NODES: usize = 200;
/// Most edges (or equivalent relations) a Mermaid diagram may lay out.
const MAX_DIAGRAM_EDGES: usize = 400;
/// Most bytes of generated SVG passed to the rasterizer.
const MAX_DIAGRAM_SVG_BYTES: usize = 2 * 1024 * 1024;

pub(crate) type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    // keep-sorted start
    #[error("the image is not valid base64")]
    Base64(#[source] base64::DecodeError),
    #[error("the image could not be decoded")]
    Decode(#[source] image::ImageError),
    #[error("the diagram could not be read")]
    Diagram(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("the diagram exceeds the rendering limits")]
    DiagramLimit,
    #[error("the picture could not be fetched")]
    Fetch(#[source] Box<ureq::Error>),
    #[error("the formula could not be drawn: {0}")]
    Math(String),
    #[error("the formula exceeds the rendering limits")]
    MathLimit,
    #[error("the formula could not be parsed")]
    MathParse(#[source] ratex_parser::ParseError),
    #[error("the address does not answer with a picture")]
    NotAnImage,
    #[error("the diagram renderer failed")]
    Panicked,
    #[error("the diagram could not be drawn")]
    Raster(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("the picture exceeds the texture budget")]
    TextureLimit,
    // keep-sorted end
}

/// A texture and the size it is drawn at, in points.
#[derive(Clone)]
pub(crate) struct Drawn {
    pub(crate) texture: Arc<RenderImage>,
    pub(crate) width: f32,
    pub(crate) height: f32,
    /// Distance from the top to the mathematical baseline, when this is math.
    pub(crate) baseline: Option<f32>,
}

/// Prepared by the same bounded worker queue; code has no GPU texture.
pub(crate) enum Output {
    Image(Drawn),
    Code(Vec<Vec<super::highlight::Span>>),
}

impl Output {
    /// Bytes of its texture; code has none.
    fn texture_bytes(&self) -> usize {
        match self {
            Self::Image(drawn) => drawn
                .texture
                .as_bytes(0)
                .map_or(usize::MAX, |bytes| bytes.len()),
            Self::Code(_) => 0,
        }
    }

    fn texture(self) -> Option<Arc<RenderImage>> {
        match self {
            Self::Image(drawn) => Some(drawn.texture),
            Self::Code(_) => None,
        }
    }
}

/// What the view shows for a visual now.
pub(crate) enum Shown<'a> {
    Pending,
    Ready(&'a Drawn),
    Failed(&'a Error),
}

/// The theme the renderer draws a diagram in, from the colors and font the
/// [`DiagramStyle`] carries.
fn mermaid_theme(style: &DiagramStyle) -> mermaid_rs_renderer::Theme {
    let hex = |color: u32| format!("#{:06x}", color & 0x00ff_ffff);
    let mut theme = if style.dark {
        mermaid_rs_renderer::Theme::dark()
    } else {
        mermaid_rs_renderer::Theme::modern()
    };
    // GPUI's own aliases such as `.SystemUIFont` mean nothing to the SVG
    // font database, so named sans faces follow the UI font.
    let family = style.family.replace(['"', '\'', '<', '>', '&'], "");
    let named = (!family.starts_with('.')).then(|| format!("'{family}', "));
    theme.font_family = format!(
        // i18n: data
        "{}'Helvetica Neue', 'Segoe UI', 'Noto Sans', 'IBM Plex Sans', Arial, sans-serif",
        named.unwrap_or_default()
    );
    theme.font_size = style.size.clamp(10., 24.);
    theme.background = hex(style.background);
    theme.primary_color = hex(style.fill);
    theme.primary_text_color = hex(style.text);
    theme.primary_border_color = hex(style.border);
    theme.line_color = hex(style.line);
    theme.secondary_color = hex(style.note);
    theme.tertiary_color = hex(style.fill);
    theme.edge_label_background = hex(style.background);
    theme.cluster_background = hex(style.background);
    theme.cluster_border = hex(style.border);
    theme.sequence_actor_fill = hex(style.fill);
    theme.sequence_actor_border = hex(style.border);
    theme.sequence_actor_line = hex(style.line);
    theme.sequence_note_fill = hex(style.note);
    theme.sequence_note_border = hex(style.border);
    theme.sequence_activation_fill = hex(style.note);
    theme.sequence_activation_border = hex(style.border);
    theme.text_color = hex(style.text);
    theme.pie_title_text_color = hex(style.text);
    theme.pie_section_text_color = hex(style.text);
    theme.pie_legend_text_color = hex(style.text);
    theme.pie_stroke_color = hex(style.background);
    theme.pie_outer_stroke_color = hex(style.border);
    theme
}

/// One visual to prepare in the background, and the ticket its result
/// must still match when it lands.
pub(crate) struct Job {
    pub(crate) id: VisualId,
    pub(crate) ticket: u64,
    work: Work,
}

enum Work {
    Image(Image),
    Code(String, Arc<str>),
    Math(Arc<str>, MathMode, Arc<DiagramStyle>),
    Diagram(Arc<str>, Arc<DiagramStyle>, SvgRenderer),
    Remote(crate::browser::WebUrl),
}

impl Job {
    /// Runs on the background executor.
    pub(crate) fn run(self) -> (VisualId, u64, Result<Output>) {
        let drawn = match self.work {
            Work::Image(image) => decode(&image).map(Output::Image),
            Work::Code(language, source) => {
                Ok(Output::Code(super::rich::highlight(&language, &source)))
            }
            Work::Math(source, mode, style) => catch_unwind(AssertUnwindSafe(|| {
                super::rich::draw_math(&source, mode, style.size, style.text)
            }))
            .unwrap_or(Err(Error::Panicked))
            .map(Output::Image),
            Work::Remote(url) => remote::fetch(&url).map(Output::Image),
            Work::Diagram(source, style, renderer) => {
                // The renderer is a third-party parser fed untrusted text; a
                // panic in it fails this diagram rather than the app.
                catch_unwind(AssertUnwindSafe(|| diagram(&source, &style, &renderer)))
                    .unwrap_or(Err(Error::Panicked))
                    .map(Output::Image)
            }
        };
        (self.id, self.ticket, drawn)
    }
}

/// Decodes an image into a texture, at its own pixel size in points.
pub(crate) fn decode(image: &Image) -> Result<Drawn> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&image.data)
        .map_err(Error::Base64)?;
    let format = match image.kind {
        ImageType::Gif => ImageFormat::Gif,
        ImageType::Jpeg => ImageFormat::Jpeg,
        ImageType::Png => ImageFormat::Png,
        ImageType::Webp => ImageFormat::WebP,
    };
    decode_bytes(bytes, format)
}

/// Decodes `bytes` of `format` within the pixel and memory caps.
fn decode_bytes(bytes: Vec<u8>, format: ImageFormat) -> Result<Drawn> {
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_SIDE);
    limits.max_image_height = Some(MAX_IMAGE_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);
    let pixels = reader.decode().map_err(Error::Decode)?.into_rgba8();
    let (width, height) = pixels.dimensions();
    let texture = crate::terminal_painter::texture(crate::terminal_painter::fit_bgra(pixels));
    Ok(Drawn {
        texture: Arc::new(texture),
        width: width as f32,
        height: height as f32,
        baseline: None,
    })
}

/// Whether a parsed Mermaid graph stays within layout node and edge bounds.
fn diagram_within_limits(graph: &mermaid_rs_renderer::ir::Graph) -> bool {
    let nodes = graph.nodes.len()
        + graph.sequence_participants.len()
        + graph.gantt_tasks.len()
        + graph.gitgraph.commits.len()
        + graph.c4.shapes.len()
        + graph.mindmap.nodes.len()
        + graph.pie_slices.len()
        + graph.quadrant.points.len()
        + graph.timeline.events.len()
        + graph.block.as_ref().map_or(0, |block| block.nodes.len());
    let edges = graph.edges.len()
        + graph.c4.rels.len()
        + graph.sequence_notes.len()
        + graph.sequence_frames.len()
        + graph.sequence_activations.len()
        + graph
            .xychart
            .series
            .iter()
            .map(|series| series.values.len())
            .sum::<usize>();
    nodes <= MAX_DIAGRAM_NODES
        && edges <= MAX_DIAGRAM_EDGES
        && graph.subgraphs.len() <= MAX_DIAGRAM_NODES
}

/// Validates that measured diagram dimensions are finite and positive before
/// computing raster scale.
pub(crate) fn valid_diagram_dimensions(width: f32, height: f32) -> Result<(f32, f32)> {
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return Err(Error::DiagramLimit);
    }
    Ok((width.max(1.), height.max(1.)))
}

/// Lays out a Mermaid diagram and rasterizes its SVG at [`DIAGRAM_SCALE`].
fn diagram(source: &str, style: &DiagramStyle, renderer: &SvgRenderer) -> Result<Drawn> {
    use mermaid_rs_renderer as mermaid;
    // The lenient parser, as Mermaid itself accepts participants and nodes
    // a diagram never declared.
    let parsed = mermaid::parse_mermaid(source).map_err(|error| Error::Diagram(error.into()))?;
    if !diagram_within_limits(&parsed.graph) {
        return Err(Error::DiagramLimit);
    }
    let theme = mermaid_theme(style);
    let config = mermaid::LayoutConfig::default();
    let layout = mermaid::compute_layout(&parsed.graph, &theme, &config);
    let size = mermaid::measure_svg_dimensions(&layout, &config, None);
    let (width, height) = valid_diagram_dimensions(size.width, size.height)?;
    let svg = mermaid::render::render_svg_with_dimensions(
        &layout,
        &theme,
        &config,
        Some((width, height)),
    );
    if svg.len() > MAX_DIAGRAM_SVG_BYTES {
        return Err(Error::DiagramLimit);
    }
    let scale = DIAGRAM_SCALE.min(MAX_TEXTURE_SIDE / width.max(height));
    let texture = renderer
        .render_single_frame(svg.as_bytes(), scale)
        .map_err(|error| Error::Raster(Box::new(error)))?;
    Ok(Drawn {
        texture,
        width,
        height,
        baseline: None,
    })
}

enum Phase {
    Queued,
    Running(u64),
    Done,
}

struct Item {
    kind: Kind,
    phase: Phase,
    /// What is drawn now; a diagram keeps its old texture while it redraws.
    shown: Option<Result<Output>>,
    /// Kept for a diagram, which redraws with the theme; an image's bytes
    /// leave with its job.
    source: Option<Source>,
    /// Monotonic admission/finish order for LRU eviction of `Kind::Other`
    /// textures when [`MAX_OTHER_TEXTURE_BYTES`] is reached.
    order: u64,
}

/// The visuals of one chat, by identity.
#[derive(Default)]
pub(crate) struct Visuals {
    items: HashMap<VisualId, Item>,
    /// A preparation pass requests new visuals before it knows which old
    /// ones remain. Stage bounded overflow until retain frees those slots.
    deferred: HashMap<VisualId, Source>,
    other_deferred: HashMap<VisualId, Source>,
    math_bytes: usize,
    other_bytes: usize,
    other_count: usize,
    next_order: u64,
    /// Textures no longer drawn, for the window to drop from the atlas.
    released: Vec<Arc<RenderImage>>,
    // Keep tickets even when a streamed revision forgets its old item: the
    // work is still in flight and must continue to occupy its worker slot.
    running: HashSet<u64>,
    rich_count: usize,
    style: Option<Arc<DiagramStyle>>,
    tickets: u64,
}

impl Visuals {
    /// Asks for a visual; one already known is left as it is.
    pub(crate) fn want(&mut self, id: VisualId, source: Source) {
        if let Some(item) = self.items.get_mut(&id) {
            if item.kind == Kind::Other {
                self.next_order += 1;
                item.order = self.next_order;
            }
            return;
        }
        let kind = source.kind();
        if kind == Kind::Other {
            if self.other_count >= MAX_OTHER_VISUALS {
                if self.other_deferred.len() < MAX_OTHER_VISUALS {
                    self.other_deferred.entry(id).or_insert(source);
                }
                return;
            }
            self.other_count += 1;
        } else {
            if self.rich_count >= MAX_RICH_VISUALS {
                if self.deferred.len() < MAX_RICH_VISUALS {
                    self.deferred.entry(id).or_insert(source);
                }
                return;
            }
            self.rich_count += 1;
        }
        self.next_order += 1;
        self.items.entry(id).or_insert(Item {
            kind,
            phase: Phase::Queued,
            shown: None,
            source: Some(source),
            order: self.next_order,
        });
    }

    /// Forgets the visuals no entry draws any more.
    pub(crate) fn retain(&mut self, live: &HashSet<VisualId>) {
        let released = &mut self.released;
        let math_bytes = &mut self.math_bytes;
        let other_bytes = &mut self.other_bytes;
        let other_count = &mut self.other_count;
        let rich_count = &mut self.rich_count;
        self.items.retain(|id, item| {
            let keep = live.contains(id);
            if !keep {
                if item.kind == Kind::Other {
                    *other_count -= 1;
                } else {
                    *rich_count -= 1;
                }
                if let Some(Ok(drawn)) = item.shown.take() {
                    match item.kind {
                        Kind::Math => {
                            *math_bytes = math_bytes.saturating_sub(drawn.texture_bytes())
                        }
                        Kind::Other => {
                            *other_bytes = other_bytes.saturating_sub(drawn.texture_bytes());
                        }
                        Kind::Code => {}
                    }
                    released.extend(drawn.texture());
                }
            }
            keep
        });
        // Only this pass's live requests are eligible. Anything still over
        // budget stays source; do not retain an unbounded retry backlog.
        for (id, source) in std::mem::take(&mut self.deferred) {
            if live.contains(&id) && self.rich_count < MAX_RICH_VISUALS {
                self.want(id, source);
            }
        }
        for (id, source) in std::mem::take(&mut self.other_deferred) {
            if live.contains(&id) && self.other_count < MAX_OTHER_VISUALS {
                self.want(id, source);
            }
        }
    }

    pub(crate) fn clear(&mut self) {
        self.retain(&HashSet::new());
    }

    /// Whether `id` was asked for, as a web picture is once the user asks.
    pub(crate) fn wants(&self, id: VisualId) -> bool {
        self.items.contains_key(&id)
    }

    pub(crate) fn shown(&self, id: VisualId) -> Shown<'_> {
        match self.items.get(&id).and_then(|item| item.shown.as_ref()) {
            Some(Ok(Output::Image(drawn))) => Shown::Ready(drawn),
            Some(Ok(Output::Code(_))) => Shown::Pending,
            Some(Err(error)) => Shown::Failed(error),
            None => Shown::Pending,
        }
    }

    pub(crate) fn code(&self, id: VisualId) -> Option<&[Vec<super::highlight::Span>]> {
        match self.items.get(&id)?.shown.as_ref()?.as_ref().ok()? {
            Output::Code(spans) => Some(spans),
            Output::Image(_) => None,
        }
    }

    /// The jobs to start now: queued visuals, up to [`MAX_RUNNING`] at once,
    /// with every diagram queued again when the style changed.
    pub(crate) fn jobs(&mut self, style: &DiagramStyle, renderer: &SvgRenderer) -> Vec<Job> {
        if self.style.as_deref() != Some(style) {
            self.style = Some(Arc::new(style.clone()));
            for item in self.items.values_mut() {
                if matches!(item.source, Some(Source::Diagram(_) | Source::Math { .. })) {
                    item.phase = Phase::Queued;
                }
            }
        }
        let Some(style) = self.style.clone() else {
            return Vec::new();
        };
        let running = self.running.len();
        let mut jobs = Vec::new();
        for (id, item) in &mut self.items {
            if running + jobs.len() >= MAX_RUNNING {
                break;
            }
            if !matches!(item.phase, Phase::Queued) {
                continue;
            }
            let work = match item.source.take() {
                Some(Source::Diagram(source)) => {
                    let work = Work::Diagram(source.clone(), style.clone(), renderer.clone());
                    item.source = Some(Source::Diagram(source));
                    work
                }
                Some(Source::Math { source, mode }) => {
                    let work = Work::Math(source.clone(), mode, style.clone());
                    item.source = Some(Source::Math { source, mode });
                    work
                }
                Some(Source::Code { language, source }) => Work::Code(language, source),
                Some(Source::Image(image)) => Work::Image(image),
                Some(Source::Remote(url)) => Work::Remote(url),
                None => continue,
            };
            self.tickets += 1;
            item.phase = Phase::Running(self.tickets);
            self.running.insert(self.tickets);
            jobs.push(Job {
                id: *id,
                ticket: self.tickets,
                work,
            });
        }
        jobs
    }

    /// Takes a job's result; one overtaken by a newer job or a forgotten
    /// visual is dropped. Whether the view changed.
    pub(crate) fn finish(&mut self, id: VisualId, ticket: u64, mut drawn: Result<Output>) -> bool {
        self.running.remove(&ticket);
        let Some((kind, old_bytes)) = self.items.get(&id).and_then(|item| {
            matches!(item.phase, Phase::Running(running) if running == ticket).then(|| {
                let old_bytes = item
                    .shown
                    .as_ref()
                    .and_then(|shown| shown.as_ref().ok())
                    .map_or(0, Output::texture_bytes);
                (item.kind, old_bytes)
            })
        }) else {
            if let Ok(drawn) = drawn {
                self.released.extend(drawn.texture());
            }
            return false;
        };
        let mut drop_source = false;
        match kind {
            Kind::Math => {
                self.math_bytes = self.math_bytes.saturating_sub(old_bytes);
                let new_bytes = drawn.as_ref().map_or(0, Output::texture_bytes);
                if new_bytes > MAX_MATH_TEXTURE_BYTES.saturating_sub(self.math_bytes) {
                    if let Ok(output) = drawn {
                        self.released.extend(output.texture());
                    }
                    drawn = Err(Error::MathLimit);
                    // A cached failure stays source; a theme change must not
                    // restart work that cannot fit and starve other queued jobs.
                    drop_source = true;
                } else {
                    self.math_bytes += new_bytes;
                }
            }
            Kind::Other => {
                self.other_bytes = self.other_bytes.saturating_sub(old_bytes);
                drawn = self.admit_other_texture(id, drawn, &mut drop_source);
            }
            Kind::Code => {}
        }
        self.next_order += 1;
        let order = self.next_order;
        if let Some(item) = self.items.get_mut(&id) {
            if drop_source {
                item.source = None;
            }
            item.phase = Phase::Done;
            item.order = order;
            if let Some(Ok(old)) = item.shown.replace(drawn) {
                self.released.extend(old.texture());
            }
        }
        true
    }

    /// Fits a finished `Kind::Other` texture into [`MAX_OTHER_TEXTURE_BYTES`],
    /// evicting the least-recently-used retained `Kind::Other` textures first
    /// and releasing them to the atlas queue.
    fn admit_other_texture(
        &mut self,
        id: VisualId,
        drawn: Result<Output>,
        drop_source: &mut bool,
    ) -> Result<Output> {
        let new_bytes = drawn.as_ref().map_or(0, Output::texture_bytes);
        if new_bytes > MAX_OTHER_TEXTURE_BYTES {
            if let Ok(output) = drawn {
                self.released.extend(output.texture());
            }
            *drop_source = true;
            return Err(Error::TextureLimit);
        }
        while self.other_bytes.saturating_add(new_bytes) > MAX_OTHER_TEXTURE_BYTES {
            if !self.evict_lru_other(id) {
                if let Ok(output) = drawn {
                    self.released.extend(output.texture());
                }
                *drop_source = true;
                return Err(Error::TextureLimit);
            }
        }
        self.other_bytes += new_bytes;
        drawn
    }

    /// Evicts the least-recently-used retained `Kind::Other` texture other than
    /// `keep`, pushing its GPU texture to `self.released`.
    fn evict_lru_other(&mut self, keep: VisualId) -> bool {
        let victim = self
            .items
            .iter()
            .filter(|(id, item)| {
                **id != keep
                    && item.kind == Kind::Other
                    && matches!(item.shown, Some(Ok(Output::Image(_))))
            })
            .min_by_key(|(_, item)| item.order)
            .map(|(id, _)| *id);
        let Some(victim) = victim else {
            return false;
        };
        if let Some(item) = self.items.get_mut(&victim)
            && let Some(Ok(output)) = item.shown.replace(Err(Error::TextureLimit))
        {
            self.other_bytes = self.other_bytes.saturating_sub(output.texture_bytes());
            self.released.extend(output.texture());
            item.source = None;
            return true;
        }
        false
    }

    /// Textures to drop from the atlas.
    pub(crate) fn take_released(&mut self) -> Vec<Arc<RenderImage>> {
        std::mem::take(&mut self.released)
    }

    #[cfg(test)]
    pub(crate) fn rich_budget(&self) -> (usize, usize) {
        (self.rich_count, self.math_bytes)
    }

    #[cfg(test)]
    pub(crate) fn other_budget(&self) -> (usize, usize) {
        (self.other_count, self.other_bytes)
    }
}
