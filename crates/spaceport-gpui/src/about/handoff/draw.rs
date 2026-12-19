//! What one frame draws and how it reaches the window: a scene's own pass over
//! the ground a session's palette resolves, the chrome every Vector scene wears
//! at the scene's beat, the resample into the box the stage gives it, and the one
//! channel swap into the byte order GPUI uploads.
//!
//! A frame is drawn at its treatment's own size — Vector's 1600 × 900 samples,
//! Pixel's 480 × 270 pixels — because that is what the two rasters are measured
//! in, and then resampled to the stage: Pixel repeats the nearest sample, so its
//! blocks stay blocks, and Vector averages the samples a texel covers. Doing it
//! here rather than in the window is deliberate: the sampler GPUI asks the GPU
//! for is GPUI's to change, and a Pixel treatment scaled by a filtered sampler
//! is not the treatment the Dev Kit draws.
//!
//! Every one of the ten scenes has a pass of its own here: Outer Track, whose
//! globe projection Bounce Test shares; Deep Packet, whose five passes the rest
//! borrow from; Last Exit, Chrome Relay, Bad Sector, Sea of RAM, Burn Rate,
//! Liquid Signal, Sprite Rider and Bounce Test. The ground, the edge scales and
//! the score strips are what every scene wears, and nothing about the picture's
//! journey to the window changes from one of them to the next; the typed catalog
//! of slice 4 is what makes every one of them reachable.

use super::{Destination, Frame, FrameInput, Painted, Scratch};
use crate::about::render::{
    Rgba, Surface, bounce, burn, edges, exit, liquid, mask, outer, packet, palette::Ink, pixel,
    relay, score, sea, sector, sprite, vector,
};
use crate::about::session::{Palette, Scene, Style};
use image::RgbaImage;

/// The colour the Tint palette reduces to until the display options offer the
/// reader a swatch (slice 4): the kit's own neutral white, the colour its lift
/// mixes a dark tint toward.
const TINT: u32 = 0xf8_f8_f8;

/// The size each treatment's raster draws at before it is resampled: Vector's
/// two samples a logical unit over 800 × 450, and Pixel's whole pixels over
/// 480 × 270.
pub(super) fn raster(style: Style) -> (usize, usize) {
    match style {
        Style::Vector => (vector::WIDTH, vector::HEIGHT),
        Style::Pixel => (pixel::WIDTH, pixel::HEIGHT),
    }
}

/// The ground the stage paints until the session's first frame arrives.
pub(super) fn ground(scene: Scene, mode: Palette, style: Style) -> Rgba {
    inks(kit(scene).0, mode, style).ground
}

/// Draws `input`'s frame at `destination` and gives the scratch back with it.
pub(super) fn frame(
    input: FrameInput,
    destination: Destination,
    mut scratch: Scratch,
) -> (Frame, Scratch) {
    let (renderer, bpm) = kit(input.scene);
    let inks = inks(renderer, input.palette, input.style);
    // The clock is kept in full precision and narrowed here, once.
    let t = input.elapsed as f32;
    let filter = match input.style {
        Style::Vector => Filter::Filtered,
        Style::Pixel => Filter::Nearest,
    };
    let picture = {
        let Painted {
            nebula,
            plate,
            surface,
        } = scratch.paint(input.style, inks.ground);
        // A scene's own drawing, then the frame every Vector scene wears over
        // it: its edge scales and the score strips at the scene's beat. The
        // strips need the compiled score, which a build without it simply
        // leaves out rather than the whole frame.
        match input.style {
            Style::Vector => {
                vector_pass(surface, renderer, t, input.lettering, &inks);
                if let Ok(pitch) = score::pitch() {
                    edges::edges(surface, renderer, score::beat(t, bpm), &inks, pitch);
                }
            }
            Style::Pixel => pixel_pass(surface, renderer, t, input.lettering, &inks, plate, nebula),
        }
        resample(surface, destination, filter)
    };
    (
        Frame {
            destination,
            input,
            picture,
        },
        scratch,
    )
}

/// The kit's renderer id and tempo for `scene`: the family its inks come from
/// and the beat its score is read at. The Dev Kit's `spec/scenes.json` lists its
/// scenes in picker order while a scene is drawn by its renderer id, so scene 01
/// is renderer 9; `field.c`'s `bpm[]` reads 116 for it. The typed scene catalog
/// of slice 4 takes this over.
fn kit(scene: Scene) -> (usize, f32) {
    match scene {
        Scene::OuterTrack => (9, 116.),
    }
}

/// A scene's own Vector pass, by the renderer id its family sits at: every id of
/// `field.c`'s `switch` has one, and the catalog of slice 4 is what makes them
/// all reachable.
fn vector_pass(surface: &mut Surface, renderer: usize, t: f32, lettering: bool, inks: &Ink) {
    match renderer {
        exit::RENDERER => exit::draw_vector(surface, inks, t, lettering),
        relay::RENDERER => relay::draw_vector(surface, inks, t, lettering),
        sector::RENDERER => sector::draw_vector(surface, inks, t, lettering),
        sea::RENDERER => sea::draw_vector(surface, inks, t, lettering),
        burn::RENDERER => burn::draw_vector(surface, inks, t, lettering),
        liquid::RENDERER => liquid::draw_vector(surface, inks, t, lettering),
        sprite::RENDERER => sprite::draw_vector(surface, inks, t, lettering),
        bounce::RENDERER => bounce::draw_vector(surface, inks, t, lettering),
        outer::RENDERER => outer::draw_vector(surface, inks, t, lettering),
        packet::RENDERER => packet::draw_vector(surface, inks, t, lettering),
        _ => {}
    }
}

/// A scene's own Pixel pass, by the same id. Pixel's chrome is its plate
/// wordmark, which is set at a column and in a hue its own scene chooses.
fn pixel_pass(
    surface: &mut Surface,
    renderer: usize,
    t: f32,
    lettering: bool,
    inks: &Ink,
    plate: &mut mask::Cache,
    nebula: &mut Option<outer::Nebula>,
) {
    match renderer {
        exit::RENDERER => exit::draw_pixel(surface, inks, t, lettering, plate),
        relay::RENDERER => relay::draw_pixel(surface, inks, t, lettering, plate),
        sector::RENDERER => sector::draw_pixel(surface, inks, t, lettering, plate),
        sea::RENDERER => sea::draw_pixel(surface, inks, t, lettering, plate),
        burn::RENDERER => burn::draw_pixel(surface, inks, t, lettering, plate),
        liquid::RENDERER => liquid::draw_pixel(surface, inks, t, lettering, plate),
        sprite::RENDERER => sprite::draw_pixel(surface, inks, t, lettering, plate),
        bounce::RENDERER => bounce::draw_pixel(surface, inks, t, lettering, plate),
        outer::RENDERER => outer::draw_pixel(
            surface,
            inks,
            t,
            lettering,
            plate,
            nebula.get_or_insert_with(outer::Nebula::new),
        ),
        packet::RENDERER => packet::draw_pixel(surface, inks, t, lettering, plate),
        _ => {}
    }
}

/// The inks a scene is drawn in, by the renderer id its family sits at. The
/// light stage is a display option of slice 4, so every frame this slice draws
/// is the dark one.
fn inks(renderer: usize, mode: Palette, style: Style) -> Ink {
    Ink::resolve(renderer, mode, false, style == Style::Pixel, TINT)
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
pub(super) fn resample(surface: &Surface, destination: Destination, filter: Filter) -> RgbaImage {
    let (width, height) = (destination.width as usize, destination.height as usize);
    let mut picture = RgbaImage::new(destination.width, destination.height);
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
    picture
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
