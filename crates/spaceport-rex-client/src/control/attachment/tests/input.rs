// ABOUTME: Encode long-session editing and paste input over the attachment seam.
// ABOUTME: Cover Pi Backspace, wide, combining and zero-width text, and paste boundaries.
use super::*;
use spaceport_backend::{ClientKeyCode, ClientKeyKind, ClientPaneInputEvent};
use spaceport_terminal::input::{ALT, CONTROL};

fn key(code: ClientKeyCode, modifiers: u8, kind: ClientKeyKind) -> ClientPaneInputEvent {
    ClientPaneInputEvent::Key {
        code,
        modifiers,
        kind,
        repeat_count: 1,
        shifted_codepoint: None,
        generated_text: None,
        tracks_release: false,
        physical_key_id: None,
        windows_record: None,
    }
}

fn backspace(modifiers: u8) -> ClientPaneInputEvent {
    key(ClientKeyCode::Backspace, modifiers, ClientKeyKind::Press)
}

#[test]
fn editing_keys_and_unicode_text_encode_their_bytes() -> Result<()> {
    let (mut term, _control, _data) = connection()?;
    let emulator = term.display.emulator().ok_or(Error::Invalid)?;
    assert_eq!(encode(emulator, &backspace(0))?, "\x7f");
    assert_eq!(
        encode(
            emulator,
            &key(ClientKeyCode::Backspace, 0, ClientKeyKind::Repeat)
        )?,
        "\x7f"
    );
    assert_eq!(encode(emulator, &backspace(CONTROL))?, "\x08");
    assert_eq!(encode(emulator, &backspace(ALT))?, "\x1b\x7f");
    for (text, expected) in [
        ("漢", "漢"),
        ("漢字", "漢字"),
        ("e\u{301}", "e\u{301}"),
        ("a\u{200b}b", "a\u{200b}b"),
        ("👩\u{200d}💻", "👩\u{200d}💻"),
    ] {
        assert_eq!(
            encode(emulator, &ClientPaneInputEvent::TextCommit(text.to_owned()))?,
            expected
        );
    }
    Ok(())
}

#[test]
fn bracketed_paste_boundaries_cannot_be_closed_early() -> Result<()> {
    let (mut term, _control, _data) = connection()?;
    let emulator = term.display.emulator().ok_or(Error::Invalid)?;
    assert_eq!(
        encode(
            emulator,
            &ClientPaneInputEvent::Paste("one\ntwo\r\nthree".into())
        )?,
        "one\rtwo\rthree"
    );
    term.display.feed(b"\x1b[?2004h")?;
    let emulator = term.display.emulator().ok_or(Error::Invalid)?;
    assert_eq!(
        encode(
            emulator,
            &ClientPaneInputEvent::Paste("a\x1b[201~b\x1b[200~c\n".into())
        )?,
        "\x1b[200~a[201~b[200~c\n\x1b[201~"
    );
    assert_eq!(
        encode(emulator, &ClientPaneInputEvent::Paste(String::new()))?,
        "\x1b[200~\x1b[201~"
    );
    assert_eq!(
        encode(emulator, &ClientPaneInputEvent::Paste("x\r\ny".into()))?,
        "\x1b[200~x\r\ny\x1b[201~"
    );
    Ok(())
}

#[test]
fn shared_unicode_edits_and_paste_reach_the_host_in_byte_order() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    let selection = std::sync::Arc::new(());
    term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
    let server = std::thread::spawn(move || -> Result<()> {
        for text in [
            "漢字",
            "e\u{301}",
            "a\u{200b}b",
            "\x7f",
            "\x1b[200~pasted\r\nline\x1b[201~",
        ] {
            shared::expect_write(&mut control, text, json!({"bytes_written":text.len()}))?;
        }
        expect_detach(&mut control)?;
        expect_close(&mut control);
        Ok(())
    });
    term.input(&ClientPaneInputEvent::TextCommit("漢字".into()))?;
    term.input(&ClientPaneInputEvent::TextCommit("e\u{301}".into()))?;
    term.input(&ClientPaneInputEvent::TextCommit("a\u{200b}b".into()))?;
    term.input(&backspace(0))?;
    term.display.feed(b"\x1b[?2004h")?;
    term.input(&ClientPaneInputEvent::Paste("pasted\r\nline".into()))?;
    drop(term);
    assert!(server.join().is_ok_and(|result| result.is_ok()));
    expect_close(&mut data);
    Ok(())
}
