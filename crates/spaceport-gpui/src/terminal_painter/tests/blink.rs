use super::*;
use crate::terminal_painter::blink::{BlinkAsked, CursorBlink, TYPE_HOLD};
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

/// A painter whose blink started at `now`, so a test knows which half a
/// given instant is in.
fn painter_at(now: Instant) -> TerminalPainter {
    TerminalPainter {
        blink: CursorBlink::new(now),
        ..TerminalPainter::default()
    }
}

/// The cursor of `frame`, which every frame here gives.
fn cursor_of(frame: &FrameData) -> &CursorState {
    match frame.cursor.as_ref() {
        Some(cursor) => cursor,
        None => panic!("the frame has no cursor"),
    }
}

#[::std::prelude::v1::test]
fn a_view_asks_for_one_frame_per_turn() {
    let now = Instant::now();
    let half = spaceport_motion::BLINK_PHASE;
    let painter = painter_at(now);
    let mut asked = BlinkAsked::default();
    // A blink starts shown, so the first ask is only the turn to hidden.
    let turn = |asked: &mut BlinkAsked, at| {
        asked.turn(painter.cursor_shown(cursor_of(&cursor_frame(3)), at, false))
    };
    assert!(!turn(&mut asked, now), "the shown half asked again");
    assert!(!turn(&mut asked, now + half / 2), "a half asked twice");
    assert!(turn(&mut asked, now + half), "the hidden half asked");
    assert!(!turn(&mut asked, now + half), "the same half asked twice");
    assert!(
        turn(&mut asked, now + half * 2),
        "the shown half asked again"
    );
    // A steady shape never asks.
    let steady = |asked: &mut BlinkAsked, at| {
        asked.turn(painter.cursor_shown(cursor_of(&cursor_frame(4)), at, false))
    };
    assert!(!steady(&mut asked, now));
    assert!(!steady(&mut asked, now + half));
}

/// Two views over one painter, one cursor blinking and one steady, ask once
/// per turn rather than on every tick: the bit they compare is each view's
/// own, so the steady cursor cannot flip the blinking one's every tick and
/// repaint the window at the display rate.
#[::std::prelude::v1::test]
fn two_views_over_one_painter_ask_once_per_turn() {
    let now = Instant::now();
    let painter = painter_at(now);
    let blinking = cursor_frame(1);
    let steady = cursor_frame(2);
    let (mut first, mut second) = (BlinkAsked::default(), BlinkAsked::default());
    // Two periods of the window's own tick, so both halves turn twice.
    let tick = Duration::from_millis(16);
    let mut asks = 0;
    for step in 0..200 {
        let at = now + tick * step;
        asks += usize::from(first.turn(painter.cursor_shown(cursor_of(&blinking), at, false)));
        asks += usize::from(second.turn(painter.cursor_shown(cursor_of(&steady), at, false)));
    }
    // 200 ticks of 16 ms is 3.2 s, which crosses six halves of 530 ms. The
    // steady view never asks, and the blinking one asks once per crossing.
    assert_eq!(
        asks, 6,
        "{asks} frames asked for by two views over 200 ticks"
    );
}

#[::std::prelude::v1::test]
fn the_painter_never_shows_a_steady_cursor_as_hidden() {
    let now = Instant::now();
    let painter = painter_at(now);
    let half = spaceport_motion::BLINK_PHASE;
    for shape in [0, 2, 4, 6] {
        let frame = cursor_frame(shape);
        assert!(
            painter.cursor_shown(cursor_of(&frame), now, false),
            "{shape}"
        );
        assert!(
            painter.cursor_shown(cursor_of(&frame), now + half, false),
            "{shape}"
        );
    }
    // Reduced motion holds a blinking cursor solid.
    let blinking = cursor_frame(1);
    for at in [now, now + half, now + half * 2] {
        assert!(
            painter.cursor_shown(cursor_of(&blinking), at, true),
            "reduced"
        );
    }
}
