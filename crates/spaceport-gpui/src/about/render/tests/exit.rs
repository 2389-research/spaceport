//! Last Exit: the eclipse's two discs, the coast and the ground that covers it,
//! the road's towers and markers, both treatments' frames, and §03's Check as
//! named tests.

use super::*;
use crate::about::model::Receipts;
use crate::about::render::exit::{self, Marker, Tower};
use crate::about::render::glyphs::{self, Lattice};
use crate::about::render::mask::{ARTWORK, Cache};
use crate::about::render::palette::{Ink, rgb};
use crate::about::render::vector::{self, Pos};
use crate::about::session::Palette;

/// The reader's tint. Last Exit is drawn in Full color, which resolves its inks
/// without reading it; the kit's own capture passes the same neutral.
const TINT: u32 = 0x95_d9_cd;

/// The inks the scene is drawn in.
fn inks(mode: Palette, pixel: bool) -> Ink {
    Ink::resolve(exit::RENDERER, mode, false, pixel, TINT)
}

/// A Vector frame of the scene alone at `t`, on the ground the stage clears it
/// to. The edge scales and the score strips the frame wears are drawn outside
/// everything these checks measure.
fn vector(t: f32, lettering: bool) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    exit::draw_vector(&mut surface, &inks, t, lettering, &Receipts::default());
    surface
}

/// A Pixel frame of the scene at `t`, plate and all.
fn pixel(t: f32) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    exit::draw_pixel(
        &mut surface,
        &inks,
        t,
        true,
        &mut plate,
        &Receipts::default(),
    );
    surface
}

/// The colour the sample nearest the logical point `x`, `y` holds.
fn sample_at(surface: &Surface, x: f32, y: f32) -> Rgba {
    surface.pixels()[(y * 2.) as usize * surface.width() + (x * 2.) as usize]
}

/// The colour the Pixel at `x`, `y` holds.
fn texel(surface: &Surface, x: i32, y: i32) -> Rgba {
    surface.pixels()[y as usize * surface.width() + x as usize]
}

/// How bright a colour is, in the kit's own channel sum.
fn luma(colour: Rgba) -> f32 {
    (f32::from(colour[0]) * 0.25 + f32::from(colour[1]) * 0.62 + f32::from(colour[2]) * 0.13) / 255.
}

/// The cutter's offset from the sun's centre, `31 + 18 sin(.28t)`, swings
/// between 13 and 49 units: the disc's centre is nineteen rows below the sun's
/// and the rows it takes out of the sun are exactly where the two discs meet.
#[test]
fn the_eclipse_cuts_the_sun_where_the_two_discs_meet() {
    let mut low = f32::MAX;
    let mut high = f32::MIN;
    for step in 0..64 {
        let t = step as f32 * 0.4;
        let offset = exit::cut_offset(t);
        assert!((13. - 1e-3..=49. + 1e-3).contains(&offset), "{offset}");
        low = low.min(offset);
        high = high.max(offset);
    }
    assert!(high - low > 35., "the cutter swings {low} to {high}");
    assert_eq!(exit::cut_offset(0.), 31.);

    // A row of the sun is drawn from its own left rim up to the point the cutting
    // disc reaches, and the crescent's own span beyond it: the two spans meet at
    // the discs' crossing. The cutting disc is taken to its furthest left, where
    // its shadow is widest, and both spans stand on one row.
    let t = 16.8;
    let offset = exit::cut_offset(t);
    assert!(
        offset < 13.1,
        "the cutter is not at its furthest left: {offset}"
    );
    let surface = vector(t, false);
    let inks = inks(Palette::FullColor, false);
    // The sun's rows are three units apart, so the row nearest its middle is two
    // units below it.
    let row = exit::SUN.y - 2.;
    // Where the two discs meet on that row: the row is seventeen units above the
    // cutting disc's centre, which sits nineteen rows below the sun's.
    let across = 17f32;
    let cut = (95f32 * 95. - across * across).sqrt();
    let half = (112f32 * 112. - 2f32 * 2.).sqrt();
    let left = sample_at(&surface, 400. - half + 6., row);
    assert_ne!(left, inks.ground, "the sun's left rim is not drawn");
    let shadow = sample_at(&surface, 400. + offset, row);
    assert_eq!(shadow, inks.ground, "the cutter's shadow is filled in");
    let crescent = sample_at(&surface, 400. + offset + cut + 4., row);
    assert_ne!(
        crescent, inks.ground,
        "the crescent past the cut is not drawn"
    );
    assert!(
        crescent[0] > crescent[2],
        "the crescent is not in the hot ink: {crescent:?}"
    );
}

/// §03's Check: a lamp grows toward the viewer and fades before wrapping. A
/// tower's foot steps out from the horizon with the square of how far down the
/// road it stands and its height with it, and its weight is nothing at both ends
/// of the march — so the pair that arrives at the horizon and the pair that
/// leaves the near field are both invisible at the instant they wrap.
#[test]
fn a_lamp_grows_towards_the_viewer_and_fades_before_wrapping() {
    // The far end of the march: the pair at the horizon is drawn nothing.
    let far = exit::tower(1., 0, 0.);
    assert_eq!(far.alpha, 0., "a tower at the horizon");
    assert_eq!(far.depth, 0.);
    assert_eq!(far.foot.y, exit::HORIZON);
    assert_eq!(far.height, 6.);
    // The near end: the pair that reaches the viewer fades out before it wraps
    // back to the horizon.
    let near = exit::tower(1., exit::TOWERS - 1, 1.);
    assert_eq!(near.alpha, 0., "a tower at the wrap");
    assert!((near.depth - 1.).abs() < 1e-6);
    // In between, a tower is fully drawn, and the ten of them are a uniform
    // ladder down the road.
    let mut feet = Vec::new();
    for index in 0..exit::TOWERS {
        let tower = exit::tower(1., index, 0.5);
        assert!(tower.alpha > 0.5, "tower {index} at {}", tower.alpha);
        assert!(tower.alpha <= 1.);
        feet.push(tower.foot.x);
        // The growth is the kit's: a foot 23 units off the middle at the horizon
        // and 321 at the near end, and a height of 6 units to 107.
        assert!((tower.height - (6. + 101. * tower.depth)).abs() < 1e-4);
        assert!((tower.foot.x - (400. + 23. + 298. * tower.depth)).abs() < 1e-3);
    }
    assert!(feet.windows(2).all(|pair| pair[0] < pair[1]));
    // The middle of the ladder is drawn at full weight, the ends are not: the
    // fade is at both ends of the march rather than only at the near one.
    assert_eq!(exit::tower(1., 5, 0.5).alpha, 1.);
    assert!(exit::tower(1., 0, 0.5).alpha < 1.);
    // Drawn, the near pair stands taller above its foot than the far one.
    let surface = vector(2., false);
    let ground = inks(Palette::FullColor, false).ground;
    let inked = |tower: Tower| {
        let column = (tower.foot.x * 2.) as i32;
        let foot = (tower.foot.y * 2.) as i32;
        let top = ((tower.foot.y - tower.height) * 2.) as i32;
        (top..foot)
            .filter(|row| {
                surface.pixels()[*row as usize * vector::WIDTH + column as usize] != ground
            })
            .count()
    };
    let march = math::phase(2f32 * 0.75);
    let near = inked(exit::tower(1., exit::TOWERS - 2, march));
    let far = inked(exit::tower(1., 1, march));
    assert!(
        near > far,
        "the near tower is {near} tall, the far one {far}"
    );
}

/// §03's Check: no horizontal tear at the road boundary. The coast is measured
/// off the one horizon, the ground that covers its lower ends is laid from that
/// same row, and the horizon line is drawn across it — so the boundary is a seam
/// of ink the whole width over rather than a row of ground between the coast
/// above and the road below.
#[test]
fn the_road_boundary_has_no_horizontal_tear() {
    // Every profile's own base is the horizon or a row of it: no second spelling
    // of the row the ground and the horizon line are measured from.
    for side in [-1., 1.] {
        for profile in 0..exit::PROFILES {
            let start = exit::coast(side, profile, 0., 2.);
            assert_eq!(start.y, exit::HORIZON + profile as f32 * 3.2);
            let ahead = exit::coast(side, profile, 1., 2.);
            assert!(ahead.y < start.y, "profile {profile} does not rise");
        }
    }
    // The join is drawn: both samples either side of the boundary carry ink for
    // the width of the horizon line, so no column shows a row of ground between
    // the coast and the road.
    let surface = vector(2., false);
    let ground = inks(Palette::FullColor, false).ground;
    let row = exit::HORIZON as usize * 2;
    for column in (72..1528).step_by(7) {
        assert_ne!(
            surface.pixels()[(row - 1) * vector::WIDTH + column],
            ground,
            "ground just above the horizon at sample {column}"
        );
        assert_ne!(
            surface.pixels()[row * vector::WIDTH + column],
            ground,
            "ground at the horizon at sample {column}"
        );
    }
    // The coast is drawn above the boundary, and the ground laid over its ends
    // below it: a sample well under the horizon and away from the road's own
    // lines is road, not coast.
    let band = (exit::HORIZON - 70.) as usize * 2..(exit::HORIZON - 4.) as usize * 2;
    let mut columns = 0;
    for column in (100..1500).step_by(7) {
        if band
            .clone()
            .any(|row| surface.pixels()[row * vector::WIDTH + column] != ground)
        {
            columns += 1;
        }
    }
    assert!(
        columns > 150,
        "only {columns} columns of coast above the horizon"
    );
}

/// §03's Check: no flash at the vanishing point. The rays that converge there are
/// the same in every frame and the cross-lines move away from it, so the
/// brightest sample around it holds its weight right through a cycle of them
/// rather than pulsing.
#[test]
fn the_vanishing_point_does_not_flash() {
    let inks = inks(Palette::FullColor, false);
    let mut lowest = f32::MAX;
    let mut highest = f32::MIN;
    let mut step = 0f32;
    let mut previous: Option<f32> = None;
    // One cycle of the cross-lines, which is one turn of the road's clock.
    for tick in 0..24 {
        let t = tick as f32 / 0.75 / 24.;
        let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
        exit::draw_vector(&mut surface, &inks, t, false, &Receipts::default());
        let mut brightest: f32 = 0.;
        for down in -6..=6 {
            for across in -6..=6 {
                let at = surface.pixels()
                    [(474 + down) as usize * vector::WIDTH + (800 + across) as usize];
                brightest = brightest.max(luma(at));
            }
        }
        lowest = lowest.min(brightest);
        highest = highest.max(brightest);
        if let Some(last) = previous {
            step = step.max((brightest - last).abs());
        }
        previous = Some(brightest);
    }
    // The convergence is inked — the rays are there — and it holds its weight.
    assert!(lowest > 0.5, "the vanishing point is dark: {lowest}");
    assert!(
        highest - lowest < 0.03,
        "the vanishing point flickers: {lowest}..{highest}"
    );
    assert!(
        step < 0.01,
        "the vanishing point jumps by {step} in a frame"
    );
}

/// The markers ride their own `.104` cycle: fourteen a side, a step out of phase
/// with the towers, and their own uniform ladder — so as one leaves the near end
/// another takes its place at the far one, and the lane never blinks.
#[test]
fn the_markers_keep_their_own_cycle() {
    for side in [-1., 1.] {
        let mut depths = Vec::new();
        for index in 0..exit::MARKERS {
            let marker: Marker = exit::marker(side, index, 2.);
            let down = math::phase(index as f32 / exit::MARKERS as f32 + 2. * 0.104);
            assert!((marker.depth - down * down).abs() < 1e-6);
            assert!((marker.foot.y - (239. + 151. * marker.depth)).abs() < 1e-4);
            assert!(marker.foot.y >= 239. && marker.foot.y <= 390.);
            depths.push(marker.depth);
        }
        depths.sort_by(f32::total_cmp);
        // The fourteen depths are one ladder: consecutive ones differ by the
        // step the cycle advances in one slot.
        let step = depths[1] - depths[0];
        for pair in depths.windows(2) {
            assert!(pair[1] > pair[0], "{pair:?}");
            assert!(pair[1] - pair[0] >= step - 1e-3, "{pair:?} of {step}");
        }
        // The markers stand nearer the centre line than the towers do: a foot
        // is 399 ± (13 + 119d), where a tower is 400 ± (23 + 298d).
        let last: Marker = exit::marker(side, 13, 2.);
        let reach = (last.foot.x - 399.).abs();
        assert!(reach > 13., "the marker sits on the crown: {last:?}");
        assert!(reach < 13. + 119., "the marker leaves the lane: {last:?}");
    }
}

/// The lanes' studs are drawn: a row of them down the middle of the road, and
/// every one of them shrinking with its depth.
#[test]
fn the_lane_studs_run_down_the_middle_of_the_road() {
    let surface = vector(2., false);
    let ground = inks(Palette::FullColor, false).ground;
    let mut rows = 0;
    for stud in 0..26 {
        let y = 244. + stud as f32 * 6.;
        let at = sample_at(&surface, 390., y);
        if at != ground {
            rows += 1;
        }
    }
    assert!(rows > 20, "only {rows} of the lane's studs are drawn");
    // The nearest stud is drawn at a fifth of the weight of the far one, so the
    // lane fades out rather than ending on a hard edge.
    let far = luma(sample_at(&surface, 390., 245.));
    let near = luma(sample_at(&surface, 390., 388.));
    assert!(
        far > near,
        "the lane brightens toward the viewer: {far} {near}"
    );
}

/// The name is the kit's: at the sun's foot, slanted, 2.48 units a step of the
/// nine-line lattice — the style that leans further over the taller it gets.
#[test]
fn the_name_is_the_kits_slant_at_the_suns_foot() {
    assert_eq!(exit::NAME.origin, Pos { x: 400., y: 189. });
    assert_eq!(exit::NAME.scale, 2.48);
    assert_eq!(exit::NAME.style, glyphs::Style::Slant);
    // The slant leans further over the taller it gets: a point higher up the same
    // line sits further to the right.
    let high = glyphs::at(exit::NAME, 4, Lattice { x: 0., y: 0. }, 0.);
    let low = glyphs::at(exit::NAME, 4, Lattice { x: 0., y: 12. }, 0.);
    assert!(
        high.x > low.x + 1. && high.y < low.y,
        "the slant does not lean: {high:?} {low:?}"
    );
    // Hidden, the lettering is not drawn at all; shown, it is.
    let shown = vector(2., true);
    let hidden = vector(2., false);
    assert_ne!(shown.pixels(), hidden.pixels());
    let ground = inks(Palette::FullColor, false).ground;
    let drawn =
        (not_hidden_count(&shown, ground) as i64) - not_hidden_count(&hidden, ground) as i64;
    assert!(drawn > 4_000, "the name draws {drawn} samples");
}

/// How many samples of a frame are not the ground.
fn not_hidden_count(surface: &Surface, ground: Rgba) -> usize {
    surface
        .pixels()
        .iter()
        .filter(|sample| **sample != ground)
        .count()
}

/// A frame is a pure function of the instant it is asked for, and the road moves
/// with it: holding the scene holds the towers, the markers and the coast too.
#[test]
fn a_pause_freezes_the_road_with_the_scene() {
    assert_eq!(vector(2., true).pixels(), vector(2., true).pixels());
    assert_ne!(vector(2., true).pixels(), vector(2.25, true).pixels());
    assert_ne!(exit::tower(1., 3, 0.2), exit::tower(1., 3, 0.4));
    assert_ne!(exit::marker(1., 3, 2.), exit::marker(1., 3, 2.25));
    assert_ne!(exit::coast(1., 0, 0.5, 2.), exit::coast(1., 0, 0.5, 2.25));
    assert_ne!(exit::cut_offset(2.), exit::cut_offset(2.25));
}

/// The Pixel road maps every row below the horizon through the reciprocal of its
/// own depth, so the lateral stripes crowd together as the row nears the horizon:
/// a row there spans four times the stripes of one at the bottom of the frame,
/// and the same row's stripes thin out as the road comes near.
#[test]
fn the_pixel_road_measures_every_row_by_its_own_reciprocal() {
    // The reciprocal halves as the row's distance from the perspective row
    // doubles, which is the whole of the mapping.
    assert!((exit::road_depth(190) - 1. / 20.).abs() < 1e-6);
    assert!((exit::road_depth(270) - 1. / 100.).abs() < 1e-6);
    assert!(exit::road_depth(190) > exit::road_depth(230));
    assert!(exit::road_stripes(181) > exit::road_stripes(269) * 3.);
    // The drawing follows: the top row of the road carries the stripe ink of its
    // own row, and no row of the road is left as the ground.
    let surface = pixel(2.);
    let inks = inks(Palette::FullColor, true);
    for row in 181..pixel::HEIGHT as i32 {
        let painted = (0..pixel::WIDTH as i32)
            .filter(|column| texel(&surface, *column, row) != inks.ground)
            .count();
        assert_eq!(painted, pixel::WIDTH, "row {row} is not painted across");
    }
    // The road itself darkens toward the viewer: a column clear of the stripes
    // holds its own row's end of the ramp, so the far row is the lighter of the
    // two.
    let far = texel(&surface, 20, 182);
    let near = texel(&surface, 20, 268);
    assert!(
        luma(far) > luma(near) + 0.02,
        "the road does not darken: {far:?} {near:?}"
    );
}

/// The Pixel sun is a radius-73 disc with three bands left out of it, and the
/// dusk behind it runs from its six stops with no row of the sky unlit.
#[test]
fn the_pixel_sun_is_banded_and_the_dusk_covers_the_sky() {
    let mut gaps = 0;
    for down in 0..147 {
        if exit::sun_gap(down) {
            gaps += 1;
        }
    }
    assert!(gaps > 20, "only {gaps} rows of the sun are left out");
    let surface = pixel(2.);
    // A row in a gap shows the crags or the dusk, not the sun's own ramp: the
    // gapped rows are the ones the sun's light and hot ends are missing from.
    let sun_rows: Vec<i32> = (0..147).filter(|down| !exit::sun_gap(*down)).collect();
    assert!(sun_rows.len() > 100);
    let bright = texel(&surface, 240, exit::PIXEL_SUN_TOP + 70 - 73);
    assert!(bright[0] > 0x80, "the sun's middle is dark: {bright:?}");
    // The dusk is a ramp: the top of the sky is darker than the row below it.
    assert!(luma(texel(&surface, 4, 2)) < luma(texel(&surface, 4, 170)));
    // And the night is not one flat colour.
    assert_ne!(texel(&surface, 4, 2), texel(&surface, 4, 120));
}

/// The palms stand beside the road and read as trees: a trunk of two-pixel rows
/// and thirteen fronds arched over it in the kit's own dark.
#[test]
fn the_palms_stand_beside_the_road() {
    let surface = pixel(2.);
    let palm = rgb(0x090821);
    for (x, y) in [(28, 100), (79, 146), (451, 112), (411, 155)] {
        let mut drawn = 0;
        for row in y..(y + 120).min(pixel::HEIGHT as i32) {
            for column in (x - 30).max(0)..(x + 30).min(pixel::WIDTH as i32) {
                if texel(&surface, column, row) == palm {
                    drawn += 1;
                }
            }
        }
        assert!(drawn > 40, "the palm at ({x}, {y}) draws {drawn} pixels");
    }
}
