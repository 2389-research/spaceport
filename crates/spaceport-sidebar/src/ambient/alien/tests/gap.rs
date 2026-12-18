use super::*;
use crate::ambient::stage::QUIET_ROOM;

/// The stage study `i` gets in a `w` by `h` panel over `bands`, as the app
/// asks for it: never off.
fn staged(i: usize, w: f32, h: f32, bands: &[(f32, f32)]) -> Stage {
    stage::stage(i, w, h, bands, false)
}

/// With nothing pinned the gap is the panel, the study at full strength.
#[test]
fn an_empty_panel_leaves_the_whole_panel() {
    let stage = staged(0, 232., 640., &[]);
    assert_eq!((stage.top, stage.bottom, stage.room), (0., 640., 640.));
    assert_eq!((stage.x, stage.y), (116., 320.));
    // Room to spare for its width: the wide layout.
    assert_eq!(stage.kind, StageKind::Wide);
    assert_eq!(stage.strength, 1.);
    assert!(stage.animate);
}

/// A pinned block at the top takes twelve pixels of clearance with it, and the
/// gap is what is left below it.
#[test]
fn a_pinned_block_keeps_its_gap_clear_and_leaves_the_rest() {
    let stage = staged(0, 232., 640., &[(0., 155.)]);
    assert_eq!((stage.top, stage.bottom, stage.room), (167., 640., 473.));
    assert_eq!(stage.y, (167. + 640.) / 2.);
}

/// No mark of a study is ever drawn under a row, at any size or occupancy.
#[test]
fn every_animate_stage_keeps_twelve_pixels_off_its_bands() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for i in studies() {
                let stage = staged(i, w, h, &bands);
                if !stage.animate {
                    continue;
                }
                for (lo, hi) in &bands {
                    assert!(
                        stage.bottom <= lo - 12. || stage.top >= hi + 12.,
                        "{i} {w}x{h} {bands:?} gave {stage:?}"
                    );
                }
            }
        }
    }
}

/// Two gaps within two pixels of each other go to the later one, so a split
/// that lands between them does not flicker; three pixels apart, the larger
/// holds.
#[test]
fn a_gap_within_two_pixels_still_wins_and_a_smaller_one_does_not() {
    // Above the second band the gap is 48 px, below it 47.
    let near = staged(0, 232., 300., &[(0., 100.), (172., 241.)]);
    assert_eq!((near.top, near.bottom, near.room), (253., 300., 47.));
    // Below it 45, which is more than a tie is worth: the larger gap holds.
    let clear = staged(0, 232., 300., &[(0., 100.), (172., 243.)]);
    assert_eq!((clear.top, clear.bottom, clear.room), (112., 160., 48.));
}

/// A gap of [`QUIET_ROOM`] or less has no figure in it: the stage says so and
/// the frame keeps only the floor.
#[test]
fn a_quiet_panel_asks_for_no_study() {
    let quiet = staged(0, 232., QUIET_ROOM, &[]);
    assert_eq!(quiet.kind, StageKind::Quiet);
    assert!(!quiet.animate);
    assert_eq!(quiet.strength, 0.);

    let dimmed = staged(0, 232., QUIET_ROOM + 1., &[]);
    assert_eq!(dimmed.kind, StageKind::Dimmed);
    assert!(dimmed.animate);
    assert!(dimmed.strength > 0. && dimmed.strength < 1.);
}

/// A panel with room to spare for its width is wide; one whose room is shorter
/// than that is close, whether or not it has faded.
#[test]
fn a_wide_panel_and_a_close_one_are_told_apart_by_their_shape() {
    let wide = staged(0, 232., 640., &[]);
    assert_eq!(wide.kind, StageKind::Wide);
    assert_eq!(wide.strength, 1.);
    assert_eq!(staged(0, 320., 420., &[]).kind, StageKind::Close);
    // Faded and wide are different questions: room decides the kind, and the
    // strength fades with the room.
    assert_eq!(staged(0, 100., 100., &[]).kind, StageKind::Dimmed);
    assert_eq!(staged(0, 100., 200., &[]).kind, StageKind::Wide);
}

/// Off is a stage of its own: nothing animates, whatever the panel has room for.
#[test]
fn off_lays_the_panel_out_without_drawing_in_it() {
    let stage = stage::stage(0, 232., 640., &[], true);
    assert_eq!(stage.kind, StageKind::Off);
    assert!(!stage.animate);
    assert_eq!((stage.top, stage.bottom), (0., 640.));
}

/// Each study is composed for its own height, and neither the height nor the
/// width ever takes the scale below a drawable minimum.
#[test]
fn each_study_scales_its_own_span_into_the_gap() {
    let spans: Vec<f32> = studies().map(|i| staged(i, 232., 640., &[]).span).collect();
    assert_eq!(
        spans,
        [232., 318., 245., 274., 240., 318., 239., 236., 300., 263.]
    );
    // The taller study is drawn shorter in the same room, and the vertical
    // scale never asks for more than the room allows or the width's own scale.
    let room = 240.;
    let small = staged(1, 232., room, &[]);
    assert!(small.scale_y < staged(0, 232., room, &[]).scale_y);
    assert!(small.scale_y <= room / small.span);
    assert!(small.scale_y <= 232. / 232.);
    // The width's scale does not follow the room at all.
    assert_eq!(small.scale_x, 232. / 232.);
    let flat = staged(0, 0., 1., &[]);
    assert_eq!((flat.scale_x, flat.scale_y), (0.001, 0.001));
}
