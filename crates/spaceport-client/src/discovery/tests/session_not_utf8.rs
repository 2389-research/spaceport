use super::*;
use std::os::unix::ffi::OsStringExt;

/// A `HERDR_SESSION` that is not UTF-8 names no session this client can
/// reach; falling back to `default` would attach to another one.
#[test]
fn a_session_that_is_not_utf8_is_refused_rather_than_defaulted() {
    let var = |name: &str| match name {
        "XDG_CONFIG_HOME" => Some("/config".into()),
        "HERDR_SESSION" => Some(OsString::from_vec(b"work-\xff".to_vec())),
        _ => None,
    };
    let error = ConnectTarget::Local.socket_path_with(var).unwrap_err();
    assert!(matches!(error, Error::SessionNotUtf8), "{error:?}");
    assert!(error.to_string().contains("HERDR_SESSION"), "{error}");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    let error = ConnectTarget::Local
        .local_session_socket_path_with(var)
        .unwrap_err();
    assert!(matches!(error, Error::SessionNotUtf8), "{error:?}");
}
