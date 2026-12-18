use super::*;

/// A whole panel is a whole loop: a sampling grid of eight a second across
/// twelve seconds, ninety-six frames of a study's figure. The grid is how a
/// test walks the loop, not a rate the app paints at; the app asks for sixty.
#[test]
fn a_loop_is_ninety_six_phases_and_comes_round_at_twelve_seconds() {
    assert_eq!(crate::ambient::LOOP, 12.);
    let samples: Vec<f32> = (0..96).map(|k| stage::phase(k as f32 / 8.)).collect();
    for (k, pair) in samples.windows(2).enumerate() {
        assert!(pair[1] > pair[0], "sample {k} did not move on: {pair:?}");
    }
    // Each sample is a ninety-sixth of the loop, so no two frames of a loop
    // are the same frame.
    assert!((samples[1] - 1. / 96.).abs() < 1e-6, "{:?}", samples[1]);
    assert_eq!(stage::phase(12.), stage::phase(0.));
    assert_eq!(stage::phase(4.), stage::phase(-8.));
}

/// The phase is rounded to a hundred-millionth of the loop, so a clock a hair
/// past an instant still lands on that instant's frame.
#[test]
fn the_phase_is_rounded_to_a_whole_step() {
    assert_eq!(stage::phase(0.5), stage::phase(0.5 + 1e-9));
    assert_ne!(stage::phase(0.5), stage::phase(0.5 + 1e-5));
}

/// The loop is not quantized to the test grid of eight a second: walked at the
/// sixty frames a second the app asks for, every frame still lands on a phase
/// of its own.
#[test]
fn sixty_frames_a_second_are_sixty_different_phases() {
    let samples: Vec<f32> = (0..720).map(|k| stage::phase(k as f32 / 60.)).collect();
    for (k, pair) in samples.windows(2).enumerate() {
        assert!(pair[1] > pair[0], "frame {k} did not move on: {pair:?}");
    }
    // One sixtieth of a second is a seven-hundred-and-twentieth of the loop.
    assert!((samples[1] - 1. / 720.).abs() < 1e-6, "{:?}", samples[1]);
}
