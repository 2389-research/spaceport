//! The compact degradation: on a stage too small for the full supersampled
//! Vector raster, the drawing drops its second sample per logical unit and
//! keeps the picture, its outline, its chrome, its score strips and its
//! identity. A large stage keeps the full 1600 × 900 raster.

use super::*;
use crate::about::document::{Room, reading_size};
use crate::about::render::{pixel, score, vector};

/// A destination box the compact stage asks for: 400 × 225 device pixels.
fn compact() -> Destination {
    Destination::bounded(400, 225).expect("the box holds pixels")
}

/// The destination a full Vector raster is drawn and pinned at.
fn full() -> Destination {
    Destination::bounded(
        u32::try_from(vector::WIDTH).expect("the width fits"),
        u32::try_from(vector::HEIGHT).expect("the height fits"),
    )
    .expect("the box holds pixels")
}

/// FNV-1a over the bytes a digest is pinned to: a change to any texel changes
/// it, and it is the same on every host the tests run on.
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// One scene's frame at `elapsed` in the session's look, drawn on the raster
/// `raster` names and resampled to `destination`.
fn frame_on(
    session: &AboutSession,
    elapsed: f64,
    destination: Destination,
    raster: (usize, usize),
) -> RgbaImage {
    let (frame, _) = draw::frame_on(
        FrameInput::of(session, elapsed),
        destination,
        raster,
        Scratch::default(),
    )
    .expect("the frame draws");
    frame.picture
}

/// A frame drawn the way the stage asks for one: on the raster its destination
/// picks.
fn frame(session: &AboutSession, elapsed: f64, destination: Destination) -> RgbaImage {
    let (frame, _) = draw::frame(
        FrameInput::of(session, elapsed),
        destination,
        Scratch::default(),
    )
    .expect("the frame draws");
    frame.picture
}

/// The ground a picture of `scene` is drawn on, in BGRA as the window takes it.
fn ground(scene: Scene) -> [u8; 3] {
    let ground = draw::ground(scene, Palette::FullColor, Style::Vector, Ground::Dark);
    [ground[2], ground[1], ground[0]]
}

/// Whether a BGRA texel carries ink against `ground`: any channel more than
/// eight levels away from the scene's ground.
fn inked(texel: &[u8], ground: [u8; 3]) -> bool {
    texel[..3]
        .iter()
        .zip(ground)
        .any(|(channel, ground)| u8::abs_diff(*channel, ground) > 8)
}

/// The raster the Vector treatment draws on is the stage's own choice: the
/// full 1600 × 900 supersampled raster at the cutoff and above, the reduced
/// 800 × 450 raster below it, and Pixel untouched at either.
#[test]
fn raster_picks_the_compact_surface_by_the_stage_width() {
    let cutoff = Destination::bounded(draw::COMPACT_WIDTH, 450).expect("the box holds pixels");
    assert_eq!(
        draw::raster(Style::Vector, cutoff),
        (vector::WIDTH, vector::HEIGHT),
        "the full supersampled raster starts below its cutoff"
    );
    let below = Destination::bounded(draw::COMPACT_WIDTH - 1, 450).expect("the box holds pixels");
    assert_eq!(
        draw::raster(Style::Vector, below),
        (vector::REDUCED_WIDTH, vector::REDUCED_HEIGHT),
        "a compact stage kept the supersampled raster"
    );
    for destination in [cutoff, below] {
        assert_eq!(
            draw::raster(Style::Pixel, destination),
            (pixel::WIDTH, pixel::HEIGHT),
            "Pixel is not supersampled and does not change with the stage"
        );
    }
}

/// The full raster is the drawing as the kit defines it: all ten Vector scenes
/// at a quarter past zero, drawn on 1600 × 900, hashed. Any change to the full
/// path — the drawing itself or the resample from it — changes a hash here.
#[test]
fn the_full_raster_draws_today_bytes() {
    let destination = full();
    let expected = [
        (Scene::BounceTest, 0xb10a_e952_acb9_f29d_u64),
        (Scene::BurnRate, 0xc38d_4183_8af1_bf2c),
        (Scene::ChromeRelay, 0xea27_6390_426d_5294),
        (Scene::DeepPacket, 0xcaa4_5a4d_31e5_33e1),
        (Scene::LastExit, 0x136c_9a24_44fc_4ef3),
        (Scene::LiquidSignal, 0x206b_9bce_33f7_9e73),
        (Scene::OuterTrack, 0x528a_10b0_2709_3f45),
        (Scene::SeaOfRam, 0x8774_c2d5_bfc0_3874),
        (Scene::BadSector, 0xa573_c40c_9755_8c0a),
        (Scene::SpriteRider, 0x5ef1_ccf1_1d1d_4000),
    ];
    for (scene, pinned) in expected {
        let mut session = opened();
        session.scene = scene;
        let picture = frame_on(&session, 1.25, destination, (vector::WIDTH, vector::HEIGHT));
        assert_eq!(
            digest(picture.as_raw()),
            pinned,
            "{scene:?} is not the drawing it was"
        );
    }
}

/// The reduced raster is the same scene: against the full raster at one
/// destination it differs only in sampling detail, keeps its outline and
/// chrome, keeps its score strips and their beat, keeps the scene's identity
/// and draws its lettering.
#[test]
fn a_compact_stage_keeps_the_drawing_its_chrome_and_its_identity() {
    let destination = compact();
    let reduced_raster = (vector::REDUCED_WIDTH, vector::REDUCED_HEIGHT);
    let mut identities = Vec::new();
    for scene in Scene::ALL {
        let mut session = opened();
        session.scene = scene;
        let full_frame = frame_on(&session, 1.25, destination, (vector::WIDTH, vector::HEIGHT));
        let reduced_frame = frame_on(&session, 1.25, destination, reduced_raster);
        assert_eq!(
            draw::raster(Style::Vector, destination),
            reduced_raster,
            "{scene:?}: the compact box did not pick the reduced raster"
        );
        assert_eq!(
            reduced_frame.as_raw(),
            frame(&session, 1.25, destination).as_raw()
        );
        let ground = ground(scene);
        let mut error = 0u64;
        let mut full_ink = 0usize;
        let mut reduced_ink = 0usize;
        for (full_texel, reduced_texel) in full_frame
            .as_raw()
            .chunks(4)
            .zip(reduced_frame.as_raw().chunks(4))
        {
            for channel in 0..3 {
                error += u64::from(u8::abs_diff(full_texel[channel], reduced_texel[channel]));
            }
            full_ink += usize::from(inked(full_texel, ground));
            reduced_ink += usize::from(inked(reduced_texel, ground));
        }
        let texels = (destination.width * destination.height) as u64;
        let mean = error as f64 / (texels * 3) as f64;
        let ratio = reduced_ink as f64 / full_ink.max(1) as f64;
        // Measured across the ten scenes at this box: a mean of 2.6 to 9.3
        // levels a channel, and ink coverage of 0.98 to 1.15 of the full
        // drawing's. The bound leaves room for a scene's own sampling while a
        // disconnected or missing drawing fails it by far more.
        assert!(
            mean <= 12.,
            "{scene:?}: the reduced drawing is {mean:.2}/255 away from the full one"
        );
        assert!(
            (0.5..=2.0).contains(&ratio),
            "{scene:?}: the reduced drawing covers {ratio:.2} of the full drawing's ink"
        );

        // The chrome's outline is drawn on both: the edge scales' marks along
        // the left and right edges, at logical x 20 and 780, leave ink.
        let scale_columns = [
            destination.width / 40,
            destination.width - 1 - destination.width / 40,
        ];
        for column in scale_columns {
            let marks = (0..destination.height)
                .filter(|row| {
                    let at = (*row * destination.width + column) as usize * 4;
                    inked(&reduced_frame.as_raw()[at..at + 4], ground)
                })
                .count();
            assert!(
                marks > 4,
                "{scene:?}: the edge scale drew {marks} samples on column {column}"
            );
        }

        // The score strips sit in the band the drawing keeps for them and keep
        // their beat: the band carries ink, and a step in the beat moves it.
        let band_top =
            (score::BAND_TOP * destination.height as f32 / vector::UNITS_HEIGHT) as usize;
        let band_bottom =
            (score::BAND_BOTTOM * destination.height as f32 / vector::UNITS_HEIGHT) as usize;
        let band_ink = |picture: &RgbaImage| {
            let mut count = 0usize;
            for row in band_top..band_bottom.min(destination.height as usize) {
                for column in 0..destination.width as usize {
                    let at = (row * destination.width as usize + column) * 4;
                    count += usize::from(inked(&picture.as_raw()[at..at + 4], ground));
                }
            }
            count
        };
        let strip = band_ink(&reduced_frame);
        assert!(
            strip > 20,
            "{scene:?}: the score strips drew {strip} samples"
        );
        let later = frame_on(&session, 1.35, destination, reduced_raster);
        assert_ne!(
            band_ink(&later),
            strip,
            "{scene:?}: the score strips did not move with the beat"
        );

        // The lettering is identity, not detail: the reduced drawing with
        // lettering on differs from the same drawing with it hidden.
        let mut bare = session.clone();
        bare.lettering = false;
        let without = frame_on(&bare, 1.25, destination, reduced_raster);
        let changed = reduced_frame
            .as_raw()
            .chunks(4)
            .zip(without.as_raw().chunks(4))
            .filter(|(on, off)| on != off)
            .count();
        assert!(
            changed > 20,
            "{scene:?}: hiding the lettering changed {changed} texels"
        );
        identities.push(digest(reduced_frame.as_raw()));
    }
    let distinct: std::collections::BTreeSet<u64> = identities.iter().copied().collect();
    assert_eq!(
        distinct.len(),
        Scene::ALL.len(),
        "two scenes drew the same reduced picture"
    );
}

/// The compact rule follows the device box the stage is given: every viewport
/// at 1× is compact (the panel caps the stage at 466 logical units wide), and
/// at 2× the reference box is compact while the large Retina window keeps the
/// full supersampled raster.
#[test]
fn the_compact_rule_follows_the_device_box() {
    let text = reading_size(crate::config::Config::default().ui.size);
    let mut full_at_two = 0;
    for (width, height) in [
        (320., 580.),
        (360., 600.),
        (375., 800.),
        (505., 627.),
        (800., 600.),
        (1024., 768.),
        (1600., 1000.),
    ] {
        let stage = Room::of(size(px(width), px(height))).stage(false, text);
        let one = Destination::of(stage, 1.).expect("the stage holds pixels");
        assert!(
            one.width < draw::COMPACT_WIDTH,
            "{width} × {height} at 1×: the stage is {} wide",
            one.width
        );
        assert_eq!(
            draw::raster(Style::Vector, one),
            (vector::REDUCED_WIDTH, vector::REDUCED_HEIGHT),
            "{width} × {height} at 1×"
        );
        let two = Destination::of(stage, 2.).expect("the stage holds pixels");
        let expected = if two.width >= draw::COMPACT_WIDTH {
            full_at_two += 1;
            (vector::WIDTH, vector::HEIGHT)
        } else {
            (vector::REDUCED_WIDTH, vector::REDUCED_HEIGHT)
        };
        assert_eq!(
            draw::raster(Style::Vector, two),
            expected,
            "{width} × {height} at 2×"
        );
    }
    // The reference box is compact at 2×; the 1024 × 768 and the large Retina
    // window keep the full raster.
    assert_eq!(
        full_at_two, 2,
        "the full raster did not follow the device box"
    );
}

/// The large Retina window the PRD names: 1600 × 1000 at 2× gives the stage a
/// 932 × 524 device box, where Vector draws its full 1600 × 900 raster.
#[test]
fn a_large_retina_stage_keeps_the_full_supersampled_raster() {
    let text = reading_size(crate::config::Config::default().ui.size);
    let stage = Room::of(size(px(1600.), px(1000.))).stage(false, text);
    let destination = Destination::of(stage, 2.).expect("the stage holds pixels");
    assert_eq!((destination.width, destination.height), (932, 524));
    assert_eq!(
        draw::raster(Style::Vector, destination),
        (vector::WIDTH, vector::HEIGHT)
    );
}
