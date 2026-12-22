//! A disabled device is never restored: no quit records it and no save keeps it.
use super::*;

/// A saved device that is opted into connecting by itself, switched on or off.
fn row(target: &str, label: &str, enabled: bool) -> Host {
    let mut host = Host::new(target, label, &serde_json::to_vec(&probe()).unwrap()).unwrap();
    host.automatic = true;
    host.enabled = enabled;
    host
}

#[gpui::test]
async fn a_disabled_device_is_not_recorded_by_its_own_quit(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        // The device is saved, opted into connecting by itself and connected:
        // the switch is the only thing keeping it out of a restart.
        cx.set_global(RexDevices::with_hosts(vec![row("lab", "Lab", false)]));
        live("lab", roster("studio", "docs"), "b", cx);
        assert!(capture(cx).devices.is_empty());
    });
}

#[test]
fn a_quit_after_a_disable_does_not_write_the_layout_back() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    // `rex devices disable` switched the device off and pruned its layout while
    // the app still held it as the automatic device it was.
    crate::rex::hosts::save_in(dir, &row("lab", "Lab", false))?;
    crate::rex::hosts::save_in(dir, &row("box", "Box", true))?;
    save_in(dir, &saved_record(vec![saved("box")]))?;
    merge_in(dir, &saved_record(vec![saved("lab"), saved("box")]))?;
    // The capture still names the disabled device, and the catalog it is
    // reconciled with opens only the other one.
    assert_eq!(
        load_from(dir)?
            .unwrap_or_else(|| panic!("the save wrote no record"))
            .devices,
        [saved("box")]
    );
    Ok(())
}
