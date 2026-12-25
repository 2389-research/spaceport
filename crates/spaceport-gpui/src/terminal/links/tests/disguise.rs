// ABOUTME: Checks which link texts read as an address, and which contradict their target.
// ABOUTME: Covers wrapped, shortened, wide and look-alike text, and ordinary labels.
use super::super::disguise::{MAX_SHOWN_TEXT, broken_promise, disguise_in};
use super::*;
use crate::browser::WebUrl;

fn broken(text: &str, target: &str) -> Option<Promise> {
    broken_promise(text, &WebUrl::try_from(target).unwrap())
}

#[test]
fn text_that_names_another_site_is_a_broken_promise() {
    for (text, target) in [
        ("https://github.com/login", "https://example.net/login"),
        ("HTTPS://GitHub.com", "https://example.net/"),
        ("github.com/login", "https://example.net/login"),
        ("www.github.com", "https://example.net/"),
        ("https://github.com", "https://github.com@example.net/"),
        ("https://github.com", "https://github.com.example.net/"),
        ("https://github", "https://example.net/"),
        // The text hides the rest of the host.
        ("https://github.com…", "https://github.com.example.net/"),
        // Cyrillic і, on either side.
        ("https://gіthub.com", "https://github.com/"),
        ("https://github.com", "https://gіthub.com/"),
        ("(see https://github.com/login)", "https://example.net/"),
        // Written right to left, it paints as another address.
        ("\u{202e}moc.buhtig//:sptth", "https://example.net/"),
        ("https://[bad", "https://example.net/"),
    ] {
        assert_eq!(broken(text, target), Some(Promise::Site), "{text}");
    }
}

#[test]
fn secure_text_over_an_insecure_address_is_a_broken_promise() {
    assert_eq!(
        broken("https://example.com/pay", "http://example.com/pay"),
        Some(Promise::Secure)
    );
    // This text promises no scheme.
    assert_eq!(broken("example.com/pay", "http://example.com/pay"), None);
    assert_eq!(broken("http://example.com", "https://example.com/"), None);
    // Nothing on this computer's own address crosses a network.
    for local in ["localhost:3000", "127.0.0.1:3000", "[::1]:3000"] {
        let (text, target) = (format!("https://{local}"), format!("http://{local}/"));
        assert_eq!(broken(&text, &target), None);
    }
}

#[test]
fn text_that_agrees_or_is_only_a_label_breaks_nothing() {
    for (text, target) in [
        ("https://github.com", "https://github.com/"),
        ("https://github.com/", "https://github.com"),
        ("https://GitHub.com:443/a", "https://github.com/a"),
        (
            "https://github.com/2389…",
            "https://github.com/2389-research",
        ),
        (
            "https://github.com/2389...",
            "https://github.com/2389-research",
        ),
        ("github.com/…/pull/42", "https://github.com/a/b/pull/42"),
        ("github.com", "https://www.github.com/"),
        ("https://bücher.de", "https://xn--bcher-kva.de/"),
        (
            "https://github.com@example.net",
            "https://github.com@example.net/",
        ),
        // Cut inside the host, by the pane's edge or a program.
        ("https://github", "https://github.com/"),
        ("https://docs.githu…", "https://docs.github.com/"),
        ("docs", "https://example.com/"),
        ("#1234", "https://example.com/"),
        ("", "https://example.com/"),
        ("https://", "https://example.com/"),
        ("README.md", "https://github.com/a/README.md"),
        ("src/main.rs:12", "https://github.com/a"),
        ("Cargo.toml", "https://github.com/a"),
        ("v1.2.3", "https://github.com/a"),
        ("Spaceport.app", "https://github.com/a"),
        ("name@github.com", "https://example.net/"),
        ("sign in with github.com", "https://example.net/"),
    ] {
        assert_eq!(broken(text, target), None, "{text}");
    }
}

/// `lines` in a pane `width` columns wide, where `[` and `]` bound a link to
/// `target` and are not drawn.
fn linked(lines: &[&str], width: u16, target: &str) -> FrameData {
    let mut frame = frame("", width, lines.len() as u16);
    frame.hyperlinks = vec![target.into()];
    let mut link = None;
    for (line, row) in lines.iter().zip(frame.cells.chunks_mut(usize::from(width))) {
        let mut cells = row.iter_mut();
        for glyph in line.chars() {
            match glyph {
                '[' => link = Some(0),
                ']' => link = None,
                glyph => {
                    let cell = cells.next().unwrap();
                    cell.symbol = glyph.to_string();
                    cell.hyperlink = link;
                    if glyph == '宽' {
                        let rest = cells.next().unwrap();
                        rest.symbol = String::new();
                        rest.hyperlink = link;
                    }
                }
            }
        }
    }
    frame
}

fn disguised(frame: &FrameData, column: u16, row: u16) -> Option<DisguisedLink> {
    disguise_in(frame, column, row, 0..frame.width, 0..frame.height)
}

#[test]
fn a_wrapped_link_is_compared_whole_from_any_of_its_rows() {
    // Wrapped at the edge, and by a program that indents what follows.
    for lines in [
        ["[https://git", "hub.com/a]  "],
        ["  [https://g]", "  [ithub.com]"],
    ] {
        let honest = linked(&lines, 11, "https://github.com/a");
        let other = linked(&lines, 11, "https://example.net/a");
        for row in 0..2 {
            assert_eq!(disguised(&honest, 3, row), None, "{lines:?} {row}");
            let found = disguised(&other, 3, row).unwrap();
            assert_eq!(found.broken, Promise::Site);
            assert!(found.text.starts_with("https://github.com"), "{found:?}");
        }
    }
}

#[test]
fn two_links_to_one_place_are_not_read_as_one() {
    let lines = ["[github.com]", "[github.com]", "[docs]"];
    let frame = linked(&lines, 12, "https://github.com/");
    for row in 0..3 {
        assert_eq!(disguised(&frame, 1, row), None, "{row}");
    }
}

#[test]
fn wide_text_and_plain_text_are_read_as_they_show() {
    let frame = linked(&["a [宽 https://github.com] b"], 40, "https://example.net/");
    let found = disguised(&frame, 8, 0).unwrap();
    assert_eq!(found.text, "宽 https://github.com");
    assert_eq!(found.url.as_str(), "https://example.net/");
    // The words around the link are not part of it.
    assert_eq!(disguised(&frame, 0, 0), None);
    let plain = linked(&["https://github.com"], 30, "https://example.net/");
    assert_eq!(disguised(&plain, 3, 0), None);
}

#[test]
fn shown_text_is_bounded_and_cannot_reorder_the_question() {
    let mut frame = linked(&["[https://github.com]"], 30, "https://example.net/");
    frame.cells[0].symbol = "\u{202e}h".into();
    frame.cells[17].symbol = "m".repeat(4000);
    let found = disguised(&frame, 3, 0).unwrap();
    assert!(!found.text.contains('\u{202e}'));
    assert!(found.text.chars().count() <= MAX_SHOWN_TEXT);
}

#[test]
fn a_whole_host_is_not_a_cut_one() {
    for (text, target) in [
        ("https://t.me/a", "https://t.me.example.net/a"),
        ("https://bank.es/login", "https://bank.es.example.net/"),
        ("https://bank.es", "https://bank.es.example.net/"),
        ("https://bank.es…", "https://bank.es.example.net/"),
        (
            "https://bank.es/login",
            "https://bank.essential.example.net/",
        ),
        (
            "https://vercel.app/login",
            "https://vercel.app.example.net/",
        ),
        ("https://192.168.1.1/admin", "https://192.168.1.10/"),
        ("https://192.168.1.1", "https://192.168.1.10/"),
        (
            "https://192.168.1.1/admin",
            "https://192.168.1.1.example.net/",
        ),
        ("https://github/login", "https://github.example.net/"),
    ] {
        assert_eq!(broken(text, target), Some(Promise::Site), "{text} {target}");
    }
}

#[test]
fn text_touching_an_address_does_not_hide_it() {
    for before in [
        "`", "→", "|", "“", "*", "url=", "Open", "\u{200b}", "\u{2067}",
    ] {
        for after in ["", "`", "|", "”", "'s", ").", ".", "\u{200b}"] {
            let text = format!("{before}https://github.com{after}");
            let other = broken(&text, "https://example.net/");
            assert_eq!(other, Some(Promise::Site), "{text:?}");
            assert_eq!(broken(&text, "https://github.com/"), None, "{text:?}");
        }
    }
    for text in [
        "github.com.",
        "`github.com`",
        "→github.com",
        "github.com\u{200b}",
        "🔒 github.com/login",
    ] {
        let other = broken(text, "https://example.net/");
        assert_eq!(other, Some(Promise::Site), "{text:?}");
        assert_eq!(broken(text, "https://github.com/login"), None, "{text:?}");
    }
}

#[test]
fn every_address_in_the_text_must_agree() {
    let target = "https://example.net/";
    for text in [
        "https://example.net https://github.com/login",
        "https://example.net/→https://github.com/login",
        "https://example.net|https://github.com/login",
    ] {
        assert_eq!(broken(text, target), Some(Promise::Site), "{text}");
    }
    // An address may carry another one, which it then opens with it.
    for carried in [
        "https://example.net/web/https://github.com/a",
        "https://example.net/?next=https://github.com/a",
    ] {
        assert_eq!(broken(carried, carried), None);
    }
}

#[test]
fn a_row_beside_an_address_does_not_change_what_it_says() {
    for label in ["Open", ".", "Read more", "https://example.net/"] {
        for address in ["https://github.com/login", "github.com/login"] {
            let (label, address) = (format!("[{label}]"), format!("[{address}]"));
            for lines in [[&*label, &*address], [&*address, &*label]] {
                let frame = linked(&lines, 30, "https://example.net/");
                for row in 0..2 {
                    let found = disguised(&frame, 0, row);
                    assert_eq!(
                        found.map(|link| link.broken),
                        Some(Promise::Site),
                        "{lines:?} {row}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_title_beside_its_own_address_does_not_ask() {
    for address in ["github.com/2389", "https://github.com/2389"] {
        let address = format!("[{address}]");
        for lines in [["[Spaceport]", &*address], [&*address, "[Spaceport]"]] {
            let frame = linked(&lines, 30, "https://github.com/2389");
            for row in 0..2 {
                assert_eq!(disguised(&frame, 0, row), None, "{lines:?} {row}");
            }
        }
    }
}

#[test]
fn a_host_continued_below_a_matching_one_is_read_whole() {
    let lines = ["[https://example.net]", "[-login.bank.es/a]"];
    let frame = linked(&lines, 19, "https://example.net/");
    for row in 0..2 {
        assert!(disguised(&frame, 0, row).is_some(), "{row}");
    }
    let honest = linked(&lines, 19, "https://example.net-login.bank.es/a");
    for row in 0..2 {
        assert_eq!(disguised(&honest, 0, row), None, "{row}");
    }
}

#[test]
fn the_question_keeps_a_label_apart_from_the_address_below_it() {
    let lines = ["[Open]", "[https://github.com]"];
    let found = disguised(&linked(&lines, 30, "https://example.net/"), 0, 1).unwrap();
    assert_eq!(found.text, "Open https://github.com");
}
