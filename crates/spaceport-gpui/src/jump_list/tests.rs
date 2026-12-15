use super::*;
use spaceport_i18n::{Locale, Pseudo};

#[test]
fn entries_are_device_links_with_safe_short_titles() {
    let entries = entries(&[
        ("local".into(), "Local".into()),
        ("ssh:box".into(), format!("evil\u{202e}{}", "x".repeat(200))),
    ]);
    assert_eq!(entries.devices[0].link, Link::Device { id: "local".into() });
    assert!(
        entries
            .devices
            .iter()
            .all(|item| !item.title.contains('\u{202e}'))
    );
    assert!(
        entries
            .devices
            .iter()
            .all(|item| item.title.chars().count() <= MAX_LABEL)
    );
    assert_eq!(
        entries.devices[1].link,
        Link::Device {
            id: "ssh:box".into()
        }
    );
}

#[test]
fn windows_with_different_device_orders_publish_the_same_list() {
    let local = ("local".to_owned(), "Local".to_owned());
    let boat = ("ssh:boat".to_owned(), "boat".to_owned());
    let alpha = ("ssh:alpha".to_owned(), "Alpha".to_owned());
    let one = entries(&[boat.clone(), local.clone(), alpha.clone()]);
    let other = entries(&[alpha, boat, local]);
    assert_eq!(one, other);
    let titles: Vec<&str> = one.devices.iter().map(|item| item.title.as_str()).collect();
    assert_eq!(titles, ["Show Local", "Show Alpha", "Show boat"]);
}

#[test]
fn refused_entries_are_sent_again_once_the_retry_is_due() {
    let now = Instant::now();
    let list = entries(&[("local".into(), "Local".into())]);
    assert!(due(None, &list, None, now));
    assert!(!due(Some(&list), &list, None, now));
    assert!(!due(Some(&list), &list, Some(now + RETRY), now));
    assert!(due(Some(&list), &list, Some(now), now));
    let other = entries(&[("ssh:box".into(), "Box".into())]);
    assert!(due(Some(&list), &other, Some(now + RETRY), now));
}

#[test]
fn english_title_fits_all_75_device_name_characters() {
    let name = "é".repeat(75);
    let list = entries(&[("ssh:boat".into(), name.clone())]);
    assert_eq!(list.devices[0].title, format!("Show {name}"));
}

#[test]
fn localized_titles_keep_the_actions_marks_but_not_injected_controls() {
    let id = "ssh:boat";
    let name = "Blue\u{202e} \u{2068}Boat\u{2069}\u{202c}";
    for pseudo in Pseudo::ALL {
        crate::i18n::show(&pseudo.locale());
        let list = entries(&[(id.into(), name.into())]);
        let item = &list.devices[0];
        let expected = match pseudo {
            Pseudo::Accented => "[Şħǿǿẇ Blue Boat]",
            Pseudo::Bidi => "\u{202e}Show \u{202c}Blue Boat",
        };
        assert_eq!(item.title, expected);
        assert_eq!(item.link, Link::Device { id: id.into() });

        let long = entries(&[(id.into(), "x".repeat(200))]);
        let title = &long.devices[0].title;
        assert_eq!(title.chars().count(), MAX_LABEL);
        match pseudo {
            Pseudo::Accented => assert!(spaceport_i18n::pseudo::is_marked(title)),
            Pseudo::Bidi => assert_eq!(title, &format!("\u{202e}Show \u{202c}{}", "x".repeat(73))),
        }
    }
    crate::i18n::show(&Locale::FALLBACK);
}
