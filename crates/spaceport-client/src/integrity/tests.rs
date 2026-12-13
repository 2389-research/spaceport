use super::*;

/// `ERROR_ACCESS_DENIED`, as the pipe open and the lock open report it.
fn denied() -> io::Error {
    io::Error::from_raw_os_error(if cfg!(windows) { 5 } else { 13 })
}

fn low_integrity(error: &io::Error) -> Option<&LowIntegrity> {
    error.get_ref()?.downcast_ref::<LowIntegrity>()
}

#[test]
fn a_denial_below_medium_integrity_names_the_level_and_keeps_the_cause() {
    let original = denied().raw_os_error();
    let error = explain(denied(), || Ok(0x1000));
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    let explained = low_integrity(&error).expect("explained");
    assert_eq!(explained.rid, 0x1000);
    assert_eq!(explained.source.raw_os_error(), original);
    let text = error.to_string();
    assert!(text.contains("below medium integrity"), "{text}");
    assert!(text.contains("0x1000"), "{text}");
}

#[test]
fn untrusted_level_is_below_medium_too() {
    let error = explain(denied(), || Ok(0));
    assert_eq!(low_integrity(&error).map(|e| e.rid), Some(0));
}

#[test]
fn medium_and_higher_levels_leave_the_denial_alone() {
    for rid in [MEDIUM, 0x2100, 0x3000, 0x4000] {
        let error = explain(denied(), || Ok(rid));
        assert!(low_integrity(&error).is_none(), "{rid:#x}");
        assert_eq!(error.raw_os_error(), denied().raw_os_error());
    }
}

#[test]
fn other_errors_never_read_the_level() {
    let error = explain(io::ErrorKind::NotFound.into(), || {
        panic!("the level is only read for a denial")
    });
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
}

#[test]
fn an_unreadable_level_keeps_the_native_denial() {
    let error = explain(denied(), || Err(io::ErrorKind::Other.into()));
    assert!(low_integrity(&error).is_none());
    assert_eq!(error.raw_os_error(), denied().raw_os_error());
}

/// The level the explanation relies on reads on a real token. Test
/// runners are never below medium, so their denials stay as they were.
#[cfg(windows)]
#[test]
fn this_process_reads_at_least_medium_integrity() {
    let rid = crate::private_endpoint::integrity_rid().unwrap();
    assert!(rid >= MEDIUM, "{rid:#x}");
}
