// ABOUTME: Exercises the key names the phone's toolbar sends and their codes.
// ABOUTME: Covers every catalog name, the function keys, and the refusals.
use super::*;
use crate::controller::key_code;

#[test]
fn every_catalog_key_name_maps_to_a_wire_code() {
    use ClientKeyCode as K;
    let named = [
        ("Backspace", K::Backspace),
        ("Enter", K::Enter),
        ("Left", K::Left),
        ("Right", K::Right),
        ("Up", K::Up),
        ("Down", K::Down),
        ("Home", K::Home),
        ("End", K::End),
        ("PageUp", K::PageUp),
        ("PageDown", K::PageDown),
        ("Tab", K::Tab),
        ("BackTab", K::BackTab),
        ("Delete", K::Delete),
        ("Insert", K::Insert),
        ("Esc", K::Esc),
    ];
    for (name, code) in named {
        assert_eq!(key_code(name).unwrap(), code, "{name}");
    }
    for number in 1..=12u8 {
        assert_eq!(key_code(&format!("F{number}")).unwrap(), K::F(number));
    }
    assert_eq!(key_code("a").unwrap(), K::Char('a'));
}

#[test]
fn malformed_names_refuse_instead_of_becoming_text() {
    for name in [
        "", "F0", "F13", "F1x", "f1", "Enter ", "\t", "\n", "ab",
    ] {
        assert!(key_code(name).is_err(), "{name:?}");
    }
}
