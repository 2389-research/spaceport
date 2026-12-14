// ABOUTME: Confirm a real Rex export paints the fixture without changing its session.
// ABOUTME: Exercise session targeting and revision refusal before the interactive test.
use super::*;
use std::{fs, path::Path, time::Duration};

#[test]
#[ignore = "requires the isolated probe-rex-macos.sh --terminal server"]
fn passive_export() -> Result<()> {
    let root = std::env::var_os("SPACEPORT_REX_FIXTURE").ok_or(Error::Invalid)?;
    let root = Path::new(&root);
    assert!(
        root.parent() == Some(Path::new("/private/tmp"))
            && root
                .file_name()
                .is_some_and(|n| n.as_encoded_bytes().starts_with(b"rx."))
    );
    let pin = fs::read(root.join("identity.json"))?;
    let created: Value = serde_json::from_slice(&fs::read(root.join("created.json"))?)?;
    let connect = || -> Result<UnixStream> {
        let stream = UnixStream::connect(root.join("fixture.sock"))?;
        let timeout = Some(Duration::from_secs(4));
        stream.set_read_timeout(timeout)?;
        stream.set_write_timeout(timeout)?;
        Ok(stream)
    };
    let mut observer = Control::open(connect()?)?;
    let mut roster = observer.authenticate(&pin)?;
    observer.refresh(&mut roster, true)?;
    let [session] = roster.sessions.as_slice() else {
        return Err(Error::Invalid.into());
    };
    let [block] = session.blocks.as_slice() else {
        return Err(Error::Invalid.into());
    };
    let sid = &session.session_id;
    let bid = &block.block_id;
    let revision = session.revision;
    assert!(session.member_count == 0 && *sid == created["session_id"]);
    assert!(*bid == created["initial_windows"][0]["block_ids"][0]);
    let mut screens = Screens::open(connect()?, &pin)?;
    let moving = |result| matches!(result, Err(crate::Error::Control(Error::Moving)));
    assert!(moving(screens.read(sid, bid, revision.wrapping_add(1))));
    assert!(moving(screens.read(sid, "block:missing", revision)));
    let paint = screens.read(sid, bid, revision)?;
    let line = paint
        .cells
        .rchunks_exact(usize::from(paint.width))
        .nth(1)
        .ok_or(Error::Invalid)?;
    assert!(
        line.iter()
            .take(16)
            .map(|cell| cell.symbol.as_str())
            .collect::<String>()
            == "SPACEPORT-BEFORE"
    );
    assert!(line[17].symbol == "界" && line[18].skip);
    assert!(
        paint
            .cursor
            .is_some_and(|cursor| cursor.x == 0 && cursor.y + 1 == paint.height)
    );
    let mut after = observer.authenticate(&pin)?;
    observer.refresh(&mut after, false)?;
    assert!(after == roster);
    Ok(())
}
