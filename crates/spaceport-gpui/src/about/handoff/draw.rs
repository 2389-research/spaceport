//! What one frame draws and how it reaches the window: a scene's own pass over
//! the ground a session's palette resolves, the chrome every Vector scene wears
//! at the scene's beat, the resample into the box the stage gives it, and the one
//! channel swap into the byte order GPUI uploads.
//!
//! A frame is drawn at its treatment's own size — Vector's 1600 × 900 samples,
//! or its 800 × 450 reduced raster on a compact stage, and Pixel's 480 × 270
//! pixels — because that is what the two rasters are measured in, and then
//! resampled to the stage: Pixel repeats the nearest sample, so its blocks stay
//! blocks, and Vector averages the samples a texel covers. Doing it here rather
//! than in the window is deliberate: the sampler GPUI asks the GPU for is GPUI's
//! to change, and a Pixel treatment scaled by a filtered sampler is not the
//! treatment the Dev Kit draws.
//!
//! The compact stage is the first step of the PRD's degradation order: a stage
//! too small for 1600 × 900 to show through drops the Vector raster's
//! supersampling before anything else is reduced. The outline, the identity,
//! the chrome, the score strips and the content are the same drawing, drawn
//! once per logical unit instead of twice.
//!
//! Every one of the ten scenes has a pass of its own here: Outer Track, whose
//! globe projection Bounce Test shares; Deep Packet, whose five passes the rest
//! borrow from; Last Exit, Chrome Relay, Bad Sector, Sea of RAM, Burn Rate,
//! Liquid Signal, Sprite Rider and Bounce Test. The ground, the edge scales and
//! the score strips are what every scene wears, and nothing about the picture's
//! journey to the window changes from one of them to the next; the typed catalog
//! is what makes every one of them reachable.

use super::error::Error;
use super::{Destination, Frame, FrameInput, Painted, Scratch};
use crate::about::catalog::Scene;
use crate::about::model::Signal;
use crate::about::render::{
    Rgba, Surface, bounce, burn, edges, exit, liquid, outer, packet, palette::Ink, pixel, relay,
    score, sea, sector, sprite, vector,
};
use crate::about::session::{Ground, Palette, Style, TINT};
use image::RgbaImage;

/// The device width of the stage below which the Vector raster drops its
/// two-fold supersampling. A stage narrower than this is resampled from
/// 1600 × 900 down to a few hundred texels, where the second sample per logical
/// unit adds no detail the stage can show; a large Retina stage keeps the full
/// supersampled raster.
pub(super) const COMPACT_WIDTH: u32 = 800;

/// The size each treatment's raster draws at before it is resampled: Vector's
/// two samples a logical unit over 800 × 450 on a large stage and one sample a
/// unit over the same drawing on a compact one, and Pixel's whole pixels over
/// 480 × 270.
pub(super) fn raster(style: Style, destination: Destination) -> (usize, usize) {
    match style {
        Style::Vector if destination.width < COMPACT_WIDTH => {
            (vector::REDUCED_WIDTH, vector::REDUCED_HEIGHT)
        }
        Style::Vector => (vector::WIDTH, vector::HEIGHT),
        Style::Pixel => (pixel::WIDTH, pixel::HEIGHT),
    }
}

/// The ground the stage paints until the session's first frame arrives.
pub(super) fn ground(scene: Scene, mode: Palette, style: Style, panel: Ground) -> Rgba {
    inks(kit(scene).0, mode, style, panel).ground
}

/// Draws `input`'s frame at `destination` and gives the scratch back with it.
/// The frame is drawn on the treatment's raster for this stage and resampled
/// to the box; a picture that did not come back at the box is a failure the box
/// falls back on rather than a stage that cannot draw.
pub(super) fn frame(
    input: FrameInput,
    destination: Destination,
    scratch: Scratch,
) -> Result<(Frame, Scratch), Error> {
    frame_on(
        input,
        destination,
        raster(input.style, destination),
        scratch,
    )
}

/// Draws `input`'s frame on the raster `raster` names — its treatment's own
/// sizes — at `destination`. The review tests draw one input on both of
/// Vector's rasters at one box, so the compact degradation can be compared
/// against the full drawing itself rather than against a second renderer.
pub(super) fn frame_on(
    input: FrameInput,
    destination: Destination,
    raster: (usize, usize),
    mut scratch: Scratch,
) -> Result<(Frame, Scratch), Error> {
    let (renderer, bpm) = kit(input.scene);
    let inks = inks(renderer, input.palette, input.style, input.ground);
    // The clock is kept in full precision and narrowed here, once.
    let t = input.elapsed as f32;
    let filter = match input.style {
        Style::Vector => Filter::Filtered,
        Style::Pixel => Filter::Nearest,
    };
    let mut painted = scratch.paint(inks.ground, raster);
    let picture = {
        // A scene's own drawing, then the frame every Vector scene wears over
        // it: its edge scales and the score strips at the scene's beat. The
        // strips need the compiled score, which a build without it simply
        // leaves out rather than the whole frame.
        match input.style {
            Style::Vector => {
                vector_pass(
                    painted.surface,
                    renderer,
                    t,
                    input.lettering,
                    &inks,
                    &input.signal,
                );
                if let Ok(pitch) = score::pitch() {
                    edges::edges(painted.surface, renderer, score::beat(t, bpm), &inks, pitch);
                }
            }
            Style::Pixel => pixel_pass(
                &mut painted,
                renderer,
                t,
                input.lettering,
                &inks,
                &input.signal,
            ),
        }
        resample(painted.surface, destination, filter)?
    };
    Ok((
        Frame {
            destination,
            input,
            picture,
        },
        scratch,
    ))
}

/// Draws `input`'s frame, turning a panic in a scene into [`Error::Panicked`].
/// The worker owns nothing of the window, so an unwind here has nothing to
/// unwind into; catching it keeps one drawing's fault from taking the executor
/// or the window down with it and gives the box its fallback instead.
pub(super) fn rendered(
    input: FrameInput,
    destination: Destination,
    scratch: Scratch,
) -> Result<(Frame, Scratch), Error> {
    guarded(|| frame(input, destination, scratch))
}

/// Runs `draw` with a panic turned into [`Error::Panicked`].
pub(super) fn guarded(
    draw: impl FnOnce() -> Result<(Frame, Scratch), Error>,
) -> Result<(Frame, Scratch), Error> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(draw)).map_err(|_| Error::Panicked)?
}

/// The renderer id and tempo `scene` is drawn at, from the catalog: the family
/// its inks come from and the beat its score is read at.
fn kit(scene: Scene) -> (usize, f32) {
    (scene.renderer(), scene.bpm())
}

/// A scene's own Vector pass, by the renderer id its family sits at: every id of
/// `field.c`'s `switch` has one, and the catalog is what makes them all
/// reachable.
fn vector_pass(
    surface: &mut Surface,
    renderer: usize,
    t: f32,
    lettering: bool,
    inks: &Ink,
    signal: &Signal,
) {
    match renderer {
        exit::RENDERER => exit::draw_vector(surface, inks, t, lettering, &signal.receipts),
        relay::RENDERER => relay::draw_vector(surface, inks, t, lettering, &signal.receipts),
        sector::RENDERER => sector::draw_vector(surface, inks, t, lettering, &signal.receipts),
        sea::RENDERER => sea::draw_vector(surface, inks, t, lettering, &signal.receipts),
        burn::RENDERER => burn::draw_vector(surface, inks, t, lettering, &signal.receipts),
        liquid::RENDERER => liquid::draw_vector(surface, inks, t, lettering, &signal.receipts),
        sprite::RENDERER => sprite::draw_vector(surface, inks, t, lettering, &signal.receipts),
        bounce::RENDERER => bounce::draw_vector(surface, inks, t, lettering, &signal.receipts),
        outer::RENDERER => outer::draw_vector(surface, inks, t, lettering, &signal.receipts),
        packet::RENDERER => packet::draw_vector(surface, inks, t, lettering, signal),
        _ => {}
    }
}

/// A scene's own Pixel pass, by the same id. Pixel's chrome is its plate
/// wordmark, which is set at a column and in a hue its own scene chooses.
fn pixel_pass(
    painted: &mut Painted<'_>,
    renderer: usize,
    t: f32,
    lettering: bool,
    inks: &Ink,
    signal: &Signal,
) {
    let Painted {
        nebula,
        plate,
        surface,
    } = painted;
    match renderer {
        exit::RENDERER => exit::draw_pixel(surface, inks, t, lettering, plate, &signal.receipts),
        relay::RENDERER => relay::draw_pixel(surface, inks, t, lettering, plate, &signal.receipts),
        sector::RENDERER => {
            sector::draw_pixel(surface, inks, t, lettering, plate, &signal.receipts)
        }
        sea::RENDERER => sea::draw_pixel(surface, inks, t, lettering, plate, &signal.receipts),
        burn::RENDERER => burn::draw_pixel(surface, inks, t, lettering, plate, &signal.receipts),
        liquid::RENDERER => {
            liquid::draw_pixel(surface, inks, t, lettering, plate, &signal.receipts)
        }
        sprite::RENDERER => {
            sprite::draw_pixel(surface, inks, t, lettering, plate, &signal.receipts)
        }
        bounce::RENDERER => {
            bounce::draw_pixel(surface, inks, t, lettering, plate, &signal.receipts)
        }
        outer::RENDERER => outer::draw_pixel(
            surface,
            inks,
            t,
            lettering,
            plate,
            nebula.get_or_insert_with(outer::Nebula::new),
            &signal.receipts,
        ),
        packet::RENDERER => {
            packet::draw_pixel(surface, inks, t, lettering, plate, &signal.receipts)
        }
        _ => {}
    }
}

/// The inks a scene is drawn in, by the renderer id its family sits at, in the
/// palette the reader chose and on the panel they previewed. The light panel is
/// the display options' local preview: it never changes the document's ground.
fn inks(renderer: usize, mode: Palette, style: Style, panel: Ground) -> Ink {
    Ink::resolve(
        renderer,
        mode,
        panel == Ground::Light,
        style == Style::Pixel,
        TINT,
    )
}

/// How a raster becomes the stage's picture: the treatment's own sampler, so
/// nothing about the drawing depends on a sampler the window chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Filter {
    /// Vector: average the samples a texel covers, and interpolate when a texel
    /// is smaller than a sample.
    Filtered,
    /// Pixel: repeat the nearest sample, so a block stays a block.
    Nearest,
}

/// The raster as the window uploads it, one texel a pixel: BGRA, rows from the
/// top left, alpha opaque. This is the one channel swap.
pub(super) fn resample(
    surface: &Surface,
    destination: Destination,
    filter: Filter,
) -> Result<RgbaImage, Error> {
    let (width, height) = (destination.width as usize, destination.height as usize);
    let bytes = width
        .checked_mul(height)
        .and_then(|texels| texels.checked_mul(4))
        .map(|len| vec![0u8; len])
        .ok_or(Error::Picture)?;
    let mut picture =
        RgbaImage::from_raw(destination.width, destination.height, bytes).ok_or(Error::Picture)?;
    let columns = match filter {
        Filter::Nearest => None,
        Filter::Filtered => Some(taps(surface.width(), width)),
    };
    let rows = match filter {
        Filter::Nearest => None,
        Filter::Filtered => Some(taps(surface.height(), height)),
    };
    let samples = surface.pixels();
    let (across, down) = (
        surface.width() as f32 / destination.width as f32,
        surface.height() as f32 / destination.height as f32,
    );
    for (row, texels) in picture
        .as_flat_samples_mut()
        .samples
        .chunks_mut(width * 4)
        .enumerate()
    {
        for (column, texel) in texels.chunks_mut(4).enumerate() {
            let pixel = match (&columns, &rows) {
                (Some(columns), Some(rows)) => {
                    mix(samples, surface.width(), &columns[column], &rows[row])
                }
                _ => {
                    samples[nearest(down, row, surface.height()) * surface.width()
                        + nearest(across, column, surface.width())]
                }
            };
            texel.copy_from_slice(&[pixel[2], pixel[1], pixel[0], 0xff]);
        }
    }
    Ok(picture)
}

/// The source sample nearest the centre of texel `index`, when `destination`
/// texels span `source` samples.
fn nearest(scale: f32, index: usize, source: usize) -> usize {
    (((index as f32 + 0.5) * scale).floor() as usize).min(source - 1)
}

/// The RGBA pixel `columns` and `rows` average to.
fn mix(samples: &[Rgba], width: usize, columns: &[(usize, f32)], rows: &[(usize, f32)]) -> Rgba {
    let mut mixed = [0f32; 3];
    for (row, down) in rows {
        for (column, across) in columns {
            let pixel = samples[row * width + column];
            let weight = down * across;
            mixed[0] += f32::from(pixel[0]) * weight;
            mixed[1] += f32::from(pixel[1]) * weight;
            mixed[2] += f32::from(pixel[2]) * weight;
        }
    }
    [
        mixed[0].round().clamp(0., 255.) as u8,
        mixed[1].round().clamp(0., 255.) as u8,
        mixed[2].round().clamp(0., 255.) as u8,
        0xff,
    ]
}

/// The source samples each destination texel takes along one axis, and their
/// weights, which sum to one: the samples a texel covers when it is larger than
/// one, and the two it falls between when it is smaller.
pub(super) fn taps(source: usize, destination: usize) -> Vec<Vec<(usize, f32)>> {
    let scale = source as f32 / destination as f32;
    (0..destination)
        .map(|texel| {
            if scale >= 1. {
                covered(source, texel as f32 * scale, scale)
            } else {
                between(source, (texel as f32 + 0.5) * scale - 0.5)
            }
        })
        .collect()
}

/// The share of each source sample the span `scale` wide from `start` takes,
/// normalised so a span that runs past the last sample still sums to one.
fn covered(source: usize, start: f32, scale: f32) -> Vec<(usize, f32)> {
    let end = start + scale;
    let first = (start.max(0.) as usize).min(source - 1);
    let last = (end.ceil() as usize).min(source);
    let mut taps: Vec<(usize, f32)> = (first..last)
        .map(|sample| {
            let from = (sample as f32).max(start);
            let to = ((sample + 1) as f32).min(end);
            (sample, (to - from).max(0.))
        })
        .filter(|(_, weight)| *weight > 0.)
        .collect();
    let total: f32 = taps.iter().map(|(_, weight)| weight).sum();
    if total <= 0. {
        return vec![(first, 1.)];
    }
    for (_, weight) in &mut taps {
        *weight /= total;
    }
    taps
}

/// The two samples `position` falls between, and how far it is from the first.
fn between(source: usize, position: f32) -> Vec<(usize, f32)> {
    let at = position.max(0.);
    let below = (at.floor() as usize).min(source - 1);
    let above = (below + 1).min(source - 1);
    if above == below {
        return vec![(below, 1.)];
    }
    let across = at - below as f32;
    vec![(below, 1. - across), (above, across)]
}
