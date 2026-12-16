// ABOUTME: Check live synchronized paints and input under sustained browser output.
// ABOUTME: Drive real WebSocket pairs through the same calls the terminal worker makes.
use super::*;
use spaceport_backend::{ClientMouseButton, ClientMousePosition};

fn terminal_text(updates: &[SurfaceUpdate]) -> Option<&str> {
    updates.iter().find_map(|update| match update {
        SurfaceUpdate::Frame(frame) => Some(frame.cells[0].symbol.as_str()),
        SurfaceUpdate::Rows { rows, .. } => rows
            .iter()
            .find(|r| r.y == 0)
            .map(|r| r.cells[0].symbol.as_str()),
        _ => None,
    })
}

#[test]
fn back_to_back_text_and_tiles_paint_together() -> Result<()> {
    let (mut term, _control, mut data) = connection()?;
    term.display = Stream::new(42)?;
    term.display
        .feed(&crate::surface::tests::graphics::tiles())?;
    term.next(Duration::ZERO)?;
    let first =
        b"\x1b[?2026h\x1b[1;1HA\x1b[?1003h\x1b[1;1H\x1b_Ga=T,f=32,s=1,v=1,C=1;BQYH/w==\x1b\\";
    let second =
        b"\x1b[?2026h\x1b[1;1HB\x1b[?1003l\x1b[1;1H\x1b_Ga=T,f=32,s=1,v=1,C=1;AQID/w==\x1b\\";
    let end = b"\x1b[?2026l".as_slice();
    data.send(Message::binary(
        [first.as_slice(), end, second, end, first].concat(),
    ))
    .map_err(Error::from)?;
    for (text, mouse, pixel) in [("A", true, 5), ("B", false, 1)] {
        let paint = term.next(Duration::from_secs(1))?;
        assert_eq!(terminal_text(&paint), Some(text));
        assert!(
            paint
                .iter()
                .any(|u| matches!(u, SurfaceUpdate::MouseReporting(on) if *on == mouse))
        );
        assert!(
            paint
                .iter()
                .any(|u| matches!(u, SurfaceUpdate::Graphics {rgba, ..} if rgba[0] == pixel))
        );
    }
    assert!(term.next(Duration::ZERO)?.is_empty());
    Ok(())
}

#[test]
fn first_paint_survives_an_open_next_frame() -> Result<()> {
    let (mut term, _control, mut data) = connection()?;
    let snapshot = [
        snapshot(b'A'),
        RESIZE.to_vec(),
        b"\x1b[?2026h\rB\x1b[?2026l\x1b[?2026h\rC".to_vec(),
    ]
    .concat();
    let mut welcome = vec![0; 32];
    welcome[0] = 0x81;
    welcome[24] = 42;
    data.send(Message::binary(welcome)).map_err(Error::from)?;
    data.send(Message::binary(snapshot)).map_err(Error::from)?;
    term.display = term.data.initial(vec![1; 17])?;
    // An input can already be queued when the worker finishes attaching.
    assert!(!term.try_input(&ClientPaneInputEvent::TextCommit(String::new()))?);
    assert_eq!(terminal_text(&term.next(Duration::ZERO)?), Some("B"));
    data.send(Message::binary(b"\x1b[?2026l".as_slice()))
        .map_err(Error::from)?;
    assert_eq!(
        terminal_text(&term.next(Duration::from_secs(1))?),
        Some("C")
    );
    Ok(())
}

#[test]
fn busy_browser_click_waits_for_queued_pixel_mode_and_writes_once() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let selection = std::sync::Arc::new(());
    term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
    let click = pointer(ClientMouseKind::Down(ClientMouseButton::Left), 7);
    term.next(Duration::ZERO)?;
    for _ in 0..32 {
        data.send(Message::binary(b"\rX".as_slice()))
            .map_err(Error::from)?;
    }
    data.send(Message::binary(b"\x1b[?1003;1006;1016h".as_slice()))
        .map_err(Error::from)?;
    let server = std::thread::spawn(move || -> Result<()> {
        let text = "\x1b[<0;8;4M";
        shared::expect_write(&mut control, text, json!({"bytes_written":text.len()}))?;
        expect_detach(&mut control)?;
        expect_close(&mut control);
        Ok(())
    });
    assert!(!term.try_input(&click)?);
    assert_eq!(terminal_text(&term.next(Duration::ZERO)?), Some("X"));
    assert!(term.try_input(&click)?);
    drop(term);
    assert!(server.join().is_ok_and(|r| r.is_ok()));
    expect_close(&mut data);
    Ok(())
}

fn pointer(kind: ClientMouseKind, x: u32) -> ClientPaneInputEvent {
    ClientPaneInputEvent::Mouse {
        kind,
        position: ClientMousePosition::Pixels {
            x,
            y: 3,
            column: 3,
            row: 1,
        },
        modifiers: 0,
        lines: 1,
        geometry: None,
    }
}

#[test]
fn continuous_output_cannot_starve_an_unsent_click() -> Result<()> {
    for synchronized in [true, false] {
        let (mut term, mut control, mut data) = connection()?;
        let selection = std::sync::Arc::new(());
        term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
        term.next(Duration::ZERO)?;
        data.send(Message::binary(b"\x1b[?1003;1006;1016h".as_slice()))
            .map_err(Error::from)?;
        if synchronized {
            data.send(Message::binary(b"\x1b[?2026h\rX\x1b[?2026l".repeat(100)))
                .map_err(Error::from)?;
        } else {
            for _ in 0..80 {
                data.send(Message::binary(b"\rX".as_slice()))
                    .map_err(Error::from)?;
            }
        }
        let server = std::thread::spawn(move || -> Result<()> {
            let text = "\x1b[<0;8;4M";
            shared::expect_write(&mut control, text, json!({"bytes_written":text.len()}))?;
            expect_detach(&mut control)?;
            expect_close(&mut control);
            Ok(())
        });
        let click = pointer(ClientMouseKind::Down(ClientMouseButton::Left), 7);
        assert!(!term.try_input(&click)?);
        assert_eq!(terminal_text(&term.next(Duration::ZERO)?), Some("X"));
        assert!(term.try_input(&click)?);
        drop(term);
        assert!(server.join().is_ok_and(|r| r.is_ok()));
    }
    Ok(())
}

#[test]
fn hover_deduplicates_encoded_positions_until_a_button_or_mode_change() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let selection = std::sync::Arc::new(());
    term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
    term.next(Duration::ZERO)?;
    data.send(Message::binary(b"\x1b[?1003;1006h".as_slice()))
        .map_err(Error::from)?;
    let server = std::thread::spawn(move || -> Result<()> {
        for text in [
            "\x1b[<35;4;2M",
            "\x1b[<0;4;2M",
            "\x1b[<35;4;2M",
            "\x1b[<35;8;4M",
            "\x1b[<35;9;4M",
            "\x1b[<35;9;4M",
        ] {
            shared::expect_write(&mut control, text, json!({"bytes_written":text.len()}))?;
        }
        expect_detach(&mut control)?;
        expect_close(&mut control);
        Ok(())
    });
    let hover = |x| pointer(ClientMouseKind::Moved, x);
    term.input(&hover(7))?;
    term.input(&hover(8))?;
    term.input(&pointer(ClientMouseKind::Down(ClientMouseButton::Left), 7))?;
    term.input(&hover(7))?;
    data.send(Message::binary(b"\x1b[?1016h".as_slice()))
        .map_err(Error::from)?;
    term.input(&hover(7))?;
    term.input(&hover(8))?;
    term.input(&hover(8))?;
    data.send(Message::binary(b"\x1b[?1003l".as_slice()))
        .map_err(Error::from)?;
    term.next(Duration::ZERO)?;
    term.next(Duration::ZERO)?;
    data.send(Message::binary(b"\x1b[?1003h".as_slice()))
        .map_err(Error::from)?;
    term.input(&hover(8))?;
    drop(term);
    assert!(server.join().is_ok_and(|r| r.is_ok()));
    expect_close(&mut data);
    Ok(())
}
