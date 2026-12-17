// ABOUTME: Check the fixture's binary rule, private root and version line.
// ABOUTME: Nothing here starts a server; the live restart is an ignored test.
use super::*;

#[test]
#[should_panic(expected = "SPACEPORT_REX_TEST_BINARY")]
fn a_missing_binary_names_the_variable_to_set() {
    explicit_binary(None);
}

#[test]
#[should_panic(expected = "absolute executable file")]
fn a_relative_binary_is_refused() {
    explicit_binary(Some(OsString::from("rex")));
}

#[test]
#[should_panic(expected = "absolute executable file")]
fn a_directory_is_not_an_executable() {
    explicit_binary(Some(std::env::temp_dir().into_os_string()));
}

#[test]
fn an_absolute_executable_is_accepted() {
    assert_eq!(
        explicit_binary(Some(OsString::from("/bin/sh"))),
        PathBuf::from("/bin/sh")
    );
}

#[test]
fn a_fixture_owns_a_private_root_that_is_removed_on_drop() {
    let fixture = RexFixture::new();
    for name in ["cache", "config", "data", "home", "state", "tmp"] {
        let path = fixture.dir.join(name);
        assert!(path.is_dir(), "{} is missing", path.display());
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o700
        );
    }
    assert!(fixture.config().is_file());
    assert!(fixture.socket().starts_with(&fixture.dir));
    assert!(fixture.socket().as_os_str().len() < 104);
    let root = fixture.dir.clone();
    drop(fixture);
    assert!(
        !root.exists(),
        "the private root must not outlive its fixture"
    );
}

#[test]
fn a_version_report_yields_its_first_non_empty_line() {
    assert_eq!(
        first_line(b"rex 1.2.3\nbuilt 20260101\n"),
        Some("rex 1.2.3".to_owned())
    );
    assert_eq!(
        first_line(b"\n\n  rex 1.2.3  \n"),
        Some("rex 1.2.3".to_owned())
    );
    assert_eq!(first_line(b""), None);
    assert_eq!(first_line(b"\xff\n"), None);
}

#[test]
fn a_scenario_names_the_platform_and_the_local_transport() {
    let fixture = RexFixture::new();
    let scenario = fixture.scenario();
    assert_eq!(
        scenario.platform,
        format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
    );
    assert_eq!(scenario.transport, "unix");
    assert_eq!(scenario.binary, None);
    let line = scenario.line();
    assert!(line.contains("platform="), "{line}");
    assert!(line.contains("transport=unix"), "{line}");
    assert!(line.contains("no --version line"), "{line}");
    assert!(fixture.address().starts_with("unix:///"));
}
