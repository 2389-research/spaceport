use super::*;

// A test that asks for isolation resolves a configuration root of its own,
// so nothing it loads or saves can reach the user's settings (#300). The
// isolation is explicit, and a process that never asked keeps resolving the
// paths its environment names — a GUI a live test launches included. One
// test covers both directions in order, because the isolation is process
// state and parallel test threads would race two tests over it.

#[test]
fn a_test_that_asks_resolves_a_configuration_root_of_its_own_and_the_unasked_did_not() {
    // Before asking: `config_root` is the environment's own resolution (env
    // var, else the login-shell fallback `local_var` provides), and two
    // resolutions agree — no private root exists yet.
    let before = crate::local_path::config_root().unwrap();
    assert_eq!(
        crate::local_path::config_root().unwrap(),
        before,
        "config_root moved between resolutions"
    );
    // `local_var` answers the env var when named; unset is allowed (the
    // fallback lives inside config_root's chain), so only assert what the
    // contract promises: asking is what redirects, not the absence of asking.
    if env::var_os("XDG_CONFIG_HOME").is_some() {
        assert_eq!(
            local_var("XDG_CONFIG_HOME").map(PathBuf::from),
            Some(before.clone()),
            "an unasked process invented a private root"
        );
    }

    // After asking: the root is the private one, never the one the process
    // environment names, and every resolution in the process agrees on it.
    let isolated = isolate_config_home_for_tests().to_path_buf();
    assert!(isolated.is_absolute() && isolated.starts_with(env::temp_dir()));
    assert_ne!(
        isolated, before,
        "isolation resolved the environment's root"
    );
    assert_eq!(
        local_var("XDG_CONFIG_HOME").map(PathBuf::from),
        Some(isolated.clone()),
        "two resolutions in one process named different directories"
    );
    assert_eq!(crate::local_path::config_root().unwrap(), isolated);
    if let Ok(named) = crate::local_path::named_config_root() {
        assert_ne!(named, isolated, "a test resolved the user's own root");
    }
}
