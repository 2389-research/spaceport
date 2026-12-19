//! disk.c's chrome plate: the nine-letter stencil, expanded into a plate and
//! outlined at three distances, drawn over the Pixel scene as one wordmark.
//!
//! A letter is seven bits a row and seven rows tall. Each bit is expanded into
//! a 5 × 6 block of samples, giving a 35 × 42 glyph whose corners are mitred —
//! cut back only on outside corners, so a crossbar keeps the edge it shares
//! with its stem — and which is then sheared as it lands on the plate. The
//! first and last letters reach further out at their terminals, framing the
//! mark.
//!
//! Three outlines are measured around the plate, so one build of the artwork
//! answers every sample a frame draws: the plate's own dark edge, the lit rim
//! two samples out, and the drop shadow's far line three out. That build is the
//! whole of the per-artwork work, and it is kept until the artwork changes — a
//! repeat frame reuses it instead of measuring 25,200 samples again.
//!
//! The drawing itself is the chrome: a band of white through blue over warm
//! cream, a bevel struck from the plate's own edges, the scene's hue below the
//! band, a highlight that sweeps across once every few seconds, and seven
//! glints timed off the clock.

use super::palette::rgb;
use super::pixel;
use super::{Rgba, Surface, blend, math, phase};

/// The stencil's nine letters, seven bits a row and seven rows each, as disk.c
/// carries them: bit 6 is the leftmost of the seven columns.
pub(in crate::about) const ARTWORK: Artwork = [
    [127, 96, 96, 127, 3, 3, 127],
    [127, 99, 99, 127, 96, 96, 96],
    [127, 99, 99, 127, 99, 99, 99],
    [127, 96, 96, 96, 96, 96, 127],
    [127, 96, 96, 126, 96, 96, 127],
    [127, 99, 99, 127, 96, 96, 96],
    [127, 99, 99, 99, 99, 99, 127],
    [127, 99, 99, 127, 120, 108, 102],
    [127, 127, 12, 12, 12, 12, 12],
];

/// The stencil a mask is built from.
pub(in crate::about) type Artwork = [[u8; 7]; 9];

/// The plate's size in samples, three samples of room on each side of the
/// artwork, and the column it is drawn from.
pub(in crate::about) const WIDTH: usize = 420;
pub(in crate::about) const HEIGHT: usize = 60;
pub(in crate::about) const LEFT: i32 = 34;

/// The column each scene's plate starts at, by renderer id.
const BASE: [i32; 10] = [90, 17, 192, 22, 163, 91, 15, 182, 16, 183];
/// The hue each scene's plate is drawn in, by renderer id.
const HUE: [u32; 10] = [
    0xff309c, 0x16cbff, 0x7aff2b, 0xff9260, 0xff4220, 0x25fbd5, 0xff388e, 0xc958ff, 0xff3058,
    0xff973d,
];
/// The band the face's chrome runs through, white to blue and back.
const BAND: [u32; 7] = [
    0xffffff, 0xb4eaff, 0x5390de, 0x344787, 0xd7fbff, 0xffffff, 0xffffff,
];
/// Where the seven glints sit along the plate, by column.
const GLINTS: [i32; 7] = [45, 125, 169, 223, 292, 329, 363];

/// The bevel's lit edge, and what the sweeping highlight mixes toward.
const WHITE: Rgba = [0xff, 0xff, 0xff, 0xff];
/// The dark behind the plate, and the line its edge is drawn in.
const SHADOW: Rgba = rgb(0x0a051d);
/// The rim's colour above the plate's middle; below it the rim takes the hue.
const RIM: Rgba = rgb(0xa6e5ff);

/// What one sample of the plate is: disk.c's `layer`, where the plate, its
/// three outlines and the clear ground are five distinct roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::about) enum Sample {
    /// Far enough out to show the ground, but the shadow may still reach it.
    Clear,
    /// One sample out: the plate's dark edge.
    Edge,
    /// The stencil itself.
    Face,
    /// Three samples out: the far line of the drop shadow.
    Outline,
    /// Two samples out: the lit rim.
    Rim,
}

/// A built mask: the plate and the three outlines measured around it.
#[derive(Debug)]
pub(in crate::about) struct Mask {
    samples: Vec<Sample>,
}

impl Mask {
    /// The role of the sample at `x`, `y` of the plate. Off the plate is clear,
    /// so a neighbour lookup needs no bounds of its own.
    pub(in crate::about) fn sample(&self, x: i32, y: i32) -> Sample {
        let Ok(x) = usize::try_from(x) else {
            return Sample::Clear;
        };
        let Ok(y) = usize::try_from(y) else {
            return Sample::Clear;
        };
        if x >= WIDTH || y >= HEIGHT {
            return Sample::Clear;
        }
        self.samples[y * WIDTH + x]
    }

    /// Whether the stencil itself covers `x`, `y`.
    fn face(&self, x: i32, y: i32) -> bool {
        self.sample(x, y) == Sample::Face
    }

    /// Whether the plate reaches within two samples of `x`, `y`.
    fn reaches(&self, x: i32, y: i32) -> bool {
        matches!(self.sample(x, y), Sample::Face | Sample::Edge | Sample::Rim)
    }
}

/// Whether a frame had to build the mask again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::about) enum Rebuild {
    /// The artwork changed, so the mask was measured afresh.
    Rebuilt,
    /// The artwork was the one already held.
    Reused,
}

/// The mask of the artwork last drawn, kept between frames.
#[derive(Debug)]
pub(in crate::about) struct Cache {
    artwork: Artwork,
    mask: Mask,
}

impl Cache {
    /// A cache holding `artwork`'s mask, which is the one build it does before
    /// the first frame.
    pub(in crate::about) fn new(artwork: &Artwork) -> Self {
        Self {
            artwork: *artwork,
            mask: build(artwork),
        }
    }

    /// The mask of `artwork`, built again only when the artwork it holds is a
    /// different one.
    pub(in crate::about) fn mask(&mut self, artwork: &Artwork) -> (&Mask, Rebuild) {
        if self.artwork != *artwork {
            self.artwork = *artwork;
            self.mask = build(artwork);
            return (&self.mask, Rebuild::Rebuilt);
        }
        (&self.mask, Rebuild::Reused)
    }
}

/// The plate and its outlines for `artwork`: disk.c's `plate` and its `stamp`.
fn build(artwork: &Artwork) -> Mask {
    let mut plate = vec![false; WIDTH * HEIGHT];
    for (line, rows) in artwork.iter().enumerate() {
        for y in 0..42 {
            for x in 0..35 {
                if (rows[y / 6] >> (6 - x / 5)) & 1 == 0 {
                    continue;
                }
                if mitred(line, x, y) {
                    continue;
                }
                let at = 21 + 40 * line + x + (41 - y) * 2 / 5;
                let down = 5 + y;
                // Longer terminal strokes frame the whole mark.
                if line == 0 && y >= 36 {
                    for reach in 1..18 {
                        plate[down * WIDTH + at - reach] = true;
                    }
                }
                if line == 8 && y < 6 {
                    for reach in 1..18 {
                        plate[down * WIDTH + at + reach] = true;
                    }
                }
                plate[down * WIDTH + at] = true;
            }
        }
    }
    let mut samples = vec![Sample::Clear; WIDTH * HEIGHT];
    for y in 3..HEIGHT - 3 {
        for x in 3..WIDTH - 3 {
            let at = y * WIDTH + x;
            samples[at] = if plate[at] {
                Sample::Face
            } else if stamp(&plate, at, 1) {
                Sample::Edge
            } else if stamp(&plate, at, 2) {
                Sample::Rim
            } else if stamp(&plate, at, 3) {
                Sample::Outline
            } else {
                Sample::Clear
            };
        }
    }
    Mask { samples }
}

/// Whether the raised block at `x`, `y` of letter `line` is cut back. Only
/// outside corners are mitred, so a crossbar keeps the edge it shares with its
/// stem.
fn mitred(line: usize, x: usize, y: usize) -> bool {
    let (x, y) = (x as i32, y as i32);
    let bottom_left = matches!(line, 0 | 2 | 3 | 6);
    let bottom_right = matches!(line, 1 | 2 | 5 | 6 | 7);
    let top_left = matches!(line, 3 | 6);
    let top_right = matches!(line, 0 | 6);
    let stem_right = matches!(line, 1 | 5 | 7);
    (x + y < 6 && bottom_left)
        || (34 - x + y < 6 && bottom_right)
        || (x + 41 - y < 6 && top_left)
        || (34 - x + 41 - y < 6 && top_right)
        || (34 - x + 23 - y < 5 && y < 24 && stem_right)
        || (x + 23 - y < 5 && y < 24 && line == 0)
        || (34 - x + y - 18 < 5 && y >= 18 && line == 0)
}

/// Whether a raised sample lies within radius `r` of `at`: disk.c's `stamp`.
fn stamp(plate: &[bool], at: usize, r: i32) -> bool {
    for down in -r..=r {
        for across in -r..=r {
            if across * across + down * down > r * r + 1 {
                continue;
            }
            let near = at as i64 + i64::from(down) * WIDTH as i64 + i64::from(across);
            let Ok(near) = usize::try_from(near) else {
                continue;
            };
            if plate.get(near) == Some(&true) {
                return true;
            }
        }
    }
    false
}

/// The colours one scene's plate is drawn from.
struct Chrome {
    band: [Rgba; 7],
    ground: [Rgba; 4],
    hue: Rgba,
    shade: Rgba,
}

impl Chrome {
    /// The plate `scene` draws, on the same family as the rest of the Pixel
    /// drawing: the band's chrome over warm cream, shaded by the scene's hue.
    fn scene(scene: usize) -> Self {
        let hue = rgb(HUE[scene]);
        let shade = blend(rgb(0x100528), hue, 0.3);
        Self {
            band: BAND.map(rgb),
            ground: [rgb(0x241140), shade, hue, rgb(0xfff3ce)],
            hue,
            shade,
        }
    }
}

/// The colour of the sample at `x`, `y` at `t`, or `None` where the artwork
/// leaves the ground showing.
fn colour(mask: &Mask, chrome: &Chrome, x: i32, y: i32, t: f32) -> Option<Rgba> {
    match mask.sample(x, y) {
        Sample::Face => {
            // The band rises through the face with the clock, and the scene's
            // hue takes over below it.
            let up = y as f32 - 5. + 1.24 * phase::s(x as f32 * 0.038 + t * 2.);
            let mut colour = if up < 20. {
                pixel::ramp(&chrome.band, up / 19.)
            } else {
                pixel::ramp(&chrome.ground, (up - 20.) / 21.)
            };
            if y % 3 == 1 && up > 21. {
                colour = blend(colour, chrome.shade, 0.29);
            }
            // The bevel: a lit top and left, a shaded bottom and right.
            if !mask.face(x, y - 1) || !mask.face(x - 1, y) {
                colour = WHITE;
            } else if !mask.face(x, y + 1) || !mask.face(x + 1, y) {
                colour = blend(colour, chrome.shade, 0.72);
            }
            let shine = math::clamp(
                1. - (x as f32 + y as f32 * 0.57 - math::phase(t * 0.27) * 648. + 100.).abs()
                    * 0.054,
            );
            Some(blend(colour, WHITE, shine * 0.9))
        }
        Sample::Rim => Some(if y < 25 { RIM } else { chrome.hue }),
        Sample::Edge | Sample::Outline => Some(SHADOW),
        Sample::Clear => {
            // The plate casts a shadow up and to the left of itself, one line
            // dark and one the scene's shade.
            if y >= 11 && mask.sample(x + 3, y - 7) != Sample::Clear {
                Some(rgb(0x0c031e))
            } else if y >= 8 && mask.reaches(x + 2, y - 4) {
                Some(chrome.shade)
            } else {
                None
            }
        }
    }
}

/// The chrome plate at `scene`'s base row, at `t`, painted into the Pixel
/// surface, and whether the mask had to be built for it.
pub(in crate::about) fn draw(
    surface: &mut Surface,
    cache: &mut Cache,
    artwork: &Artwork,
    scene: usize,
    t: f32,
) -> Rebuild {
    let (mask, rebuilt) = cache.mask(artwork);
    let scene = if scene < BASE.len() { scene } else { 0 };
    let base = BASE[scene];
    let chrome = Chrome::scene(scene);
    let hue = chrome.hue;
    for y in 3..HEIGHT as i32 - 3 {
        for x in 3..WIDTH as i32 - 3 {
            if let Some(drawn) = colour(mask, &chrome, x, y, t) {
                pixel::dot(surface, x + LEFT, base + y, drawn);
            }
        }
    }
    for (index, at) in GLINTS.iter().enumerate() {
        let reach = math::clamp(4. * phase::s(t * 3.4 + index as f32 * 16.5) - 3.);
        if reach <= 0. {
            continue;
        }
        let x = at + LEFT;
        let y = base + if index % 2 == 1 { 45 } else { 5 };
        let span = (10. * reach) as i32;
        for along in -span..=span {
            let lit = blend(hue, WHITE, 1. - along.abs() as f32 / 11.);
            pixel::dot(surface, x + along, y, lit);
            pixel::dot(surface, x, y + along, lit);
            pixel::dot(surface, x + along / 2, y + along / 2, lit);
        }
    }
    rebuilt
}
