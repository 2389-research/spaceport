//! The residue the two rails that have a paragraph draw: the marks appear only
//! where the model put them, on both of a receiver's treatments, and the name and
//! the plate are drawn over them.

use super::*;
use crate::about::Scene;
use crate::about::model::{Mode, Model, Point, Receipts, Sample, Seed};
use crate::about::render::glyphs::{self, Lettering};
use crate::about::render::mask::{ARTWORK, Cache};
use crate::about::render::palette::Ink;
use crate::about::render::{liquid, relay};
use crate::about::session::Palette;

/// The reader's tint, which a Full color scene resolves without reading it.
const TINT: u32 = 0x95_d9_cd;

/// The seed the kit's goldens pin.
const SEED: u32 = 0x2389;

/// The two receivers B1 maps so far.
const RECEIVERS: [Scene; 2] = [Scene::ChromeRelay, Scene::LiquidSignal];

/// The instant these frames are drawn at: past the arrival, so every mark has
/// settled on the geometry it quantized to, and at the receiving scene's own clock,
/// which is the model's age since the switch.
const T: f32 = 1.2;

/// How far a mark may reach from where the model put it: the dot's radius, the
/// stroke's length and the antialiasing at both ends.
const REACH: f32 = 8.;

/// The points a committed switch out of Deep Packet carries, spread over the art.
fn geometry() -> Vec<Sample> {
    [
        (0.1, 0.2, 0),
        (0.3, 0.4, 1),
        (0.35, 0.55, 2),
        (0.5, 0.5, 3),
        (0.72, 0.62, 1),
        (0.9, 0.8, 0),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (x, y, channel))| Sample {
        channel,
        feature: index as u32,
        point: Point { x, y },
        tangent: 0.35 * index as f32,
    })
    .collect()
}

/// The residue `scene` draws after a switch that carried `geometry` into it.
fn receipts(scene: Scene) -> Receipts {
    let mut model = Model::new(Mode::Generative(Seed::fixed(SEED)), false);
    model.advance(0.5);
    model.present(&geometry());
    model.leave(Scene::DeepPacket);
    model.advance(f64::from(T));
    model.receipts(scene, T)
}

/// The residue `scene` draws after a run that never left it: nothing at all.
fn unswitched(scene: Scene) -> Receipts {
    let mut model = Model::new(Mode::Generative(Seed::fixed(SEED)), false);
    model.advance(0.5);
    model.present(&geometry());
    model.advance(f64::from(T));
    model.receipts(scene, T)
}

/// The inks `scene` is drawn in at `pixel`'s treatment.
fn inks(scene: Scene, pixel: bool) -> Ink {
    Ink::resolve(scene.renderer(), Palette::FullColor, false, pixel, TINT)
}

/// A Vector frame of `scene` at [`T`] with `receipts`, the name drawn or left out.
fn vector(scene: Scene, lettering: bool, receipts: &Receipts) -> Surface {
    let inks = inks(scene, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    match scene {
        Scene::ChromeRelay => relay::draw_vector(&mut surface, &inks, T, lettering, receipts),
        _ => liquid::draw_vector(&mut surface, &inks, T, lettering, receipts),
    }
    surface
}

/// A Pixel frame of `scene` at [`T`] with `receipts`, the plate stamped or left
/// out — the palette's recolour of the finished picture included, as a frame has
/// it.
fn pixel(scene: Scene, lettering: bool, receipts: &Receipts) -> Surface {
    let inks = inks(scene, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    match scene {
        Scene::ChromeRelay => {
            relay::draw_pixel(&mut surface, &inks, T, lettering, &mut plate, receipts)
        }
        _ => liquid::draw_pixel(&mut surface, &inks, T, lettering, &mut plate, receipts),
    }
    surface
}

/// Every pixel two frames of one size disagree on, as (column, row).
fn changed(one: &Surface, other: &Surface) -> Vec<(usize, usize)> {
    let width = one.width();
    one.pixels()
        .iter()
        .zip(other.pixels())
        .enumerate()
        .filter(|(_, (left, right))| left != right)
        .map(|(index, _)| (index % width, index / width))
        .collect()
}

/// The name the scene sets, as `glyphs` is asked to draw it.
fn name(scene: Scene) -> Lettering {
    match scene {
        Scene::ChromeRelay => relay::NAME,
        _ => liquid::NAME,
    }
}

/// A run that never left its scene carries nothing, and the frame drawn from what
/// it does carry is the frame drawn with no residue at all, on both treatments.
#[test]
fn a_run_without_a_switch_draws_no_marks() {
    for scene in RECEIVERS {
        let none = unswitched(scene);
        assert!(
            none.is_empty() && none == Receipts::default(),
            "{scene:?} holds residue it never received"
        );
        for (bare, marked) in [
            (
                vector(scene, true, &Receipts::default()),
                vector(scene, true, &none),
            ),
            (
                pixel(scene, true, &Receipts::default()),
                pixel(scene, true, &none),
            ),
        ] {
            assert!(
                changed(&bare, &marked).is_empty(),
                "{scene:?} drew a mark it was never handed"
            );
        }
    }
}

/// Every mark is drawn where the model put it, and nothing else moves: on Vector
/// every sample the residue changed lies within a mark's own reach of the point the
/// model placed, and on Pixel every changed cell is the one that point scans to.
#[test]
fn the_marks_are_drawn_where_the_model_put_them() {
    for scene in RECEIVERS {
        let placed: Vec<_> = receipts(scene).iter().map(|receipt| receipt.at).collect();
        assert_eq!(
            placed.len(),
            geometry().len(),
            "{scene:?} drew another count"
        );

        let bare = vector(scene, true, &Receipts::default());
        let marked = vector(scene, true, &receipts(scene));
        let spent = changed(&bare, &marked);
        assert!(!spent.is_empty(), "{scene:?} drew no residue at all");
        for (column, row) in spent {
            let (x, y) = (column as f32 / 2., row as f32 / 2.);
            let near = placed
                .iter()
                .map(|at| (at.x - x).hypot(at.y - y))
                .fold(f32::INFINITY, f32::min);
            assert!(
                near <= REACH,
                "{scene:?} changed ({x}, {y}), {near} units from a mark"
            );
        }

        let bare = pixel(scene, true, &Receipts::default());
        let marked = pixel(scene, true, &receipts(scene));
        let spent = changed(&bare, &marked);
        assert!(!spent.is_empty(), "{scene:?} drew no residue in Pixel");
        for (column, row) in spent {
            let near = placed
                .iter()
                .map(|at| {
                    let x = at.x * pixel::WIDTH as f32 / vector::UNITS_WIDTH;
                    let y = at.y * pixel::HEIGHT as f32 / vector::UNITS_HEIGHT;
                    (x - column as f32).hypot(y - row as f32)
                })
                .fold(f32::INFINITY, f32::min);
            assert!(
                near <= 1.,
                "{scene:?} changed the cell ({column}, {row}), {near} cells from a mark"
            );
        }
    }
}

/// The name is the last thing the receiver draws: stamping it over a frame the
/// switch already marked gives that same frame, so a mark is never over the scene's
/// own lettering.
#[test]
fn the_name_is_drawn_over_the_marks() {
    for scene in RECEIVERS {
        let receipts = receipts(scene);
        let inks = inks(scene, false);
        let mut ordered = vector(scene, false, &receipts);
        glyphs::draw(
            &mut ordered,
            Lettering {
                hidden: false,
                ..name(scene)
            },
            &inks,
            T,
        );
        assert!(
            changed(&ordered, &vector(scene, true, &receipts)).is_empty(),
            "{scene:?} draws its name under the residue"
        );
    }
}

/// The plate is stamped over the marked picture: no residue shows through the
/// Pixel wordmark, because the cells it changed are not the plate's own.
#[test]
fn the_plate_is_drawn_over_the_marks() {
    for scene in RECEIVERS {
        let spent = changed(
            &pixel(scene, true, &Receipts::default()),
            &pixel(scene, true, &receipts(scene)),
        );
        let plate = changed(
            &pixel(scene, true, &Receipts::default()),
            &pixel(scene, false, &Receipts::default()),
        );
        assert!(!spent.is_empty(), "{scene:?} drew no residue in Pixel");
        assert!(!plate.is_empty(), "{scene:?} stamped no plate");
        for cell in spent {
            assert!(
                !plate.contains(&cell),
                "{scene:?} lets a mark through the plate at {cell:?}"
            );
        }
    }
}
