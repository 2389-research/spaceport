// ABOUTME: Tests host colors across selection and theme changes.
// ABOUTME: Keeps the distinguishing suffix on clipped machine names.
use super::*;

#[::std::prelude::v1::test]
fn machine_names_keep_the_ending_that_distinguishes_two_hosts() {
    for name in ["studio-development-west-01", "studio-development-west-02"] {
        assert_eq!(short_name(name, 32), name);
        let short = short_name(name, 8);
        assert!(short.starts_with("stu…") && short.ends_with(&name[name.len() - 2..]));
        assert!(short.width() <= 8);
    }
    assert_eq!(short_name("ab👩‍💻xyz", 5), "ab…yz");
    assert_eq!(short_name("alpha", 1), "…");
    assert_eq!(short_name("alpha", 0), "");
}

#[::std::prelude::v1::test]
fn configured_and_generated_colors_stay_readable() {
    assert_ne!(tint("relay", None), tint("orbit-01", None));
    assert_eq!(tint("relay", Some(0x123456)), 0x123456);
    for base in [0x161719, 0xf5f5fa] {
        for color in [0, 0xffffff, tint("relay", None), tint("orbit-01", None)] {
            let (ink, background) = colors(base, color, false);
            let (selected, active) = colors(base, color, true);
            assert!(contrast::ratio(ink, background) >= 4.5);
            assert!(contrast::ratio(selected, active) >= 4.5);
            assert_ne!(background, active);
        }
    }
}
