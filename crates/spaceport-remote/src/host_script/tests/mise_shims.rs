use super::*;
use std::os::unix::fs::PermissionsExt as _;

/// A mise shim resolves project config, which can run hooks, so the
/// prelude never puts the shims folder on `PATH` (as SSH discovery skips them).
#[test]
fn the_prelude_never_reaches_a_mise_shim() {
    let home = tempfile::tempdir().unwrap();
    let shims = home.path().join(".local/share/mise/shims");
    std::fs::create_dir_all(&shims).unwrap();
    let shim = shims.join("spaceport-shim-probe");
    std::fs::write(&shim, "#!/bin/sh\nprintf shim\n").unwrap();
    std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut host = Host::new(&ConnectTarget::Local).unwrap();
    host.env = vec![("HOME".into(), home.path().display().to_string())];
    let found = host
        .capture(
            "command -v spaceport-shim-probe || printf missing\n",
            &AtomicBool::new(false),
        )
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&found), "missing");
}
