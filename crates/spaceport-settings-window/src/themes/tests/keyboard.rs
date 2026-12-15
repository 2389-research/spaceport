//! Where the grid's keys land: a row kept inside the listing, the row already
//! shown, and the query Escape dismisses.
use super::*;
use core::prelude::v1::test;

#[test]
fn only_the_keys_the_grid_answers_are_parsed() {
    for (key, expected) in [
        ("up", Key::Up),
        ("down", Key::Down),
        ("enter", Key::Enter),
        ("escape", Key::Escape),
    ] {
        assert_eq!(Key::parse(key), Some(expected));
    }
    for key in ["", "tab", "backspace", "n", "Up", "left"] {
        assert_eq!(Key::parse(key), None, "{key} is the field's");
    }
}

#[test]
fn a_step_keeps_the_row_inside_the_listing() {
    // A row down lands a row further across the grid, a row up lands back.
    assert_eq!(Key::Down.intent(Some(0), 7, 2), Some(Intent::Select(2)));
    assert_eq!(Key::Up.intent(Some(2), 7, 2), Some(Intent::Select(0)));
    // The first and last rows are the ends: no key carries the selection past
    // them into another row of the grid.
    assert_eq!(Key::Up.intent(Some(0), 7, 2), Some(Intent::Select(0)));
    assert_eq!(Key::Down.intent(Some(6), 7, 2), Some(Intent::Select(6)));
    assert_eq!(Key::Down.intent(Some(4), 5, 2), Some(Intent::Select(4)));
}

#[test]
fn enter_takes_the_row_shown_and_escape_dismisses_the_query() {
    assert_eq!(Key::Enter.intent(Some(4), 7, 2), Some(Intent::Select(4)));
    assert_eq!(Key::Escape.intent(Some(4), 7, 2), Some(Intent::Dismiss));
    // Dismissal is about the query, not the rows, so an empty grid still has
    // one to dismiss.
    assert_eq!(Key::Escape.intent(None, 0, 2), Some(Intent::Dismiss));
}

#[test]
fn an_empty_listing_and_a_stale_selection_land_nowhere() {
    for key in [Key::Up, Key::Down, Key::Enter] {
        assert_eq!(key.intent(None, 0, 2), None, "{key:?}");
        assert_eq!(key.intent(Some(3), 0, 2), None, "{key:?}");
    }
    // A selection a narrower query outlived steps into its own listing, or
    // nowhere when the step would leave it.
    assert_eq!(Key::Down.intent(Some(9), 3, 4), Some(Intent::Select(2)));
    assert_eq!(Key::Up.intent(Some(9), 3, 4), None);
}
