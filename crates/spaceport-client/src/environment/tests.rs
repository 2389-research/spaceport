//! Where a program this crate starts is found, and that the hook's `PATH` is
//! what it is found on.
#![allow(clippy::unwrap_used)]

use super::*;

/// A predicate that says only `found` exists, standing in for the filesystem.
fn at(found: &'static [&'static str]) -> impl Fn(&Path) -> bool {
    move |candidate: &Path| found.iter().any(|file| candidate == Path::new(file))
}

/// The program the hook test starts. Not one this binary's other tests start:
/// the hook's `PATH` puts this test's directory first for as long as the
/// process runs, so naming a real tool here would redirect them.
const HOOKED: &str = "herdr-test-program";

// The only test in this binary that sets the process-wide hook.
#[test]
fn ssh_children_get_the_application_environment() {
    fn apply(command: &mut Command) {
        command.env("HERDR_TEST_LOGIN_ENVIRONMENT", "1");
        #[cfg(unix)]
        command.env("PATH", hooked_path());
    }
    assert!(set_command_environment(apply));
    assert!(!set_command_environment(|_| {}));
    let command = command(HOOKED);
    // Found on the `PATH` the hook gave it, which is how a bare name stays
    // out of the fork-then-exec path.
    #[cfg(unix)]
    assert_eq!(
        Path::new(command.get_program()),
        hooked_dir().join(HOOKED),
        "the hook's PATH is where the program is found"
    );
    #[cfg(windows)]
    assert!(Path::new(command.get_program()).ends_with("herdr-test-program.exe"));
    assert!(command.get_envs().any(
        |(key, value)| key == "HERDR_TEST_LOGIN_ENVIRONMENT" && value == Some(OsStr::new("1"))
    ));
}

/// The `PATH` the hook hands this crate's children: a directory holding a
/// runnable [`HOOKED`] ahead of this process's, which they keep so the other
/// tests in this binary can still start the tools they use.
#[cfg(unix)]
fn hooked_path() -> &'static OsStr {
    static PATH: OnceLock<OsString> = OnceLock::new();
    PATH.get_or_init(|| {
        let mut dirs = vec![hooked_dir().to_owned()];
        dirs.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        std::env::join_paths(dirs).unwrap()
    })
}

/// A directory holding a runnable [`HOOKED`], for the hook above. It outlives
/// the test because the hook does.
#[cfg(unix)]
fn hooked_dir() -> &'static Path {
    use std::os::unix::fs::PermissionsExt;

    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join(HOOKED);
        std::fs::write(&program, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        dir
    })
    .path()
}

#[cfg(unix)]
#[test]
fn a_program_is_found_on_a_real_path_and_is_absolute() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("ssh");
    std::fs::write(&program, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    // A file without an execute bit is not a program.
    std::fs::write(dir.path().join("no-execute"), "#!/bin/sh\n").unwrap();

    let found = resolve("ssh", Some(dir.path().as_os_str()), None, runnable);
    assert_eq!(found, Some(program));
    assert_eq!(
        resolve("no-execute", Some(dir.path().as_os_str()), None, runnable),
        None
    );
}

// `PATH` splits on `:` here; the Windows `PATH` below splits on `;`, and
// [`locate`] is what searches it there.
#[cfg(unix)]
#[test]
fn a_relative_path_entry_is_searched_from_the_working_directory() {
    // The relative entry is first, so it wins: `exec` searches it rather than
    // skipping to the absolute one behind it.
    assert_eq!(
        resolve(
            "ssh",
            Some(OsStr::new("relative/bin:/opt/bin")),
            Some(Path::new("/work")),
            at(&["/work/relative/bin/ssh", "/opt/bin/ssh"]),
        ),
        Some(PathBuf::from("/work/relative/bin/ssh"))
    );
    // An empty entry is the working directory itself.
    assert_eq!(
        resolve(
            "ssh",
            Some(OsStr::new(":/opt/bin")),
            Some(Path::new("/work")),
            at(&["/work/ssh", "/opt/bin/ssh"]),
        ),
        Some(PathBuf::from("/work/ssh"))
    );
    // Without a working directory a relative entry cannot be made absolute,
    // so it is the one case that is skipped.
    assert_eq!(
        resolve("ssh", Some(OsStr::new("relative/bin")), None, at(&["ssh"])),
        None
    );
}

#[cfg(unix)]
#[test]
fn the_first_path_entry_that_has_it_wins() {
    assert_eq!(
        resolve(
            "ssh",
            Some(OsStr::new("/a/bin:/b/bin")),
            Some(Path::new("/work")),
            |_| true,
        ),
        Some(PathBuf::from("/a/bin/ssh"))
    );
}

#[cfg(unix)]
#[test]
fn an_entry_without_a_runnable_file_is_skipped() {
    // What `exec` does after `EACCES`: keep going down the `PATH`.
    assert_eq!(
        resolve(
            "ssh",
            Some(OsStr::new("/a/bin:/b/bin")),
            Some(Path::new("/work")),
            at(&["/b/bin/ssh"]),
        ),
        Some(PathBuf::from("/b/bin/ssh"))
    );
}

#[cfg(unix)]
#[test]
fn a_program_with_a_separator_is_a_path_and_is_not_searched() {
    assert_eq!(
        resolve("/usr/bin/ssh", None, None, |_| false),
        Some(PathBuf::from("/usr/bin/ssh"))
    );
    // Relative, so `exec` joins it to the working directory.
    assert_eq!(
        resolve(
            "bin/ssh",
            Some(OsStr::new("")),
            Some(Path::new("/work")),
            |_| false
        ),
        Some(PathBuf::from("/work/bin/ssh"))
    );
}

#[cfg(not(windows))]
#[test]
fn a_missing_program_keeps_its_name_for_the_start_to_fail() {
    assert_eq!(
        resolve(
            "no-such-program",
            Some(OsStr::new("/opt/bin")),
            Some(Path::new("/work")),
            |_| false,
        ),
        None
    );
    // Nothing ran it, so the start reports not found, as it always has.
    assert_eq!(
        located("no-such-program", Some(OsStr::new("/opt/bin"))),
        OsString::from("no-such-program")
    );
}

#[cfg(windows)]
#[test]
fn openssh_is_the_system_copy_then_the_first_path_entry() {
    let path = std::env::join_paths([
        r"relative\bin",
        r"C:\Program Files\Git\usr\bin",
        r"C:\OpenSSH",
    ])
    .unwrap();
    let root = OsStr::new(r"C:\Windows");
    let cwd = Path::new(r"C:\work");
    // Git's MSYS `ssh` leading PATH never shadows the system copy.
    assert_eq!(
        locate(
            "ssh",
            Some(&path),
            Some(root),
            Some(cwd),
            at(&[
                r"C:\Program Files\Git\usr\bin\ssh.exe",
                r"C:\Windows\System32\OpenSSH\ssh.exe"
            ])
        ),
        Path::new(r"C:\Windows\System32\OpenSSH\ssh.exe")
    );
    // Without the optional feature, PATH decides, in order, and a relative
    // entry is searched from this process's directory, as `exec` does.
    assert_eq!(
        locate(
            "ssh-keygen",
            Some(&path),
            Some(root),
            Some(cwd),
            at(&[
                r"C:\work\relative\bin\ssh-keygen.exe",
                r"C:\Program Files\Git\usr\bin\ssh-keygen.exe",
                r"C:\OpenSSH\ssh-keygen.exe"
            ])
        ),
        Path::new(r"C:\work\relative\bin\ssh-keygen.exe")
    );
    assert_eq!(
        locate(
            "ssh-keygen",
            Some(&path),
            Some(root),
            Some(cwd),
            at(&[r"C:\OpenSSH\ssh-keygen.exe"])
        ),
        Path::new(r"C:\OpenSSH\ssh-keygen.exe")
    );
    assert_eq!(
        locate(
            "ssh",
            Some(&path),
            None,
            Some(cwd),
            at(&[r"C:\Windows\System32\OpenSSH\ssh.exe"])
        ),
        Path::new("ssh.exe")
    );
    assert_eq!(
        locate("ssh", Some(&path), Some(root), Some(cwd), at(&[])),
        Path::new("ssh.exe")
    );
}
