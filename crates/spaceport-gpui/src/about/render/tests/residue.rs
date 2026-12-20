//! The residue every receiver that has a paragraph draws: the marks appear only
//! where the model put them, on both of a receiver's treatments, and the name and
//! the plate are drawn over them.

use super::*;
use crate::about::Scene;
use crate::about::model::residue as marks;
use crate::about::model::{Mode, Model, Point, Receipts, Sample, Seed, Signal};
use crate::about::render::glyphs::{self, Lettering};
use crate::about::render::mask::{ARTWORK, Cache};
use crate::about::render::palette::Ink;
use crate::about::render::{bounce, burn, exit, liquid, packet, relay, sea, sector, sprite};
use crate::about::session::Palette;

/// The reader's tint, which a Full color scene resolves without reading it.
const TINT: u32 = 0x95_d9_cd;

/// The seed the kit's goldens pin.
const SEED: u32 = 0x2389;

/// The instant these frames are drawn at: past the arrival, so every mark has
/// settled on the geometry it quantized to, and at the receiving scene's own clock,
/// which is the model's age since the switch.
const T: f32 = 1.2;

/// How far a mark may reach from where the model put it: the dot's radius, the
/// stroke's length and the antialiasing at both ends.
const REACH: f32 = 8.;

/// The points a committed switch out of Deep Packet carries: a full batch of
/// sixty-four, on a lattice spread over the art, so every receiver takes marks
/// across the whole of its own construction and Pixel's ordered dither has enough
/// of them to fill the cells its mean opacity reaches.
fn geometry() -> Vec<Sample> {
    (0..64)
        .map(|index| Sample {
            channel: (index % 4) as u8,
            feature: index as u32,
            point: Point {
                x: 0.06 + 0.06 * (index % 8) as f32,
                y: 0.06 + 0.06 * (index / 8) as f32,
            },
            tangent: 0.35 * index as f32,
        })
        .collect()
}

/// The receivers these frames are drawn on: every scene the model answers with
/// residue for the batch a committed switch carried, asked of the model itself
/// rather than listed again here — but Outer Track, whose order is that pair's own:
/// the half of its ring plane the globe erases is drawn before the globe (held by
/// `render/tests/outer.rs::the_globe_erases_the_residue_behind_it_and_keeps_the_residue_in_front`),
/// and its Pixel plate is stamped ahead of its residue — a fact of the drawing that
/// no mark of the residue can exercise, because the residue lands on the ring plane
/// above the plate's rows. The checks below are the receivers' that lay their marks
/// over the geometry they land on.
fn receivers() -> Vec<Scene> {
    let mut model = Model::new(Mode::Generative(Seed::fixed(SEED)), false);
    model.advance(0.5);
    model.present(&geometry());
    model.leave(Scene::DeepPacket);
    Scene::ALL
        .iter()
        .copied()
        .filter(|scene| *scene != Scene::OuterTrack)
        .filter(|scene| !model.receipts(*scene, T).is_empty())
        .collect()
}

/// Whether the scene's Pixel treatment draws a foreground shape after its residue,
/// so a mark that shape covers is not seen: Burn Rate's three solids stand over the
/// furnace and the sparks. Those scenes are held to `spent ⊆ dithered` and to marks
/// actually drawn. That the solids do cover a mark is not pinned by a check of its
/// own — it is the call order in `burn::draw_pixel` — so a check here would not fail
/// if the two calls were swapped.
fn shades_marks(scene: Scene) -> bool {
    matches!(scene, Scene::BurnRate)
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
    // A scene the model maps no residue onto draws nothing here, which every test
    // below catches: the marked frame would be the bare one.
    match scene {
        Scene::ChromeRelay => relay::draw_vector(&mut surface, &inks, T, lettering, receipts),
        Scene::LiquidSignal => liquid::draw_vector(&mut surface, &inks, T, lettering, receipts),
        Scene::LastExit => exit::draw_vector(&mut surface, &inks, T, lettering, receipts),
        Scene::BadSector => sector::draw_vector(&mut surface, &inks, T, lettering, receipts),
        Scene::SeaOfRam => sea::draw_vector(&mut surface, &inks, T, lettering, receipts),
        Scene::SpriteRider => sprite::draw_vector(&mut surface, &inks, T, lettering, receipts),
        Scene::BounceTest => bounce::draw_vector(&mut surface, &inks, T, lettering, receipts),
        Scene::BurnRate => burn::draw_vector(&mut surface, &inks, T, lettering, receipts),
        // Deep Packet's scene signal is the only place its residue is handed to it,
        // and its lettering flag hides the plug with the name.
        Scene::DeepPacket => packet::draw_vector(
            &mut surface,
            &inks,
            T,
            lettering,
            &Signal {
                receipts: *receipts,
                ..Signal::default()
            },
        ),
        _ => {}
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
        Scene::LiquidSignal => {
            liquid::draw_pixel(&mut surface, &inks, T, lettering, &mut plate, receipts)
        }
        Scene::LastExit => {
            exit::draw_pixel(&mut surface, &inks, T, lettering, &mut plate, receipts)
        }
        Scene::BadSector => {
            sector::draw_pixel(&mut surface, &inks, T, lettering, &mut plate, receipts)
        }
        Scene::SeaOfRam => sea::draw_pixel(&mut surface, &inks, T, lettering, &mut plate, receipts),
        Scene::SpriteRider => {
            sprite::draw_pixel(&mut surface, &inks, T, lettering, &mut plate, receipts)
        }
        Scene::BounceTest => {
            bounce::draw_pixel(&mut surface, &inks, T, lettering, &mut plate, receipts)
        }
        Scene::BurnRate => {
            burn::draw_pixel(&mut surface, &inks, T, lettering, &mut plate, receipts)
        }
        Scene::DeepPacket => {
            packet::draw_pixel(&mut surface, &inks, T, lettering, &mut plate, receipts)
        }
        _ => {}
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

/// The cells the shared marks lay residue in on Pixel's raster: each point at the
/// cell it scans to, kept where the ordered dither draws the batch's opacity there.
/// Read off [`marks::dithered`], the rule the marks themselves are placed by.
fn dithered(receipts: &Receipts) -> Vec<(usize, usize)> {
    let across = pixel::WIDTH as f32 / vector::UNITS_WIDTH;
    let down = pixel::HEIGHT as f32 / vector::UNITS_HEIGHT;
    let mut cells: Vec<(usize, usize)> = receipts
        .iter()
        .map(|receipt| {
            let cell = ((receipt.at.x * across) as i32, (receipt.at.y * down) as i32);
            (receipt, cell)
        })
        .filter(|(receipt, (x, y))| marks::dithered(receipt.opacity, *x, *y))
        .map(|(_, (x, y))| (x as usize, y as usize))
        .collect();
    cells.sort_unstable();
    cells.dedup();
    cells
}

/// The name the scene sets, as `glyphs` is asked to draw it.
fn name(scene: Scene) -> Option<Lettering> {
    match scene {
        Scene::ChromeRelay => Some(relay::NAME),
        Scene::LiquidSignal => Some(liquid::NAME),
        Scene::LastExit => Some(exit::NAME),
        Scene::BadSector => Some(sector::NAME),
        Scene::SeaOfRam => Some(sea::NAME),
        // Sprite Rider sets its name at the courier's own height, which is the
        // ship's height at this instant.
        Scene::SpriteRider => Some(Lettering {
            origin: vector::Pos {
                x: sprite::NAME.origin.x,
                y: sprite::ship(T).y,
            },
            ..sprite::NAME
        }),
        Scene::BounceTest => Some(bounce::NAME),
        Scene::BurnRate => Some(burn::NAME),
        Scene::DeepPacket => Some(packet::NAME),
        _ => None,
    }
}

/// A run that never left its scene carries nothing, and the frame drawn from what
/// it does carry is the frame drawn with no residue at all, on both treatments.
#[test]
fn a_run_without_a_switch_draws_no_marks() {
    for scene in receivers() {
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
/// model placed, and on Pixel the cells the ordered dither fills are the cells the
/// residue changed, and no others.
#[test]
fn the_marks_are_drawn_where_the_model_put_them() {
    for scene in receivers() {
        let receipts = receipts(scene);
        let placed: Vec<_> = receipts.iter().map(|receipt| receipt.at).collect();
        assert_eq!(
            placed.len(),
            geometry().len(),
            "{scene:?} drew another count"
        );

        let bare = vector(scene, true, &Receipts::default());
        let marked = vector(scene, true, &receipts);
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

        // The plate is left out of both frames, so what is compared is the residue
        // and nothing the wordmark answered.
        let bare = pixel(scene, false, &Receipts::default());
        let marked = pixel(scene, false, &receipts);
        let mut spent = changed(&bare, &marked);
        spent.sort_unstable();
        let cells = dithered(&receipts);
        assert!(!cells.is_empty(), "{scene:?} dithers no mark in at all");
        if shades_marks(scene) {
            assert!(!spent.is_empty(), "{scene:?} drew no residue at all");
            for cell in &spent {
                assert!(
                    cells.contains(cell),
                    "{scene:?} drew residue in the cell {cell:?} the dither does not fill"
                );
            }
        } else {
            assert_eq!(
                spent, cells,
                "{scene:?} drew residue in cells the dither does not fill"
            );
        }
        for (column, row) in spent {
            let near = placed
                .iter()
                .map(|at| {
                    // The cell the point scans to, which is the one the marks fill.
                    let x = (at.x * pixel::WIDTH as f32 / vector::UNITS_WIDTH).floor();
                    let y = (at.y * pixel::HEIGHT as f32 / vector::UNITS_HEIGHT).floor();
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

/// Whether the receiver's Vector treatment hides a shape of its own with the
/// lettering flag, so the shared name check cannot stamp the name back: Deep
/// Packet's plug goes with its lettering. Its name is set over that plug, which the
/// late fibres — the only rows a mark stands on — never reach, so the name is never
/// over a mark there.
fn lettering_hides_a_shape(scene: Scene) -> bool {
    matches!(scene, Scene::DeepPacket)
}

/// The name is the last thing the receiver draws: stamping it over a frame the
/// switch already marked gives that same frame, so a mark is never over the scene's
/// own lettering.
#[test]
fn the_name_is_drawn_over_the_marks() {
    for scene in receivers() {
        if lettering_hides_a_shape(scene) {
            continue;
        }
        let receipts = receipts(scene);
        let inks = inks(scene, false);
        let stamp = name(scene).expect("a receiver sets a name of its own");
        let mut ordered = vector(scene, false, &receipts);
        glyphs::draw(
            &mut ordered,
            Lettering {
                hidden: false,
                ..stamp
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

/// The plate is stamped over the marked picture: no residue shows through the Pixel
/// wordmark — a cell the plate paints is never a cell the residue changed — and
/// every mark the plate does not cover is drawn.
#[test]
fn the_plate_is_drawn_over_the_marks() {
    for scene in receivers() {
        let receipts = receipts(scene);
        let mut spent = changed(
            &pixel(scene, true, &Receipts::default()),
            &pixel(scene, true, &receipts),
        );
        spent.sort_unstable();
        let plate = changed(
            &pixel(scene, true, &Receipts::default()),
            &pixel(scene, false, &Receipts::default()),
        );
        assert!(!plate.is_empty(), "{scene:?} stamped no plate");
        for cell in &spent {
            assert!(
                !plate.contains(cell),
                "{scene:?} lets a mark through the plate at {cell:?}"
            );
        }
        if shades_marks(scene) {
            continue;
        }
        for cell in dithered(&receipts) {
            if !plate.contains(&cell) {
                assert!(
                    spent.contains(&cell),
                    "{scene:?} left a mark the plate does not cover out of the picture"
                );
            }
        }
    }
}
