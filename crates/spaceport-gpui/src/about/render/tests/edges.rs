//! The frame every Vector scene wears: two edge scales, four corner marks, and
//! the note strips between them, with the strip's band kept clear of geometry.

use super::*;
use crate::about::render::{edges, score};
use crate::about::session::Palette;

fn page() -> Surface {
    Surface::filled(vector::WIDTH, vector::HEIGHT, [0, 0, 0, 0])
}

fn inks() -> palette::Ink {
    palette::Ink::resolve(0, Palette::FullColor, false, false, 0xffffff)
}

/// Every sample the scales and corner marks reach, as scene units.
fn reached(page: &Surface) -> Vec<vector::Pos> {
    let mut reached = Vec::new();
    for y in 0..page.height() {
        for x in 0..page.width() {
            if page.pixels()[y * page.width() + x][3] == 0 {
                continue;
            }
            reached.push(vector::Pos {
                x: (x as f32 + 0.5) / 2.,
                y: (y as f32 + 0.5) / 2.,
            });
        }
    }
    reached
}

/// The band the strips sit in is the drawing's: no tick and no corner mark
/// reaches it, which is what keeps the note rows readable.
#[test]
fn the_strip_band_stays_clear_of_the_edge_scales() {
    let mut page = page();
    edges::scales(&mut page, &inks());
    let reached = reached(&page);
    assert!(reached.len() > 60, "{} samples drawn", reached.len());
    for at in &reached {
        assert!(
            at.y < score::BAND_TOP || at.y > score::BAND_BOTTOM,
            "the scales reached {at:?}"
        );
        // And both scales are drawn, one at each edge of the scene.
        assert!(
            (19.0..=40.0).contains(&at.x) || (760.0..=781.0).contains(&at.x),
            "{at:?}"
        );
    }
}

/// The whole frame draws the scales and the strips: the strips' own band is
/// reached once the score is drawn over it, and only then.
#[test]
fn the_frame_adds_the_strips_to_the_scales() {
    let Ok(pitch) = score::pitch() else {
        panic!("the compiled score spec did not parse");
    };
    let mut scales = page();
    edges::scales(&mut scales, &inks());
    let mut frame = page();
    edges::edges(&mut frame, 0, 1.7, &inks(), pitch);
    let in_band = |page: &Surface| {
        reached(page)
            .into_iter()
            .filter(|at| (score::BAND_TOP..=score::BAND_BOTTOM).contains(&at.y))
            .count()
    };
    assert_eq!(in_band(&scales), 0);
    assert!(in_band(&frame) > 0, "the frame drew no strips");
}
