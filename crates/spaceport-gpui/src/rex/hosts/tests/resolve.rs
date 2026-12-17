//! Name the saved device a command line asked for, by its label or its address.
use super::*;

#[test]
fn a_saved_label_and_its_address_each_name_the_one_device() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let saved = host("lab", "Lab");
    save_in(dir, &saved)?;
    let hosts = load_from(dir)?;
    assert_eq!(resolve_in(&hosts, "Lab")?, saved);
    assert_eq!(resolve_in(&hosts, "lab")?, saved);
    Ok(())
}

#[test]
fn a_name_that_answers_twice_is_refused_rather_than_guessed() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    // One device is named perf and another is addressed by it: two devices, so
    // the name alone names neither.
    save_in(dir, &host("lab", "perf"))?;
    save_in(dir, &host("perf", "perf box"))?;
    let hosts = load_from(dir)?;
    assert!(matches!(resolve_in(&hosts, "perf"), Err(Error::Ambiguous)));
    // The address of either still names it.
    assert_eq!(resolve_in(&hosts, "lab")?.label, "perf");
    assert_eq!(resolve_in(&hosts, "perf box")?.target, "perf");
    Ok(())
}

#[test]
fn a_name_no_device_answers_to_is_missing() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    let hosts = load_from(dir)?;
    assert!(matches!(resolve_in(&hosts, "Box"), Err(Error::Missing)));
    assert!(matches!(
        resolve_in(&Vec::new(), "Lab"),
        Err(Error::Missing)
    ));
    Ok(())
}
