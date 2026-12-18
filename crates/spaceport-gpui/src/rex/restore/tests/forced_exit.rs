//! Prove a save a forced exit interrupted leaves the last whole record.

use super::*;
use std::io::Write;

#[test]
fn an_interrupted_save_leaves_the_previous_record_whole() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let previous = saved_record(vec![saved("lab")]);
    save_in(dir, &previous)?;
    let whole = fs::read(dir.join(FILE))?;
    // A save writes a private sibling beside the record and renames it over
    // it. A forced exit between those two steps leaves the sibling behind with
    // however much of the newer layout reached the disk, and leaves the record
    // the last complete save wrote. The two cases are then indistinguishable,
    // which is the point: the newer layout is simply not there yet, and the
    // older one still names a pane a roster can answer for.
    let newer = serde_json::to_vec(&saved_record(vec![saved("bench")]))?;
    for torn in [&newer[..newer.len() / 2], &newer[..]] {
        let mut sibling = tempfile::NamedTempFile::new_in(dir)?;
        sibling.write_all(torn)?;
        sibling.flush()?;
        let (_, path) = sibling.keep().map_err(|error| error.error)?;
        assert_eq!(load_from(dir)?, Some(previous.clone()));
        assert_eq!(fs::read(dir.join(FILE))?, whole);
        fs::remove_file(path)?;
    }
    // A sibling a crash left behind does not stand in the way of the next save.
    let mut leftover = tempfile::NamedTempFile::new_in(dir)?;
    leftover.write_all(&newer)?;
    leftover.flush()?;
    let (_, path) = leftover.keep().map_err(|error| error.error)?;
    let next = saved_record(vec![saved("box")]);
    save_in(dir, &next)?;
    assert_eq!(load_from(dir)?, Some(next));
    fs::remove_file(path)?;
    Ok(())
}
