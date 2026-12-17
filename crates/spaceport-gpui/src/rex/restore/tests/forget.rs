//! Drop the layout a forgotten device left, and only that one.
use super::*;

#[test]
fn a_forgotten_device_loses_its_layout_and_no_other() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &saved_record(vec![saved("lab"), saved("box")]))?;
    assert!(forget_in(dir, "lab")?);
    let left = load_from(dir)?.unwrap_or_else(|| panic!("the record still names another device"));
    assert_eq!(left.devices, [saved("box")]);
    // The record is a save of its own, so it says when it was last written.
    assert!(left.saved_at > 7);
    Ok(())
}

#[test]
fn a_record_that_names_no_such_device_is_left_byte_for_byte() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &saved_record(vec![saved("box")]))?;
    let before = fs::read(dir.join(FILE))?;
    assert!(!forget_in(dir, "lab")?);
    assert_eq!(fs::read(dir.join(FILE))?, before);
    Ok(())
}

#[test]
fn nothing_saved_is_nothing_to_drop() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    assert!(!forget_in(temp.path(), "lab")?);
    Ok(())
}
