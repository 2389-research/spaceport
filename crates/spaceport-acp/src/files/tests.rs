#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

fn attachment(path: &Path) -> Attachment {
    Attachment {
        path: path.display().to_string(),
    }
}

const ALL: Accepts = Accepts {
    embedded: true,
    image: true,
};

#[test]
fn a_picture_goes_as_an_image_when_the_agent_takes_images() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shot.PNG");
    std::fs::write(&path, b"\x89PNG\r\n\x1a\nfake").unwrap();
    let prepared = prepare(&attachment(&path), ALL);
    assert!(matches!(prepared.block, wire::ContentBlock::Image(_)));
    assert_eq!(prepared.image.unwrap().kind, ImageType::Png);
    assert_eq!(prepared.loss, None, "it went the way it was attached");
    // Without image support it is a link.
    let linked = prepare(&attachment(&path), Accepts::default());
    assert!(matches!(linked.block, wire::ContentBlock::ResourceLink(_)));
    assert!(linked.image.is_none());
}

#[test]
fn text_is_embedded_and_binary_or_large_files_are_linked() {
    let dir = tempfile::tempdir().unwrap();
    let text = dir.path().join("notes.md");
    std::fs::write(&text, "# Notes\n").unwrap();
    let wire::ContentBlock::Resource(resource) = prepare(&attachment(&text), ALL).block else {
        panic!("not embedded");
    };
    let wire::EmbeddedResourceResource::TextResourceContents(contents) = resource.resource else {
        panic!("not text");
    };
    assert_eq!(contents.text, "# Notes\n");
    assert!(contents.uri.starts_with("file://"));

    let binary = dir.path().join("blob.bin");
    std::fs::write(&binary, b"a\0b").unwrap();
    assert!(matches!(
        prepare(&attachment(&binary), ALL).block,
        wire::ContentBlock::ResourceLink(_)
    ));
    let large = dir.path().join("big.txt");
    std::fs::write(&large, "x".repeat(MAX_TEXT as usize + 1)).unwrap();
    let wire::ContentBlock::ResourceLink(link) = prepare(&attachment(&large), ALL).block else {
        panic!("not linked");
    };
    assert_eq!(link.name, "big.txt");
}

#[test]
fn only_absolute_paths_to_files_are_readable() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.txt");
    std::fs::write(&file, "a").unwrap();
    assert!(readable(&attachment(&file)));
    assert!(!readable(&attachment(dir.path())));
    assert!(!readable(&Attachment {
        path: "relative.txt".into()
    }));
    assert!(!readable(&attachment(&dir.path().join("missing"))));
}

#[test]
fn a_picture_the_agent_takes_no_images_for_goes_as_a_link_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shot.png");
    std::fs::write(&path, b"\x89PNG\r\n\x1a\nfake").unwrap();
    let prepared = prepare(&attachment(&path), Accepts::default());
    assert!(matches!(
        prepared.block,
        wire::ContentBlock::ResourceLink(_)
    ));
    assert_eq!(prepared.loss, Some(Loss::PictureUnsupported));
}

#[test]
fn a_picture_larger_than_a_prompt_carries_goes_as_a_link_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.png");
    std::fs::write(&path, vec![b'a'; MAX_IMAGE as usize + 1]).unwrap();
    let prepared = prepare(&attachment(&path), ALL);
    assert!(matches!(
        prepared.block,
        wire::ContentBlock::ResourceLink(_)
    ));
    assert!(prepared.image.is_none());
    assert_eq!(prepared.loss, Some(Loss::TooLarge));
}

#[test]
fn a_text_file_larger_than_a_prompt_embeds_goes_as_a_link_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.md");
    std::fs::write(&path, "x".repeat(MAX_TEXT as usize + 1)).unwrap();
    let prepared = prepare(&attachment(&path), ALL);
    assert!(matches!(
        prepared.block,
        wire::ContentBlock::ResourceLink(_)
    ));
    assert_eq!(prepared.loss, Some(Loss::TooLarge));
}

#[test]
fn a_file_with_no_bytes_is_no_picture() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("empty.png");
    std::fs::write(&path, b"").unwrap();
    let prepared = prepare(&attachment(&path), ALL);
    assert!(matches!(
        prepared.block,
        wire::ContentBlock::ResourceLink(_)
    ));
    assert!(prepared.image.is_none());
    assert_eq!(
        prepared.loss,
        Some(Loss::Unreadable),
        "an empty file is not reported as one too large"
    );
}

#[test]
fn a_file_gone_when_the_prompt_goes_is_a_link_that_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("gone.txt");
    let prepared = prepare(&attachment(&gone), ALL);
    assert!(matches!(
        prepared.block,
        wire::ContentBlock::ResourceLink(_)
    ));
    assert_eq!(
        prepared.loss,
        Some(Loss::Unreadable),
        "an attachment that vanished is not shown as read"
    );
    let picture = dir.path().join("gone.png");
    assert_eq!(
        prepare(&attachment(&picture), ALL).loss,
        Some(Loss::Unreadable)
    );
}

#[test]
fn a_binary_file_goes_as_a_link_the_way_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("spec.pdf");
    std::fs::write(&path, b"%PDF\xff\xfe").unwrap();
    let prepared = prepare(&attachment(&path), ALL);
    assert!(matches!(
        prepared.block,
        wire::ContentBlock::ResourceLink(_)
    ));
    assert_eq!(
        prepared.loss, None,
        "a link is how a file that is not text goes"
    );
}

#[test]
fn a_text_file_goes_as_a_link_when_the_agent_reads_no_embedded_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.md");
    std::fs::write(&path, "# Notes\n").unwrap();
    let prepared = prepare(
        &attachment(&path),
        Accepts {
            embedded: false,
            image: true,
        },
    );
    let wire::ContentBlock::ResourceLink(link) = prepared.block else {
        panic!("not linked");
    };
    assert_eq!(link.name, "notes.md");
    assert_eq!(prepared.loss, Some(Loss::EmbeddedUnsupported));
}

#[test]
fn what_did_not_go_as_attached_is_named_with_the_reason() {
    let losses = [
        ("shot.png".to_owned(), Loss::PictureUnsupported),
        ("notes.md".to_owned(), Loss::TooLarge),
    ];
    assert_eq!(
        unsent(&losses),
        "Not sent as attached: shot.png (this agent takes no images), notes.md (larger than a prompt carries)."
    );
    assert_eq!(
        unsent(&[("a.png".to_owned(), Loss::Omitted)]),
        "Not sent as attached: a.png (past the pictures one request carries)."
    );
}

#[test]
fn a_directory_or_network_path_is_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(read(dir.path(), MAX_TEXT), Err(Loss::Unreadable));
    for share in [
        r"\\server\share\a.png",
        "//server/share/a.png",
        r"\\?\UNC\server\share\a.png",
    ] {
        assert!(is_network(Path::new(share)), "{share}");
        assert_eq!(read(Path::new(share), MAX_IMAGE), Err(Loss::Unreadable));
    }
    #[cfg(unix)]
    {
        assert!(is_network(Path::new("/net/host/share/a.png")));
        assert_eq!(
            read(Path::new("/net/host/share/a.png"), MAX_IMAGE),
            Err(Loss::Unreadable)
        );
    }
    #[cfg(windows)]
    {
        assert!(!is_network(Path::new(r"\\?\C:\Users\demo\shot.png")));
        assert!(!is_network(Path::new(r"C:\Users\demo\shot.png")));
    }
}

#[cfg(unix)]
#[test]
fn a_fifo_attachment_is_rejected_without_blocking() {
    let dir = tempfile::tempdir().unwrap();
    let fifo = dir.path().join("shot.png");
    let made = spaceport_client::new_command("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap();
    assert!(made.success());
    let fifo_for_thread = fifo.clone();
    let (sent, received) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sent.send(read(&fifo_for_thread, MAX_IMAGE));
    });
    let result = received
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("opening a FIFO must not block");
    assert_eq!(result, Err(Loss::Unreadable));
    assert!(!readable(&attachment(&fifo)));
    let prepared = prepare(&attachment(&fifo), ALL);
    assert_eq!(prepared.loss, Some(Loss::Unreadable));
}

#[cfg(unix)]
#[test]
fn a_symlink_to_a_network_path_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    for (name, target) in [
        ("autofs.png", "/net/elsewhere/share/a.png"),
        ("double.png", "//server/share/a.png"),
        ("unc.png", r"\\server\share\a.png"),
    ] {
        let link = dir.path().join(name);
        std::os::unix::fs::symlink(target, &link).unwrap();
        assert_eq!(read(&link, MAX_IMAGE), Err(Loss::Unreadable), "{target}");
        assert!(!readable(&attachment(&link)), "{target}");
    }
}
