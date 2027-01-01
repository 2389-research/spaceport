#![allow(clippy::unwrap_used)]

use super::*;

#[test]
fn a_fence_is_written_alone_in_a_private_folder_named_by_what_it_holds() {
    let first = write_page(b"<h1>one</h1>").unwrap();
    let again = write_page(b"<h1>one</h1>").unwrap();
    let other = write_page(b"<h1>two</h1>").unwrap();
    assert_eq!(first, again, "the same page reuses its file");
    assert_ne!(
        first.parent(),
        other.parent(),
        "each page has its own folder"
    );
    assert_eq!(first.file_name().unwrap(), "index.html");
    assert_eq!(std::fs::read_to_string(&first).unwrap(), "<h1>one</h1>");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(first.parent().unwrap())
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o077, 0, "only this user reads it");
    }
}

#[test]
fn an_html_file_is_copied_alone_so_its_folder_stays_out_of_reach() {
    let dir = tempfile::tempdir().unwrap();
    let page = dir.path().join("report.html");
    std::fs::write(&page, "<p>report</p>").unwrap();
    std::fs::write(dir.path().join("secret.txt"), "keys").unwrap();
    let copied = write_page(&read_page(&page).unwrap()).unwrap();
    assert_ne!(copied.parent(), page.parent());
    assert_eq!(std::fs::read_to_string(&copied).unwrap(), "<p>report</p>");
    assert!(!copied.parent().unwrap().join("secret.txt").exists());
    let big = dir.path().join("big.html");
    std::fs::write(&big, vec![b'x'; MAX_FILE as usize + 1]).unwrap();
    assert!(read_page(&big).is_err());
}

#[test]
fn a_directory_is_refused_as_not_a_regular_file() {
    let dir = tempfile::tempdir().unwrap();
    assert!(matches!(read_page(dir.path()), Err(Error::NotRegularFile)));
}

#[cfg(unix)]
#[test]
fn a_fifo_is_refused_without_blocking_on_a_writer() {
    let dir = tempfile::tempdir().unwrap();
    let fifo = dir.path().join("page.html");
    let made = std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap();
    assert!(made.success());
    // No writer ever opens the FIFO: a blocking open would hang this test.
    let (sent, received) = std::sync::mpsc::channel();
    std::thread::spawn(move || sent.send(read_page(&fifo)).unwrap());
    // The bound only ends a failing run; a fixed read answers at once.
    let result = received
        .recv_timeout(std::time::Duration::from_secs(10))
        .unwrap();
    assert!(matches!(result, Err(Error::NotRegularFile)));
}

#[cfg(unix)]
#[test]
fn a_symlink_is_judged_by_its_target() {
    let dir = tempfile::tempdir().unwrap();
    let page = dir.path().join("report.html");
    std::fs::write(&page, "<p>report</p>").unwrap();
    let to_page = dir.path().join("to-page.html");
    std::os::unix::fs::symlink(&page, &to_page).unwrap();
    assert_eq!(read_page(&to_page).unwrap(), b"<p>report</p>");
    let to_dir = dir.path().join("to-dir.html");
    std::os::unix::fs::symlink(dir.path(), &to_dir).unwrap();
    assert!(matches!(read_page(&to_dir), Err(Error::NotRegularFile)));
}

#[test]
fn network_paths_and_symlinks_to_them_are_refused() {
    for share in [
        r"\\server\share\report.html",
        "//server/share/report.html",
        r"\\?\UNC\server\share\report.html",
    ] {
        assert!(
            matches!(read_page(Path::new(share)), Err(Error::Remote)),
            "{share}"
        );
    }
    #[cfg(unix)]
    {
        assert!(matches!(
            read_page(Path::new("/net/host/share/report.html")),
            Err(Error::Remote)
        ));
        let dir = tempfile::tempdir().unwrap();
        for (name, target) in [
            ("autofs.html", "/net/elsewhere/share/report.html"),
            ("double.html", "//server/share/report.html"),
            ("unc.html", r"\\server\share\report.html"),
        ] {
            let link = dir.path().join(name);
            std::os::unix::fs::symlink(target, &link).unwrap();
            assert!(
                matches!(read_page(&link), Err(Error::Remote)),
                "symlink to {target}"
            );
        }
    }
}
