// ABOUTME: Orrery's shaded globe: the sheet's value noise, the band ramp and the bounded raster store.
// ABOUTME: Data and plain geometry: the raster is a function of D, the dye and the size alone.

//! The globe Orrery paints (PRD §28): a unit sphere's [`shaded_sphere`] read
//! through the sheet's own value noise, terminator lighting and seven-stop band
//! ramp. The ramp is [`bands`], read off the plate's [`Reading`] so Mono and
//! Tinted re-derive the whole globe from the design's tonal values.
//!
//! The raster is cached per window, keyed by everything its pixels depend on —
//! the noise seed `D`, the band ramp, the tilt of `F`'s ring plane and the side
//! it is built at — and by nothing about the orbital phase, so a moving
//! satellite never rebuilds it. The
//! store is charged to [`cache::Budget`] in the raster's own bytes, CPU and GPU
//! alike (MT-02), and [`clear`] empties it.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};

use gpui::RenderImage;
use image::RgbaImage;

use crate::identity::cache::{Budget, Cost};
use crate::identity::orrery::{Seed, tilt};
use crate::identity::palette::{self, Reading};

/// The sphere raster's device scale, and the longest side it is built at: 2×
/// the largest globe is 160 px, and the cache holds no larger.
const DEVICE_SCALE: f32 = 2.;
pub(crate) const MAX_SIDE: u16 = 160;

/// The dye mixed into these stops is black and white, as the sheet mixes them.
const BLACK: u32 = 0x000000;
const WHITE: u32 = 0xffffff;

/// The value noise's lattice: 256 × 256 entries, as the sheet indexes it.
const LATTICE: usize = 256 * 256;

/// The shading ramp's stops: six steps between seven stops (PRD §28).
pub(super) const BANDS: usize = 7;

/// The seven stops the sphere's shading ramps through, from the unlit limb to
/// the lit one: the unlit stop is the plate's own stock (the design's `deep`)
/// mixed half way to black, then the stock, the second ink, the dye, the soft
/// ink, the soft ink mixed three quarters to white, and white — read off the
/// plate's own [`Reading`] so Mono and Tinted re-derive the whole globe
/// (PRD §28).
pub(crate) fn bands(reading: Reading) -> [u32; BANDS] {
    [
        palette::blend(reading.stock, BLACK, 0.5),
        reading.stock,
        reading.contour,
        reading.mark,
        reading.edge,
        palette::blend(reading.edge, WHITE, 0.77),
        WHITE,
    ]
}

/// The side of the sphere raster for a globe of `radius` logical pixels: 2× the
/// disc, no larger than [`MAX_SIDE`].
pub(crate) fn side(radius: f32) -> u16 {
    let side = (radius * 2. * DEVICE_SCALE).round();
    if !side.is_finite() || side < 1. {
        return 1;
    }
    (side as u32).min(u32::from(MAX_SIDE)) as u16
}

/// Smoothstep, `x * x * (3 - 2x)`, which the value noise interpolates with
/// (PRD §28).
fn fade(x: f32) -> f32 {
    x * x * (3. - 2. * x)
}

/// The value noise's lattice, `LATTICE` values from the generator (PRD §28).
fn lattice(seed: &mut Seed) -> Vec<f32> {
    (0..LATTICE).map(|_| seed.next()).collect()
}

/// Value noise at `(x, y)`: the lattice bilinearly interpolated with [`fade`],
/// reading it modulo 256 in both axes (PRD §28).
fn noise(lattice: &[f32], x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let (u, v) = (fade(x - x.floor()), fade(y - y.floor()));
    let at = |x: i32, y: i32| lattice[((x & 255) as usize) | (((y & 255) as usize) << 8)];
    let top = at(i, j) + (at(i + 1, j) - at(i, j)) * u;
    let bottom = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * u;
    top + (bottom - top) * v
}

/// `a` mixed `t` of the way to `b`, channel by channel (PRD §28).
fn mix(a: u32, b: u32, t: f32) -> [u8; 3] {
    let channel = |shift: u32| {
        let a = ((a >> shift) & 255) as f32;
        let b = ((b >> shift) & 255) as f32;
        (a + (b - a) * t).clamp(0., 255.) as u8
    };
    [channel(16), channel(8), channel(0)]
}

/// The shaded sphere (PRD §28): a `side` × `side` raster of the sheet's globe,
/// in RGBA with a transparent rim — the sphere's own disc is what is drawn, and
/// the window's channels are the caller's swap. The raster turns with `form`'s
/// tilt, as the sheet rotates the whole drawing before blitting the globe, so
/// the lit side sits where the tilted ring plane puts it.
pub(crate) fn shaded_sphere(side: u32, detail: u32, bands: [u32; BANDS], form: u8) -> RgbaImage {
    let mut seed = Seed::of(detail);
    let lattice = lattice(&mut seed);
    let half = side as f32 / 2.;
    let (sin, cos) = tilt(form).sin_cos();
    let mut pixels = RgbaImage::new(side, side);
    for j in 0..side {
        for i in 0..side {
            let x = (i as f32 + 0.5) / half - 1.;
            let y = (j as f32 + 0.5) / half - 1.;
            let disc = 1. - x * x - y * y;
            if disc < 0. {
                continue;
            }
            let z = disc.sqrt();
            // Sample the sphere at the point the rotated blit would read here:
            // the raster turns by `tilt`, so the pixel reads the sphere turned
            // back by the same angle.
            let [red, green, blue] = shade(
                &lattice,
                &mut seed,
                bands,
                [x * cos + y * sin, -x * sin + y * cos, z],
            );
            pixels.put_pixel(i, j, image::Rgba([red, green, blue, 255]));
        }
    }
    pixels
}

/// One pixel of the sphere at `(x, y, z)` of its own unit sphere: the sheet's
/// noise, its terminator lighting and the band ramp `bands` (PRD §28).
fn shade(lattice: &[f32], seed: &mut Seed, bands: [u32; BANDS], point: [f32; 3]) -> [u8; 3] {
    let [x, y, z] = point;
    let u = x.atan2(z);
    let latitude = y.asin();
    let height = 10. * noise(lattice, 2. * u, 4. * latitude)
        + 3. * noise(lattice, 5. * u, 10. * latitude)
        + noise(lattice, 19. * u, 19. * latitude);
    let v = latitude * 17. + height * 0.75 + 2. * u;
    let grain = 0.43 * noise(lattice, 4. * u, v)
        + 0.27 * noise(lattice, 9. * u, 3. * v)
        + 0.2 * noise(lattice, 20. * u, 8. * v)
        + 0.1 * seed.next();
    let lum = -0.52 * x - 0.68 * y + 0.45 * z;
    let light = lum.max(0.);
    let rim = (1. - z).powi(3);
    let t =
        (0.36 + grain * 0.6 + light.powf(0.65) * (1.4 + grain * 3.9) + rim * 3.7 + light.powi(6))
            .clamp(0., 5.999);
    let stop = (t.floor() as usize).min(BANDS - 2);
    mix(bands[stop], bands[stop + 1], t - stop as f32)
}

/// What one cached sphere is: the noise seed, the band ramp, the tilt its
/// shading turns with and the raster's side. Every pixel the sphere draws
/// depends on these and nothing about the orbital phase does, so a moving
/// satellite never rebuilds it (PRD §28).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Sphere {
    /// The plate's seven band stops.
    pub(crate) bands: [u32; BANDS],
    /// `D`, the noise seed.
    pub(crate) detail: u32,
    /// `F`, the tilt the sphere's shading turns with.
    pub(crate) form: u8,
    /// The raster's side in pixels.
    pub(crate) side: u16,
}

/// The process's sphere store: one for every thread, because the raster is
/// built on the background executor and painted on the UI thread.
fn spheres() -> &'static Mutex<Spheres> {
    static SPHERES: OnceLock<Mutex<Spheres>> = OnceLock::new();
    SPHERES.get_or_init(|| Mutex::new(Spheres::default()))
}

/// The spheres the windows hold: the budget they are charged to, and the
/// spheres themselves.
#[derive(Default)]
struct Spheres {
    /// Which window holds what, and what it costs.
    budget: Budget<Sphere>,
    /// The rasters being built off the UI thread right now, so one raster is
    /// built once however many frames see it missing.
    building: HashSet<(u64, Sphere)>,
    /// The spheres themselves, by the window that paints them and their key.
    held: HashMap<(u64, Sphere), Arc<RenderImage>>,
}

/// Whether this call starts the build of `key` for `window`, answering `false`
/// when the sphere is held already or another frame is building it: the window
/// claims a raster before handing it to the background executor, so a missing
/// raster is built once and not once per frame that misses it.
pub(crate) fn claim(window: u64, key: Sphere) -> bool {
    let mut spheres = spheres().lock().unwrap_or_else(|held| held.into_inner());
    if spheres.held.contains_key(&(window, key)) {
        return false;
    }
    spheres.building.insert((window, key))
}

/// Ends the claim [`claim`] took, once the build has landed or failed: a later
/// miss of the same key may claim it again.
pub(crate) fn release(window: u64, key: Sphere) {
    spheres()
        .lock()
        .unwrap_or_else(|held| held.into_inner())
        .building
        .remove(&(window, key));
}

/// The sphere held for `window` and `key`, if one is: touches it so the cache
/// keeps what the window paints, and builds nothing. A paint callback renders
/// from prepared state only (MT-02), so a miss answers `None` and [`build`] is
/// what fills it, off the UI thread.
pub(crate) fn cached(window: u64, key: Sphere) -> Option<Arc<RenderImage>> {
    let mut spheres = spheres().lock().unwrap_or_else(|held| held.into_inner());
    if spheres.budget.touch(window, &key) {
        return spheres.held.get(&(window, key)).cloned();
    }
    None
}

/// Builds `key`'s raster from the sheet's formula and holds it for `window`
/// while both of [`super::cache`]'s ceilings allow it (PRD §28, MT-02): what
/// the background executor runs for the miss [`cached`] answered.
///
/// The build ends the claim [`claim`] took itself, however it ends — normally
/// or by unwinding — so no caller has to, and a build that dies never leaves
/// the key in `building` for good. That is what keeps a window's orb from
/// staying the flat disc forever.
pub(crate) fn build(window: u64, key: Sphere) -> Arc<RenderImage> {
    struct Claimed(u64, Sphere);
    impl Drop for Claimed {
        fn drop(&mut self) {
            release(self.0, self.1);
        }
    }
    // Declared before the lock below, so the lock is released first: `Drop`
    // runs in reverse order of declaration and `release` takes the lock again.
    let _claimed = Claimed(window, key);
    let built = Arc::new(texture(shaded_sphere(
        u32::from(key.side),
        key.detail,
        key.bands,
        key.form,
    )));
    let mut spheres = spheres().lock().unwrap_or_else(|held| held.into_inner());
    let charged = spheres.budget.charge(window, key, cost(key));
    for (window, gone) in charged.dropped {
        spheres.held.remove(&(window, gone));
    }
    if charged.held {
        spheres.held.insert((window, key), built.clone());
    }
    built
}

/// The shaded sphere for `window`: the one held, or one built now. A window
/// paints through [`cached`] and fills a miss through [`build`]; this one-step
/// form is what a test asks for.
#[cfg(test)]
pub(crate) fn raster(window: u64, key: Sphere) -> Arc<RenderImage> {
    cached(window, key).unwrap_or_else(|| build(window, key))
}

/// What holding one sphere costs: the raster's own buffer and the texture the
/// renderer holds of it.
fn cost(key: Sphere) -> Cost {
    let bytes = u64::from(key.side) * u64::from(key.side) * 4;
    Cost {
        cpu: bytes,
        gpu: bytes,
    }
}

/// The raster as the window uploads it: GPUI keeps pictures as BGRA, so the swap
/// happens once here.
fn texture(mut pixels: RgbaImage) -> RenderImage {
    for pixel in pixels.as_chunks_mut::<4>().0.iter_mut() {
        pixel.swap(0, 2);
    }
    RenderImage::new(vec![image::Frame::new(pixels)])
}

/// Forgets every sphere `window` holds and every claim it has in flight, so a
/// test starts its own window's store from nothing without clearing another
/// window's rasters (which a test running beside it may be painting).
#[cfg(test)]
pub(crate) fn clear_window(window: u64) {
    let mut spheres = spheres().lock().unwrap_or_else(|held| held.into_inner());
    spheres.budget.forget(window);
    spheres.held.retain(|(held, _), _| *held != window);
    spheres.building.retain(|(held, _)| *held != window);
}

/// Whether a build of `key` for `window` is in flight: the claim [`claim`]
/// took that no [`release`] has ended yet.
#[cfg(test)]
pub(crate) fn building(window: u64, key: Sphere) -> bool {
    spheres()
        .lock()
        .unwrap_or_else(|held| held.into_inner())
        .building
        .contains(&(window, key))
}

/// How many spheres the store holds for `window`: what one window's entry
/// ceiling (`cache::ENTRIES`) is counted against.
#[cfg(test)]
pub(crate) fn held_for(window: u64) -> usize {
    spheres()
        .lock()
        .unwrap_or_else(|held| held.into_inner())
        .held
        .keys()
        .filter(|(held, _)| *held == window)
        .count()
}
