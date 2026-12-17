// ABOUTME: Verify the first terminal stream bytes and the live boundary on the Mac fixture.
// ABOUTME: Never log tickets, tokens, terminal bytes or data channel messages.
use super::*;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use std::{fs, os::unix::net::UnixStream, path::Path};

const DATA: &str = "rex.data.terminal.v1";

fn connect(socket: &Path) -> Result<UnixStream> {
    let stream = UnixStream::connect(socket)?;
    let timeout = Some(Duration::from_secs(4));
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    Ok(stream)
}

fn binary(stream: &mut WebSocket<UnixStream>) -> Result<Vec<u8>> {
    loop {
        match stream.read().map_err(Error::from)? {
            Message::Ping(_) => stream.flush().map_err(Error::from)?,
            Message::Binary(data) if (1..=65536).contains(&data.len()) => return Ok(data.to_vec()),
            _ => return Err(Error::Invalid.into()),
        }
    }
}

#[derive(Deserialize)]
struct Ticket {
    ticket: String,
}

#[test]
#[ignore = "requires the isolated probe-rex-macos.sh --terminal server"]
fn snapshot_then_output() {
    let result = check_stream();
    if let Err(crate::Error::Surface(err)) = &result {
        panic!("{err}")
    }
    assert!(
        result.is_ok(),
        "Rex terminal stream did not match the fixture"
    );
}

fn check_stream() -> Result<()> {
    let root = std::env::var_os("SPACEPORT_REX_FIXTURE").ok_or(Error::Invalid)?;
    let root = Path::new(&root);
    assert!(
        root.starts_with("/private/tmp")
            && root
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("rx."))
    );
    let socket = root.join("fixture.sock");
    let pin = fs::read(root.join("identity.json"))?;
    let created: Value = serde_json::from_slice(&fs::read(root.join("created.json"))?)?;
    let mut control = Control::open(connect(&socket)?)?;
    let mut roster = control.authenticate(&pin)?;
    control.refresh(&mut roster, true)?;
    let [session] = roster.sessions.as_slice() else {
        return Err(Error::Invalid.into());
    };
    let [block] = session.blocks.as_slice() else {
        return Err(Error::Invalid.into());
    };
    assert!(
        session.member_count == 0
            && session.label == "terminal"
            && session.session_id == created["session_id"]
    );
    assert!(
        block.block_id == created["initial_windows"][0]["block_ids"][0]
            && block.attention() == Some(crate::State::Working)
    );
    control.call("session.attach", json!({"session_id":session.session_id}))?;
    let ticket: Ticket = control
        .call(
            "data.connect",
            json!({
                "session_id":session.session_id,"block_id":block.block_id,
                "data_ref_id":"terminal","subprotocol":DATA
            }),
        )?
        .decode()?;
    let mut hello = vec![1];
    URL_SAFE_NO_PAD
        .decode_vec(ticket.ticket, &mut hello)
        .map_err(|_| Error::Invalid)?;
    assert!(hello.len() == 17);
    let (mut data, welcome) = handshake(&socket, hello)?;
    let nonce = u64::from_le_bytes(welcome[24..32].try_into().map_err(|_| Error::Invalid)?);
    assert!(nonce != 0);
    let mut display = crate::surface::Stream::new(nonce)?;
    let initial_bytes = read_initial(&mut data, &mut display)?;
    let initial = display.emulator().ok_or(Error::Invalid)?;
    check_cells(initial, "", 2)?;
    check_export(
        &mut control,
        initial.size(),
        &session.session_id,
        &block.block_id,
    )?;
    verify_handoff(
        root,
        &socket,
        &pin,
        crate::State::Working,
        crate::State::Done,
    )?;
    assert!(root.join("queries.ok").is_file(), "missing cursor replies");
    assert!(fs::read(root.join("queries.ok"))?.as_slice() == b"1 16\n");
    // Count every consumed byte through the final control sequence, including invisible output.
    let received = initial_bytes + read_until(&mut data, &mut display, b"\x1b[0m")?;
    check_cells(
        display.emulator().ok_or(Error::Invalid)?,
        "SPACEPORT-AFTER",
        2,
    )?;
    drop(data);
    verify_handoff(
        root,
        &socket,
        &pin,
        crate::State::Done,
        crate::State::Working,
    )?;
    let mut resume = vec![2];
    resume.extend_from_slice(&welcome[1..17]);
    resume.extend_from_slice(&(received as u64).to_le_bytes());
    let (mut data, resumed) = handshake(&socket, resume)?;
    assert!(resumed[24..] == welcome[24..] && resumed[1..17] != welcome[1..17]);
    read_until(&mut data, &mut display, b"\x1b[0m")?;
    check_cells(
        display.emulator().ok_or(Error::Invalid)?,
        "SPACEPORT-AFTER-RESUMED",
        2,
    )?;
    data.close(None).map_err(Error::from)?;
    control.socket.close(None).map_err(Error::from)?;
    Ok(())
}

fn check_export(
    control: &mut Control<UnixStream>,
    size: spaceport_terminal::Size,
    session_id: &str,
    block_id: &str,
) -> Result<()> {
    // Independently redraw Rex's VT export while the synthetic writer is parked.
    let export: Value = control
        .call(
            "com.superlogical.terminal.format",
            json!({
                "session_id": session_id, "block_id": block_id,
                "args": {
                    "format": "vt", "extra_cursor": true, "extra_modes": true,
                    "extra_style": true, "trim": false
                }
            }),
        )?
        .decode()?;
    let mut reference = spaceport_terminal::Emulator::new(size, 10_000);
    reference.feed(export["content"].as_str().ok_or(Error::Invalid)?.as_bytes());
    // Rex's VT export spells ANSI red as indexed color 1.
    check_cells(&mut reference, "", (1 << 24) | 1)?;
    Ok(())
}

fn handshake(socket: &Path, request: Vec<u8>) -> Result<(WebSocket<UnixStream>, Vec<u8>)> {
    let mut data = upgrade(connect(socket)?, "ws://localhost/api/data", DATA, 65536)?;
    data.send(Message::Binary(request.into()))
        .map_err(Error::from)?;
    let welcome = binary(&mut data)?;
    if let [0x82, reason] = welcome.as_slice() {
        panic!("Rex rejected data handshake with code {reason}")
    }
    assert!(welcome.len() == 32 && welcome[0] == 0x81 && welcome[17..20] == [0; 3]);
    Ok((data, welcome))
}

fn read_initial(
    data: &mut WebSocket<UnixStream>,
    display: &mut crate::surface::Stream,
) -> Result<usize> {
    let mut remaining = MAX_ROSTER_BYTES;
    while display.emulator().is_none() {
        let chunk = binary(data)?;
        remaining = remaining
            .checked_sub(chunk.len())
            .ok_or(crate::Error::TooLarge)?;
        for byte in chunk {
            display.feed(&[byte])?;
        }
    }
    Ok(MAX_ROSTER_BYTES - remaining)
}

fn read_until(
    data: &mut WebSocket<UnixStream>,
    display: &mut crate::surface::Stream,
    marker: &[u8],
) -> Result<usize> {
    let mut bytes = Vec::new();
    loop {
        let chunk = binary(data)?;
        if bytes.len() + chunk.len() > MAX_ROSTER_BYTES {
            return Err(crate::Error::TooLarge);
        }
        display.feed(&chunk)?;
        let start = bytes.len().saturating_sub(marker.len() - 1);
        bytes.extend(chunk);
        if find(&bytes[start..], marker).is_some() {
            return Ok(bytes.len());
        }
    }
}

fn check_cells(
    emulator: &mut spaceport_terminal::Emulator,
    expected: &str,
    red: u32,
) -> Result<()> {
    let live = !expected.is_empty();
    use spaceport_terminal::{BOLD, Damage, Scroll};
    let size = emulator.size();
    assert!(size.rows() > 2 && usize::from(size.cols()) > expected.len().max(19));
    assert!(emulator.modes().bracketed_paste != live && emulator.modes().app_cursor != live);
    assert_eq!(
        emulator.scroll_metrics().history + usize::from(size.rows()),
        98
    );
    emulator.scroll(Scroll::Top);
    let frame = loop {
        let metrics = emulator.scroll_metrics();
        let Damage::Full(page) = emulator.take_damage() else {
            panic!("missing paint")
        };
        let first = metrics.history - metrics.offset;
        for (index, line) in page
            .cells
            .chunks_exact(usize::from(size.cols()))
            .enumerate()
        {
            let number = first + index;
            if number < 96 {
                assert!(
                    line.iter()
                        .take(10)
                        .map(|c| c.symbol.as_str())
                        .collect::<String>()
                        == format!("history-{number:02}")
                );
            }
        }
        if metrics.offset == 0 {
            break page;
        }
        emulator.scroll(Scroll::PageDown);
        assert!(emulator.scroll_metrics().offset < metrics.offset);
    };
    let mut lines = frame.cells.rchunks_exact(usize::from(size.cols()));
    let last = lines.next().ok_or(Error::Invalid)?;
    let before = lines.next().ok_or(Error::Invalid)?;
    assert!(
        before
            .iter()
            .take(16)
            .map(|c| c.symbol.as_str())
            .collect::<String>()
            == "SPACEPORT-BEFORE"
    );
    assert!(before[0].modifier & BOLD != 0);
    assert_eq!(before[0].fg, red);
    assert!(before[17].symbol == "界" && before[18].skip);
    let cursor = frame.cursor.ok_or(Error::Invalid)?;
    assert_eq!(
        (cursor.x, cursor.y, cursor.visible),
        (expected.len() as u16, size.rows() - 1, true)
    );
    assert!(
        last.iter()
            .map(|c| c.symbol.as_str())
            .collect::<String>()
            .trim_end()
            == expected
    );
    Ok(())
}

// Hold a passive snapshot across the real program's transition. The later reply
// must include the event and agree with the result of applying it exactly once.
fn verify_handoff(
    root: &Path,
    socket: &Path,
    pin: &[u8],
    initial: crate::State,
    expected: crate::State,
) -> Result<()> {
    let mut passive = Control::open(connect(socket)?)?;
    let mut view = passive.authenticate(pin)?;
    let (start, marks) = passive.refresh(&mut view, true)?;
    let session = &view.sessions[0];
    let block = &session.blocks[0];
    assert!(session.member_count == 1 && block.attention() == Some(initial));
    let target = json!({"session_id":session.session_id,"block_id":block.block_id,"args":{}});
    let before = marks[&block.block_id];
    fs::write(root.join("advance"), b"go\n")?;
    loop {
        let text = passive.text()?;
        passive.inbox.receive(&text, "")?;
        match passive.inbox.reconcile(&mut view, start, &marks)? {
            Outcome::Unchanged => continue,
            // The fixture never changes a view, so either refresh needs a new read.
            Outcome::Refresh | Outcome::Rescan(_) => return Err(Error::Moving.into()),
            Outcome::Changed => break,
        }
    }
    let event = passive.inbox.last;
    let reply = passive.call(crate::api::STATUS, target)?;
    assert!(before < event && event <= reply.seq);
    let status: crate::Status = reply.decode()?;
    assert!(
        status.attention() == expected
            && view.sessions[0].blocks[0].status.as_ref() == Some(&status)
    );
    passive.socket.close(None).map_err(Error::from)?;
    Ok(())
}

fn find(bytes: &[u8], pattern: &[u8]) -> Option<usize> {
    bytes
        .windows(pattern.len())
        .position(|part| part == pattern)
}
