// ABOUTME: Reject partial screen exports and malformed terminal dimensions.
// ABOUTME: Verify independent redraws keep colors but cannot carry parser state forward.
use super::*;
mod live;

#[test]
fn malformed_or_excessive_dimensions_are_rejected() -> Result<()> {
    for (cols, rows) in [(1, 24), (80, 0), (4097, 8), (1000, 1001)] {
        assert!(
            Dimensions {
                columns: cols,
                rows
            }
            .size()
            .is_err()
        );
    }
    let size = Dimensions {
        columns: 143,
        rows: 54,
    }
    .size()?;
    assert_eq!((size.cols(), size.rows()), (143, 54));
    Ok(())
}

fn frame(body: Value) -> Result<FrameData> {
    let reply = Reply {
        body: serde_json::value::to_raw_value(&body)?,
        seq: 0,
    };
    decode_frame(Size::new(10, 2).map_err(|_| Error::Invalid)?, &reply)
}

#[test]
fn independent_redraws() -> Result<()> {
    use spaceport_terminal::BOLD;
    let first = frame(json!({"content":"\u{1b}[1;31mA\u{1b}]52;c;dGVzdA==\u{7}\u{1b}[6n\u{1b}["}))?;
    assert_eq!((first.width, first.height), (10, 2));
    assert_eq!(first.cells[0].symbol, "A");
    assert_ne!(first.cells[0].modifier & BOLD, 0);
    let plain = frame(json!({"content":"B", "eof":true,"total":1}))?;
    assert_eq!(plain.cells[0].symbol, "B");
    assert_eq!(plain.cells[0].modifier & BOLD, 0);
    assert_ne!(first.cells[0].fg, plain.cells[0].fg);
    Ok(())
}

#[test]
fn alternate_screen_export_preserves_the_empty_bottom_row() -> Result<()> {
    let content = "\x1b[?1049h\x1b[0m\x1b[38;5;1mALT\x1b[0m\r\n\x1b[1;4H\x1b[0m";
    let screen = frame(json!({"content":content,"total":content.len(),"eof":true}))?;
    assert_eq!(screen.cells[0].symbol, "A");
    assert_eq!(screen.cells[0].fg, (1 << 24) | 1);
    assert!(
        screen.cells[10..]
            .iter()
            .all(|cell| cell.symbol.trim().is_empty())
    );
    assert!(
        screen
            .cursor
            .is_some_and(|cursor| cursor.x == 3 && cursor.y == 0)
    );
    Ok(())
}

#[test]
fn partial_exports_never_reach_the_painter() {
    for payload in [
        json!({"content":"a", "id":0}),
        json!({"content":"a", "eof":false}),
        json!({"content":"a", "total":2}),
        json!({"content":"a", "total":0}),
    ] {
        assert!(matches!(frame(payload), Err(crate::Error::Truncated)));
    }
    assert!(frame(json!({"content": 42})).is_err());
    assert!(matches!(
        frame(json!({"content":"x".repeat(MAX_EXPORT+1)})),
        Err(crate::Error::TooLarge)
    ));
}
