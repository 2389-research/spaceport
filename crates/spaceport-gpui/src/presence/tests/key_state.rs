//! The private key state file: its mode, that it reloads to one instance, and
//! that malformed files are refused without quoting their bytes.
use super::*;

#[test]
fn a_key_file_is_private_and_reloads_to_the_same_instance() {
    let state = State::new();
    let first = KeyState::load_or_create(&state.key).unwrap();
    let instance = first.key.instance();
    #[cfg(unix)]
    assert_eq!(mode(&state.key), 0o600);

    let second = KeyState::load_or_create(&state.key).unwrap();
    assert_eq!(second.key.instance(), instance);
    assert_eq!(second.sequence, 0);
}

#[cfg(unix)]
#[test]
fn an_existing_loose_key_file_is_narrowed_to_private() {
    let state = State::new();
    KeyState::load_or_create(&state.key).unwrap();
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&state.key, fs::Permissions::from_mode(0o644)).unwrap();
    }

    KeyState::load_or_create(&state.key).unwrap();
    assert_eq!(mode(&state.key), 0o600);
}

#[test]
fn a_malformed_key_file_is_refused_without_quoting_its_bytes() {
    let state = State::new();
    fs::create_dir_all(&state.state).unwrap();
    fs::write(&state.key, b"not-a-key-and-not-a-secret").unwrap();

    let error = match KeyState::load_or_create(&state.key) {
        Ok(_) => panic!("garbage was read as a key"),
        Err(error) => error,
    };
    let text = error.to_string();
    assert!(matches!(error, Error::Key { .. }));
    assert!(!text.contains("not-a-key"));
    assert!(std::error::Error::source(&error).is_some());
}

#[test]
fn an_oversized_or_empty_key_file_is_refused() {
    let state = State::new();
    fs::create_dir_all(&state.state).unwrap();
    fs::write(&state.key, vec![0u8; KEY_LIMIT as usize + 1]).unwrap();
    match KeyState::load_or_create(&state.key) {
        Err(Error::TooLong { len, limit, .. }) => {
            assert_eq!(len, KEY_LIMIT + 1);
            assert_eq!(limit, KEY_LIMIT);
        }
        Ok(_) => panic!("an oversized key file was read"),
        Err(other) => panic!("an oversized key file was refused as {other}"),
    }

    fs::write(&state.key, [0u8; 4]).unwrap();
    assert!(matches!(
        KeyState::load_or_create(&state.key),
        Err(Error::EmptyKeyFile { .. })
    ));
}

#[cfg(unix)]
#[test]
fn a_link_is_not_a_key_file() {
    let state = State::new();
    fs::create_dir_all(&state.state).unwrap();
    let target = state.state.join("real-key");
    fs::write(&target, b"other").unwrap();
    std::os::unix::fs::symlink(&target, &state.key).unwrap();

    assert!(matches!(
        KeyState::load_or_create(&state.key),
        Err(Error::NotFile { .. })
    ));
}
