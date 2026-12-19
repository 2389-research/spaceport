// ABOUTME: Keep unattended test input separate from ordinary desktop launches.
// ABOUTME: Reject a mismatched directory or an implicit Herdr endpoint before opening a window.
use super::*;
use crate::cli::LaunchMode;

#[::std::prelude::v1::test]
fn targets_use_exact_session_and_block_even_when_rows_reorder() {
    let mut monitor = Monitor::default();
    let mut sample = crate::rex::tests::sample();
    sample.rows.truncate(2);
    sample.rows[1].key.0 = "second".into();
    for row in &mut sample.rows {
        row.detached = false;
    }
    sample.rows.reverse();
    monitor.publish(sample);
    let first = ("s".into(), "a".into());
    let second = ("second".into(), "b".into());
    assert!(allows(&monitor, &first));
    assert!(allows(&monitor, &second));
    assert!(!allows(&monitor, &("s".into(), "b".into())));
    assert!(!allows(&monitor, &("second".into(), "a".into())));
    if let Some(observation) = &mut monitor.observation {
        observation.rows[0].detached = true;
    }
    assert!(!allows(&monitor, &second));
    assert!(allows(&monitor, &first));
    monitor.session.set_health(Health::Stale);
    assert!(!allows(&monitor, &first));
}

#[::std::prelude::v1::test]
fn reject_empty_duplicate_or_excess_launch_targets() {
    let receipt = |s: &str, b: &str| serde_json::json!({"session_id":s,"initial_windows":[{"block_ids":[b]}]});
    let a = receipt("s", "a");
    let b = receipt("t", "b");
    let parse = |rows| {
        Attachment::decode(
            PathBuf::new(),
            mpsc::channel().0,
            &serde_json::to_vec(&rows).unwrap_or_default(),
        )
    };
    assert!(parse(vec![&a]).is_ok());
    assert!(parse(vec![&a, &b]).is_ok());
    assert!(parse(vec![]).is_err());
    assert!(parse(vec![&a, &a]).is_err());
    assert!(parse(vec![&a, &b, &a]).is_err());
}

#[::std::prelude::v1::test]
fn interactive_launch_binds_the_private_directory_and_rejects_the_driver() {
    let pin = Path::new("/private/tmp/rx.abcdef/identity.json");
    let target = ConnectTarget::Socket("/private/tmp/rx.abcdef/unbound.sock".into());
    let mode = LaunchMode::Normal;
    assert!(Fixture::select(&target, pin, &mode, "interactive").is_ok());
    assert!(Fixture::select(&target, pin, &mode, "desktop").is_err());
    assert!(Fixture::select(&ConnectTarget::Local, pin, &mode, "interactive").is_err());
    let other = Path::new("/private/tmp/rx.123456/identity.json");
    assert!(Fixture::select(&target, other, &mode, "interactive").is_err());
    #[cfg(feature = "integration-test")]
    {
        let mode = LaunchMode::Integration;
        assert!(Fixture::select(&target, pin, &mode, "interactive").is_err());
        assert!(Fixture::select(&target, pin, &mode, "desktop").is_ok());
    }
}
