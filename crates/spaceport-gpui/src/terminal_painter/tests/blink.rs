use super::*;
use crate::terminal_painter::blink::{CursorBlink, TYPE_HOLD};
use spaceport_client::protocol::CursorState;

/// A frame showing one visible cursor of `shape`.
fn cursor_frame(shape: u8) -> FrameData {
    FrameData {
        width: 1,
        height: 1,
        cells: vec![CellData {
            symbol: " ".into(),
            fg: 0,
            bg: 0,
            modifier: 0,
            skip: false,
            hyperlink: None,
        }],
        cursor: Some(CursorState {
            x: 0,
            y: 0,
            visible: true,
            shape,
        }),
        hyperlinks: Vec::new(),
        graphics: Vec::new(),
    }
}

#[::std::prelude::v1::test]
fn only_the_shapes_that_ask_blink() {
    let now = Instant::now();
    let blink = CursorBlink::new(now);
    // The first half shows, the second hides, and the third shows again.
    assert!(blink.shown(1, now, false));
    assert!(blink.shown(1, now + spaceport_motion::BLINK_PHASE / 2, false));
    assert!(!blink.shown(1, now + spaceport_motion::BLINK_PHASE, false));
    assert!(blink.shown(1, now + spaceport_motion::BLINK_PHASE * 2, false));
    // DECSCUSR 2, 4, and 6 are the steady variants, and 0 is the user's own.
    for shape in [0, 2, 4, 6] {
        assert!(blink.shown(shape, now, false), "shape {shape}");
        assert!(
            blink.shown(shape, now + spaceport_motion::BLINK_PHASE, false),
            "shape {shape}"
        );
    }
    // 1, 3, and 5 show in one half of the same clock and hide in the other.
    for shape in [1, 3, 5] {
        assert_ne!(
            blink.shown(shape, now, false),
            blink.shown(shape, now + spaceport_motion::BLINK_PHASE, false),
            "shape {shape} never hid"
        );
    }
}

#[::std::prelude::v1::test]
fn typing_holds_a_blinking_cursor_solid() {
    let start = Instant::now();
    let mut blink = CursorBlink::new(start);
    blink.typed(start);
    for shape in [1, 3, 5] {
        assert!(blink.shown(shape, start, false), "shape {shape}");
        assert!(
            blink.shown(shape, start + TYPE_HOLD / 2, false),
            "shape {shape}"
        );
        let after = start + TYPE_HOLD;
        assert_ne!(
            blink.shown(shape, after, false),
            blink.shown(shape, after + spaceport_motion::BLINK_PHASE, false),
            "shape {shape} never resumed blinking"
        );
    }
}

#[::std::prelude::v1::test]
fn reduced_motion_keeps_the_cursor_solid() {
    let now = Instant::now();
    let mut blink = CursorBlink::new(now);
    blink.typed(now + TYPE_HOLD * 2);
    for shape in [1, 3, 5] {
        assert!(blink.shown(shape, now, true), "shape {shape}");
        assert!(blink.shown(shape, now + spaceport_motion::BLINK_PHASE, true));
    }
}

#[::std::prelude::v1::test]
fn a_blinking_cursor_asks_for_one_frame_per_turn() {
    let now = Instant::now();
    let half = spaceport_motion::BLINK_PHASE;
    let mut blink = CursorBlink::new(now);
    // A blink starts shown, so the first ask is only the turn to hidden.
    assert!(!blink.turn(3, now, false), "the shown half asked again");
    assert!(!blink.turn(3, now + half / 2, false), "a half asked twice");
    assert!(blink.turn(3, now + half, false), "the hidden half asked");
    assert!(
        !blink.turn(3, now + half, false),
        "the same half asked twice"
    );
    assert!(
        blink.turn(3, now + half * 2, false),
        "the shown half asked again"
    );
    // A steady shape never asks.
    assert!(!blink.turn(4, now, false));
    assert!(!blink.turn(4, now + half, false));
}

#[::std::prelude::v1::test]
fn the_painter_never_asks_for_a_steady_hidden_or_still_cursor() {
    let now = Instant::now();
    let mut painter = TerminalPainter::default();
    assert!(
        !painter.cursor_turned(&cursor_frame(3), now, true),
        "reduced motion asked for a frame"
    );
    assert!(
        !painter.cursor_turned(&cursor_frame(2), now + spaceport_motion::BLINK_PHASE, false),
        "a steady shape asked for a frame"
    );
    let mut hidden = cursor_frame(3);
    if let Some(cursor) = hidden.cursor.as_mut() {
        cursor.visible = false;
    }
    assert!(
        !painter.cursor_turned(&hidden, now, false),
        "a hidden cursor asked for a frame"
    );
    let mut turned = 0;
    let mut at = now;
    for _ in 0..4 {
        at += spaceport_motion::BLINK_PHASE;
        turned += usize::from(painter.cursor_turned(&cursor_frame(3), at, false));
    }
    assert!(turned > 0, "a blinking cursor never asked for a frame");
}
