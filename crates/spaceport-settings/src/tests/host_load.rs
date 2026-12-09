use super::*;

#[test]
fn host_load_shows_unless_turned_off() -> anyhow::Result<()> {
    assert!(Config::default().show_host_load);
    assert!(Config::parse("")?.show_host_load);
    assert!(Config::parse(DEFAULT_CONFIG)?.show_host_load);
    assert!(!Config::parse("show_host_load = false")?.show_host_load);
    Ok(())
}
