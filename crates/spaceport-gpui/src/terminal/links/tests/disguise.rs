// ABOUTME: Checks which link texts read as an address, and which contradict their target.
// ABOUTME: Covers wrapped, shortened, wide and look-alike text, and ordinary labels.
use super::super::disguise::disguise_in;
use super::*;
use crate::{
    browser::WebUrl,
    disguise::{DisguisedLink, MAX_SHOWN_TEXT, Promise, broken_promise},
};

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
        // Cut inside the host with an explicit truncation mark.
        ("https://githu…", "https://github.com/"),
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
    for before in ["`", "→", "|", "“", "*", "url=", "Open", "\u{200b}"] {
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
fn a_label_names_the_site_of_its_first_word() {
    for (text, target) in [
        ("example.com details", "https://evil.net/"),
        ("github.com/login details", "https://evil.net/"),
        ("www.github.com sign in", "https://example.net/"),
    ] {
        assert_eq!(broken(text, target), Some(Promise::Site), "{text} {target}");
    }
    // Words after the site only say more about it.
    for (text, target) in [
        ("example.com details", "https://example.com/"),
        ("example.com details", "https://example.com/login"),
        ("example.com details here", "https://www.example.com/"),
        ("github.com details", "https://github.com/details"),
        ("example.com is down", "https://example.com/x"),
        ("github.com/login details", "https://github.com/login"),
    ] {
        assert_eq!(broken(text, target), None, "{text} {target}");
    }
}

#[test]
fn a_site_named_later_in_a_sentence_is_only_prose() {
    for (text, target) in [
        ("see example.com for docs", "https://evil.net/"),
        ("Open github.com/login", "https://example.net/"),
        ("Details: example.com", "https://evil.net/"),
    ] {
        assert_eq!(broken(text, target), None, "{text} {target}");
    }
}

#[test]
fn a_label_that_names_a_site_on_its_first_row_asks_from_both_rows() {
    // `example.com details` wrapped at the pane's edge, with more after it.
    let lines = ["[example.com details", "and more]"];
    let other = linked(&lines, 19, "https://example.net/");
    for row in 0..2 {
        let found = disguised(&other, 0, row).unwrap();
        assert_eq!(found.broken, Promise::Site, "{row}");
        assert!(found.text.starts_with("example.com details"), "{found:?}");
    }
    let honest = linked(&lines, 19, "https://example.com/details");
    for row in 0..2 {
        assert_eq!(disguised(&honest, 0, row), None, "{row}");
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

/// Whether a click on each row asks, in a pane wider than the text or as wide
/// as its longest row.
fn asks(rows: &[&str], target: &str, snug: bool) -> Vec<bool> {
    let lines: Vec<_> = rows.iter().map(|row| format!("[{row}]")).collect();
    let lines: Vec<_> = lines.iter().map(String::as_str).collect();
    let longest = rows.iter().map(|row| row.chars().count()).max().unwrap();
    let width = longest + if snug { 0 } else { 20 };
    let frame = linked(&lines, u16::try_from(width).unwrap(), target);
    (0..frame.height)
        .map(|row| disguised(&frame, 0, row).is_some())
        .collect()
}

#[test]
fn a_host_that_goes_on_below_asks_from_every_row() {
    for (rows, target) in [
        (&["https://github.co", "m/login"][..], "https://github.co/"),
        (&["github.co", "m/login"], "https://github.co/"),
        (&["https://my-shop.co", "m"], "https://my-shop.co/"),
        (
            &["https://example.net", "-login", ".bank.es/a"],
            "https://example.net/",
        ),
        // A label that only looks like the start of the host below it.
        (
            &["Open", "github.com/login"],
            "https://opengithub.com/login",
        ),
        (
            &["https://example.net/", "Sign in here:", "github.com/login"],
            "https://example.net/?github.com/login",
        ),
        (
            &["https://example.net/", "https://github.com/login"],
            "https://example.net/?u=https://github.com/login",
        ),
    ] {
        let found = asks(rows, target, false);
        assert!(found.iter().all(|asks| *asks), "{rows:?} {found:?}");
    }
    let rows = ["https://example.com", "puter/login"];
    assert_eq!(asks(&rows, "https://example.com/", true), [true, true]);
}

#[test]
fn a_wrap_inside_an_honest_address_does_not_ask() {
    for (rows, target) in [
        (
            ["See https://docs.gi", "thub.com/a"],
            "https://docs.github.com/a",
        ),
        (["https://git", "hub.com/a"], "https://www.github.com/a"),
        (["https://git", "hub.com/a/…/b"], "https://github.com/a/x/b"),
        (["https://gith", "ub.com:443/a"], "https://github.com/a"),
        (["https://büc", "her.de/a"], "https://xn--bcher-kva.de/a"),
        (
            ["https://docs.github", ".com/a"],
            "https://docs.github.com/a",
        ),
        (
            ["https://example.net/web/", "https://github.com/a"],
            "https://example.net/web/https://github.com/a",
        ),
    ] {
        assert_eq!(asks(&rows, target, false), [false, false], "{rows:?}");
    }
    let rows = ["opengit", "hub.com"];
    assert_eq!(asks(&rows, "https://opengithub.com/", true), [false, false]);
}

#[test]
fn a_host_ends_at_the_first_character_it_cannot_hold() {
    for after in [
        "↗",
        "→",
        "—",
        "、",
        "_",
        "=",
        "~~",
        "║",
        "\u{2800}",
        "\u{fe0f}",
        "\u{34f}",
        " \u{3164}",
    ] {
        for before in ["", "https://", "_https://", "~~https://"] {
            let text = format!("{before}github.com{after}");
            let other = broken(&text, "https://example.net/");
            assert_eq!(other, Some(Promise::Site), "{text:?}");
            assert_eq!(broken(&text, "https://github.com/"), None, "{text:?}");
        }
    }
    for text in [
        "h\u{fe0f}ttps://github.com/login",
        "https:\u{34f}//github.com/login",
        "h\u{e0020}ttps://github.com/login",
        "https://\u{2022}github.com/login",
    ] {
        let other = broken(text, "https://example.net/");
        assert_eq!(other, Some(Promise::Site), "{text:?}");
    }
    let local = "https://[2001:db8::1]:8443";
    assert_eq!(broken(&format!("[{local}]"), local), None);
}

#[test]
fn an_address_inside_another_must_be_where_the_link_has_it() {
    let target = "https://example.net/?u=https://github.com/login";
    assert_eq!(broken(target, target), None);
    for text in [
        "https://example.net|https://github.com/login",
        "https:///https://github.com/login",
        "https://example.net/→https://github.com/login",
        "https://…https://github.com/login",
    ] {
        assert_eq!(broken(text, target), Some(Promise::Site), "{text}");
    }
}

#[test]
fn a_row_that_names_another_site_always_asks() {
    for (rows, target) in [
        (&["github.com", "example.net"][..], "https://example.net/"),
        (
            &["https://github.com", "support@example.net"],
            "https://example.net/",
        ),
        (
            &["https://example.co", "-secure.chase.bank/login"],
            "https://example.co/",
        ),
        (
            &["https://example.net", "-my.bank/login"],
            "https://example.net/",
        ),
        (
            &["https://example.co", "m-pay.shop/login"],
            "https://example.co/",
        ),
        (&["https://1.1.1.1", "2/admin"], "https://1.1.1.1/"),
        (&["https://1.1.1.1", "2"], "https://1.1.1.1/"),
        (
            &["https://example.net → https://chase", ".bank/login"],
            "https://example.net/",
        ),
    ] {
        let found = asks(rows, target, false);
        assert!(found.iter().all(|asks| *asks), "{rows:?} {found:?}");
    }
    // A user name that wrapped at the edge is still one.
    let rows = ["https://name", "@example.net"];
    assert_eq!(asks(&rows, "https://name@example.net/", true), [false; 2]);
}

#[test]
fn a_label_touching_a_bare_site_does_not_hide_it() {
    for text in [
        "Open→github.com/login",
        "url=github.com/login",
        "a|github.com",
        "Open:github.com",
        "example.net|github.com",
    ] {
        let other = broken(text, "https://example.net/");
        assert_eq!(other, Some(Promise::Site), "{text}");
    }
    for text in ["Open→github.com/a", "Docs:github.com", "github.com:443/a"] {
        assert_eq!(broken(text, "https://github.com/a"), None, "{text}");
    }
}

#[test]
fn a_host_that_goes_on_past_a_symbol_asks() {
    for mark in ["·", "–", "~", "="] {
        let text = format!("https://example.net{mark}login.bank.com/a");
        let other = broken(&text, "https://example.net/");
        assert_eq!(other, Some(Promise::Site), "{text}");
    }
}

#[test]
fn a_host_in_any_script_agrees_with_itself() {
    for text in [
        "https://हिन्दी.com/a",
        "https://น้ำ.com/",
        "https://bu\u{308}cher.de/",
        "bu\u{308}cher.de",
        "https://paral·lel.cat/",
        "https://i❤.ws/",
        "https://👍.com",
    ] {
        let address = text.strip_prefix("https://").unwrap_or(text);
        let target = format!("https://{address}");
        assert_eq!(broken(text, &target), None, "{text}");
        let other = broken(text, "https://example.net/");
        assert_eq!(other, Some(Promise::Site), "{text}");
    }
}

#[test]
fn a_bare_address_that_carries_another_is_still_read() {
    let target = "https://example.net/";
    for text in [
        "github.com/login?next=https://example.net/",
        "github.com/https://example.net",
        "github.com→https://example.net",
    ] {
        assert_eq!(broken(text, target), Some(Promise::Site), "{text}");
    }
    for text in [
        "web.archive.org/web/2024/https://github.com/a",
        "example.net/?next=https://github.com/a",
    ] {
        assert_eq!(broken(text, &format!("https://{text}")), None, "{text}");
    }
}

#[test]
fn slashes_before_a_host_do_not_hide_it() {
    for text in [
        "https:///github.com/login",
        "https://\\github.com/login",
        "\\github.com/login",
        "//github.com/login",
    ] {
        let other = broken(text, "https://example.net/");
        assert_eq!(other, Some(Promise::Site), "{text}");
        assert_eq!(broken(text, "https://github.com/login"), None, "{text}");
    }
}

#[test]
fn one_site_on_row_after_row_does_not_ask() {
    for rows in [
        ["github.com", "github.com"],
        ["https://github.com", "https://github.com"],
        ["https://github.com", "github.com"],
    ] {
        assert_eq!(asks(&rows, "https://github.com/", false), [false; 2]);
        assert_eq!(asks(&rows, "https://example.net/", false), [true; 2]);
    }
}

#[test]
fn linked_blanks_after_the_text_are_not_a_wrap() {
    let rows = ["https://github.com            ", "support@example.net"];
    assert_eq!(asks(&rows, "https://example.net/", true), [true; 2]);
    let rows = ["Spaceport                ", "github.com/2389"];
    assert_eq!(asks(&rows, "https://github.com/2389", true), [false; 2]);
}

#[test]
fn dotless_host_spoofs_are_not_treated_as_cut_hosts() {
    for (text, target) in [
        ("https://localhost", "https://localhost.attacker.com/"),
        ("https://localhost…", "https://localhost.attacker.com/"),
        ("https://localhost...", "https://localhost.attacker.com/"),
        ("https://github", "https://github.attacker.com/"),
        ("https://github…", "https://github.attacker.com/"),
        ("https://github", "https://github.com/"),
    ] {
        assert_eq!(broken(text, target), Some(Promise::Site), "{text} {target}");
    }
    assert_eq!(broken("https://githu…", "https://github.com/"), None);
    assert_eq!(broken("https://githu...", "https://github.com/"), None);
}

#[test]
fn all_unicode_bidi_controls_are_flagged_as_disguised() {
    for control in [
        '\u{061c}', '\u{200e}', '\u{200f}', '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}',
        '\u{202e}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}',
    ] {
        let text = format!("{control}https://github.com");
        assert_eq!(
            broken(&text, "https://github.com/"),
            Some(Promise::Site),
            "U+{:04X}",
            u32::from(control)
        );
        assert_eq!(
            broken(&text, "https://example.net/"),
            Some(Promise::Site),
            "U+{:04X}",
            u32::from(control)
        );
    }
}

#[test]
fn embedded_control_characters_do_not_hide_a_scheme_or_host() {
    for text in [
        "h\x00ttps://github.com/login",
        "https://\x07github.com/login",
        "https:\x1b//github.com/login",
        "https://github\x7f.com/login",
        "https://github\u{0085}.com/login",
        "https://github\u{009b}.com/login",
    ] {
        assert_eq!(
            broken(text, "https://example.net/"),
            Some(Promise::Site),
            "{text:?}"
        );
    }
}

#[test]
fn whitespace_controls_keep_word_boundaries_in_bare_site_labels() {
    for separator in ['\t', '\n', '\x0b', '\x0c', '\r', '\u{0085}'] {
        let text = format!("github.com{separator}login");
        assert_eq!(
            broken(&text, "https://evil.net/"),
            Some(Promise::Site),
            "{text:?}"
        );
        assert_eq!(broken(&text, "https://github.com/login"), None, "{text:?}");
    }
}
