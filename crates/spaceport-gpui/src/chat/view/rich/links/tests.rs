#![allow(clippy::unwrap_used)]
use super::*;

#[core::prelude::v1::test]
fn a_remote_styled_link_shows_its_path_once_and_keeps_web_links() {
    let blocks = spaceport_chat_core::rich::parse(
        "[Changes **and** `details`](/tmp/file.md) and [web](https://example.org).",
        &mut Vec::new(),
        crate::chat::rich::destination,
    )
    .unwrap();
    let Block::Paragraph { content, .. } = &blocks[0] else {
        panic!("paragraph")
    };
    let shown = remote_content(content);
    let visible: String = shown
        .iter()
        .filter_map(|part| match part {
            Inline::Text(text, _) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(visible, "Changes and details (/tmp/file.md) and web.");
    assert!(
        shown
            .iter()
            .any(|part| matches!(part, Inline::Text(text, style)
        if text == "and" && style.bold && style.link.is_none()))
    );
    assert!(
        shown
            .iter()
            .any(|part| matches!(part, Inline::Text(text, style)
        if text == "details" && style.code && style.link.is_none()))
    );
    let web = shown.iter().find_map(|part| match part {
        Inline::Text(text, style) if text == "web" => style.link.as_deref(),
        _ => None,
    });
    assert_eq!(
        web,
        Some("https://example.org/"),
        "the existing URL parser canonicalizes a host-only address"
    );
    assert!(
        content
            .iter()
            .any(|part| matches!(part, Inline::Text(_, style)
        if style.link.as_deref() == Some("/tmp/file.md"))),
        "local source remains unchanged"
    );
}

#[core::prelude::v1::test]
fn separated_remote_links_each_keep_their_destination() {
    let blocks = spaceport_chat_core::rich::parse(
        "[First](/tmp/file.md) then [second](/tmp/file.md)",
        &mut Vec::new(),
        crate::chat::rich::destination,
    )
    .unwrap();
    let Block::Paragraph { content, .. } = &blocks[0] else {
        panic!("paragraph")
    };
    let visible: String = remote_content(content)
        .iter()
        .filter_map(|part| match part {
            Inline::Text(text, _) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(visible, "First (/tmp/file.md) then second (/tmp/file.md)");
}

#[core::prelude::v1::test]
fn a_link_label_reads_as_shown_across_code_and_bold() {
    let target = "https://example.net/login";
    for source in [
        "[github.**com**/login](https://example.net/login)",
        "[github.`com`/login](https://example.net/login)",
    ] {
        let blocks = spaceport_chat_core::rich::parse(
            source,
            &mut Vec::new(),
            crate::chat::rich::destination,
        )
        .unwrap();
        let Block::Paragraph { content, .. } = &blocks[0] else {
            panic!("paragraph")
        };
        let at = content
            .iter()
            .position(|part| matches!(part, Inline::Text(_, style) if style.link.is_some()))
            .unwrap();
        assert_eq!(
            link_text(content, at, target),
            "github.com/login",
            "{source}"
        );
    }
}
