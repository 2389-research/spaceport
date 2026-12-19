//! The score strips: the beat and its accent, the slot a row reads, the height
//! a pitch draws, the spec read once into renderer order, and the strip itself
//! drawn inside its band.

use super::*;
use crate::about::render::score;
use crate::about::session::Palette;
use serde_json::json;

/// A page the strips show on.
fn page() -> Surface {
    Surface::filled(vector::WIDTH, vector::HEIGHT, [0, 0, 0, 0])
}

fn inks() -> palette::Ink {
    palette::Ink::resolve(0, Palette::FullColor, false, false, 0xffffff)
}

/// The kit's spec as the build carries it.
fn spec() -> serde_json::Value {
    match serde_json::from_str(score::SPEC) {
        Ok(spec) => spec,
        Err(error) => panic!("the compiled score spec is not the kit's JSON: {error}"),
    }
}

fn parsed(spec: &serde_json::Value) -> Result<score::Pitch, score::Error> {
    let Ok(text) = serde_json::to_string(spec) else {
        panic!("a spec value cannot be written back as JSON");
    };
    score::Pitch::parse(&text)
}

/// A quarter note's worth of seconds at 132 BPM is 1.1 beats.
#[test]
fn the_beat_follows_the_tempo() {
    assert_eq!(score::beat(0., 132.), 0.);
    assert!((score::beat(2., 132.) - 4.4).abs() < 1e-5);
    assert!((score::beat(1., 60.) - 1.).abs() < 1e-5);
}

/// The accent falls from one at the beat to nothing at the next, as both of the
/// kit's C files compute it: `(1 − fract(beat))³`.
#[test]
fn the_kick_falls_from_one_to_zero_across_a_beat() {
    assert_eq!(score::kick(0.), 1.);
    assert!((score::kick(0.25) - 0.421_875).abs() < 1e-6);
    assert!((score::kick(0.5) - 0.125).abs() < 1e-6);
    assert_eq!(score::kick(1.), 1.);
    assert_eq!(score::kick(-1.), 1.);
    assert!(score::kick(0.4) > score::kick(0.6));
}

/// A rest is one unit tall and a note grows with its pitch index.
#[test]
fn a_rest_is_one_unit_tall() {
    assert_eq!(score::height(0), 1.);
    assert!((score::height(13) - 5.549).abs() < 1e-5);
    assert!((score::height(35) - 11.555).abs() < 1e-5);
    assert!(score::height(35) > score::height(13));
}

/// The row past the middle wraps by 256 both ways: a slot below zero comes back
/// at the loop's end, and one past the end comes back at its start.
#[test]
fn the_slot_wraps_at_both_ends_of_the_loop() {
    // Beat 0 opens the loop: slot 19 is the first row, and 19 rows before it is
    // the loop's last slot.
    assert_eq!(score::slot(19, 0.), 0);
    assert_eq!(score::slot(0, 0.), 237);
    // Beat 58.8 is row 235, whose thirty-ninth row is slot 255.
    assert!((score::beat(58.8, 60.) - 58.8).abs() < 1e-5);
    assert_eq!(score::slot(39, 58.8), 255);
    // Beat 64 is row 256, which wraps to slot 0 again.
    assert_eq!(score::slot(19, 64.), 0);
}

/// The tables come out in the order a scene is drawn by, not the order the spec
/// lists them: renderer 0 opens on the kit's own first row, and the scene whose
/// picker number is 1 is the one that wraps round to renderer 9.
#[test]
fn the_tables_are_read_in_renderer_order() {
    let Ok(pitch) = score::pitch() else {
        panic!("the compiled score spec did not parse");
    };
    let row = |scene: usize, slot: u8| -> Vec<u8> {
        (0..4)
            .map(|channel| pitch.note(scene, slot, channel))
            .collect()
    };
    assert_eq!(row(0, 0), [13, 15, 15, 34]);
    assert_eq!(row(9, 0), [13, 13, 16, 32]);
    // A channel past the four a module has reads a rest rather than nothing.
    assert_eq!(pitch.note(0, 0, 4), 0);
    assert_eq!(pitch.note(10, 0, 0), 0);
}

/// The spec is the kit's or it is rejected: a file that is not JSON, one that
/// does not carry every scene, a track without a loop's rows, a period outside
/// the MOD table, and a picker no scene has.
#[test]
fn a_spec_that_is_not_the_kits_is_rejected() {
    assert!(matches!(
        score::Pitch::parse("{"),
        Err(score::Error::Json(_))
    ));
    assert!(matches!(
        score::Pitch::parse("[]"),
        Err(score::Error::Tracks { tracks: 0 })
    ));

    let mut rows = spec();
    if let Some(track) = rows[0]["periods"].as_array_mut() {
        track.truncate(255);
    }
    assert!(matches!(
        parsed(&rows),
        Err(score::Error::Rows {
            picker: 1,
            rows: 255
        })
    ));

    let mut period = spec();
    period[0]["periods"][0][0] = json!(429);
    assert!(matches!(
        parsed(&period),
        Err(score::Error::Period { period: 429 })
    ));

    let mut picker = spec();
    picker[0]["picker"] = json!(11);
    assert!(matches!(
        parsed(&picker),
        Err(score::Error::Picker { picker: 11 })
    ));
}

/// The strips stay in their band: every sample the score reaches lies between
/// the cursors' top and bottom, and each of the four cursors and three diamonds
/// is drawn.
#[test]
fn the_strips_draw_inside_their_band() {
    let Ok(pitch) = score::pitch() else {
        panic!("the compiled score spec did not parse");
    };
    let mut page = page();
    score::draw(&mut page, 0, 1.7, &inks(), pitch);
    let mut cursors = [false; 4];
    let mut diamonds = [false; 3];
    for y in 0..page.height() {
        for x in 0..page.width() {
            if page.pixels()[y * page.width() + x][3] == 0 {
                continue;
            }
            let at = vector::Pos {
                x: (x as f32 + 0.5) / 2.,
                y: (y as f32 + 0.5) / 2.,
            };
            // A line on the band's edge reaches the sample that straddles it,
            // so the band is read half a sample wide either way.
            assert!(
                (score::BAND_TOP - 0.5..=score::BAND_BOTTOM + 0.5).contains(&at.y),
                "sample at {at:?} left the band"
            );
            for (cursor, base) in [30., 220., 410., 600.].into_iter().enumerate() {
                if (at.x - (base + 19. * 4.42)).abs() < 1. && (416.0..=434.0).contains(&at.y) {
                    cursors[cursor] = true;
                }
                if (at.x - (base + 181.)).abs() < 3. && (at.y - 425.).abs() < 3. {
                    let diamond = diamonds.get_mut(cursor);
                    if let Some(diamond) = diamond {
                        *diamond = true;
                    }
                }
            }
        }
    }
    assert_eq!(cursors, [true; 4]);
    assert_eq!(diamonds, [true; 3]);
}
