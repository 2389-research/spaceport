use super::*;

#[test]
fn the_core_groups_section_shows_unless_turned_off() -> anyhow::Result<()> {
    assert!(Config::default().show_core_groups);
    assert!(Config::parse("")?.show_core_groups);
    assert!(Config::parse(DEFAULT_CONFIG)?.show_core_groups);
    assert!(!Config::parse("show_core_groups = false")?.show_core_groups);
    Ok(())
}
