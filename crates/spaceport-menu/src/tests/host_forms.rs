//! The forms a saved device's menu opens, as values: the rename page's
//! submission, the tag page's rows and the edits they make, and the theme
//! page's rows, filter and saved value.

use crate::host::Mode;
use crate::host::rename::Form;
use crate::host::tags::{Edit, Picker};
use crate::host::theme::{self, Row};

/// The theme row that follows the app's theme, as the app words it in the
/// shown language and in English. They differ, so a query can match one.
const SHOWN: &str = "Saſe aſ app";
const ENGLISH: &str = "Same as app";

fn tags(mode: Mode, tags: &[&str]) -> Picker {
    Picker::new(
        mode,
        tags.iter().map(|tag| (*tag).to_owned()).collect::<Vec<_>>(),
    )
}

fn themes(names: &[&str], current: &Row) -> theme::Picker {
    theme::Picker::new(
        names.iter().map(|name| (*name).to_owned()).collect(),
        current,
        SHOWN,
        ENGLISH,
    )
}

fn named(name: &str) -> Row {
    Row::Named(name.to_owned())
}

#[test]
fn a_rename_is_not_sent_twice_or_while_its_name_is_composing() {
    let mut form = Form::default();
    assert!(form.ready(false));
    assert!(!form.writing());
    // A draft the input system is still composing is never sent.
    assert!(!form.ready(true));

    form.began();
    assert!(form.writing());
    assert!(!form.ready(false));
    assert!(!form.ready(true));

    // The write ended, whether or not the catalog took the name.
    form.written();
    assert!(!form.writing());
    assert!(form.ready(false));
}

#[test]
fn move_to_lists_the_offered_tags_then_no_group_and_also_tagged_lists_only_tags() {
    let moving = tags(Mode::MoveTo, &["personal", "work"]);
    assert_eq!(moving.tags(), ["personal", "work"]);
    assert_eq!(moving.count(), 3);
    assert_eq!(moving.mode(), Mode::MoveTo);

    let adding = tags(Mode::AlsoTagged, &["personal", "work"]);
    assert_eq!(adding.count(), 2);
    // Only Also tagged over a device with no tag to offer lists nothing.
    assert_eq!(tags(Mode::AlsoTagged, &[]).count(), 0);
}

#[test]
fn the_keys_step_through_the_rows_and_wrap_at_either_end() {
    let mut picker = tags(Mode::MoveTo, &["personal", "work"]);
    assert_eq!(picker.selected(), None);
    // Down starts at the first row and up at the last.
    picker.stepped(false);
    assert_eq!(picker.selected(), Some(0));
    picker.stepped(false);
    assert_eq!(picker.selected(), Some(1));
    picker.stepped(false);
    assert_eq!(picker.selected(), Some(2));
    picker.stepped(false);
    assert_eq!(picker.selected(), Some(0));
    picker.stepped(true);
    assert_eq!(picker.selected(), Some(2));

    let mut empty = tags(Mode::AlsoTagged, &[]);
    empty.stepped(false);
    assert_eq!(empty.selected(), None);
    empty.stepped(true);
    assert_eq!(empty.selected(), None);
}

#[test]
fn applying_a_row_moves_the_device_or_toggles_the_tag_it_names() {
    let mut moving = tags(Mode::MoveTo, &["personal", "work"]);
    // The tag the keys are on.
    moving.stepped(false);
    moving.stepped(false);
    assert_eq!(
        moving.edited(None),
        Some(Edit::Move(Some("work".to_owned())))
    );
    // No group, the row after the last tag.
    moving.stepped(false);
    assert_eq!(moving.edited(None), Some(Edit::Move(None)));

    let mut adding = tags(Mode::AlsoTagged, &["personal", "work"]);
    adding.stepped(false);
    assert_eq!(
        adding.edited(None),
        Some(Edit::Toggle("personal".to_owned()))
    );
    // Nothing selected and nothing typed sends nothing.
    assert_eq!(tags(Mode::AlsoTagged, &[]).edited(None), None);
}

#[test]
fn a_typed_name_is_applied_before_the_row_the_keys_are_on() {
    let mut picker = tags(Mode::MoveTo, &["personal"]);
    picker.stepped(false);
    assert_eq!(
        picker.edited(Some("client acme")),
        Some(Edit::Move(Some("client acme".to_owned())))
    );
    let mut adding = tags(Mode::AlsoTagged, &["personal"]);
    adding.stepped(false);
    assert_eq!(
        adding.edited(Some("client acme")),
        Some(Edit::Toggle("client acme".to_owned()))
    );
}

#[test]
fn choosing_a_row_applies_that_row_and_saving_a_tag_leaves_the_keys_on_it() {
    let mut picker = tags(Mode::AlsoTagged, &["personal", "work"]);
    assert_eq!(picker.choosing(1), Some(Edit::Toggle("work".to_owned())));
    // An index the page does not list sends nothing.
    assert_eq!(picker.choosing(2), None);
    let moving = tags(Mode::MoveTo, &["personal"]);
    assert_eq!(moving.choosing(1), Some(Edit::Move(None)));
    assert_eq!(moving.choosing(2), None);

    picker.stepped(false);
    assert_eq!(picker.selected(), Some(0));
    picker.replace(vec!["work".to_owned(), "client acme".to_owned()]);
    assert_eq!(picker.tags(), ["work", "client acme"]);
    assert_eq!(picker.selected(), Some(0));
    // The tags it now lists are the ones a second Enter applies.
    assert_eq!(picker.edited(None), Some(Edit::Toggle("work".to_owned())));
}

#[test]
fn a_saved_theme_names_the_side_the_app_shows() {
    assert_eq!(theme::current(None, true), Row::App);
    assert_eq!(theme::current(None, false), Row::App);
    let pair = Some("light:Catppuccin Latte,dark:Dracula");
    assert_eq!(theme::current(pair, true), named("Catppuccin Latte"));
    assert_eq!(theme::current(pair, false), named("Dracula"));
    assert_eq!(theme::current(Some("Nord"), true), named("Nord"));
    assert_eq!(theme::current(Some("Nord"), false), named("Nord"));
}

#[test]
fn a_chosen_theme_keeps_the_pair_s_other_side() {
    let pair = Some("light:Catppuccin Latte,dark:Dracula");
    assert_eq!(theme::saved(&Row::App, pair, true), None);
    assert_eq!(
        theme::saved(&named("Nord"), pair, true),
        Some("light:Nord,dark:Dracula".to_owned())
    );
    assert_eq!(
        theme::saved(&named("Nord"), pair, false),
        Some("light:Catppuccin Latte,dark:Nord".to_owned())
    );
    // A device that names one theme names it on both sides.
    assert_eq!(
        theme::saved(&named("Nord"), Some("Dracula"), true),
        Some("Nord".to_owned())
    );
    assert_eq!(
        theme::saved(&named("Nord"), None, false),
        Some("Nord".into())
    );
}

#[test]
fn a_theme_page_lists_the_app_row_then_every_name_and_opens_on_the_saved_one() {
    let picker = themes(&["Nord", "dracula", "Catppuccin Mocha"], &named("dracula"));
    assert_eq!(
        picker.rows(),
        [
            Row::App,
            named("Catppuccin Mocha"),
            named("dracula"),
            named("Nord"),
        ]
    );
    assert_eq!(picker.selected(), 2);
    assert_eq!(picker.row(), Some(&named("dracula")));

    // Following the app opens on its row.
    let following = themes(&["Nord"], &Row::App);
    assert_eq!(following.selected(), 0);
    assert_eq!(following.row(), Some(&Row::App));
}

#[test]
fn a_theme_file_the_device_names_is_listed_beside_the_ones_found() {
    let picker = themes(&["Nord"], &named("/themes/mine.toml"));
    assert_eq!(
        picker.rows(),
        [Row::App, named("/themes/mine.toml"), named("Nord")]
    );
    assert_eq!(picker.row(), Some(&named("/themes/mine.toml")));
}

#[test]
fn the_field_keeps_the_rows_whose_name_contains_the_query() {
    let mut picker = themes(&["Nord", "Catppuccin Mocha", "Dracula"], &Row::App);
    picker.filter("mocha", SHOWN, ENGLISH);
    assert_eq!(picker.rows(), [named("Catppuccin Mocha")]);
    assert_eq!(picker.selected(), 0);

    // Case is ignored, as are the query's own spaces.
    picker.filter("  DRAC ", SHOWN, ENGLISH);
    assert_eq!(picker.rows(), [named("Dracula")]);
    picker.filter("nothing", SHOWN, ENGLISH);
    assert_eq!(picker.rows(), []);
    assert_eq!(picker.row(), None);
}

#[test]
fn the_app_row_matches_the_shown_language_and_english_alike() {
    let mut picker = themes(&["Nord"], &Row::App);
    picker.filter("ſe aſ", SHOWN, ENGLISH);
    assert_eq!(picker.rows(), [Row::App]);
    picker.filter("same", SHOWN, ENGLISH);
    assert_eq!(picker.rows(), [Row::App]);
    // Both words are the app's, so a query for the shown one never keeps a
    // theme by accident.
    picker.filter("Same as app", SHOWN, ENGLISH);
    assert_eq!(picker.rows(), [Row::App]);
}

#[test]
fn the_keys_step_through_the_rows_and_wrap_and_stay_where_a_list_grows_around_them() {
    let mut picker = themes(&["Nord", "Dracula"], &Row::App);
    assert_eq!(picker.rows().len(), 3);
    picker.stepped(true);
    assert_eq!(picker.selected(), 2);
    picker.stepped(false);
    assert_eq!(picker.selected(), 0);
    picker.select(1);
    assert_eq!(picker.row(), Some(&named("Dracula")));

    // A listing that arrives while someone chooses keeps their row.
    picker.refilled(
        vec!["Nord".to_owned(), "Dracula".to_owned(), "Ayu".to_owned()],
        &Row::App,
        "",
        SHOWN,
        ENGLISH,
    );
    assert_eq!(picker.row(), Some(&named("Dracula")));

    // A row the new listing no longer has leaves the keys at the top.
    picker.filter("ayu", SHOWN, ENGLISH);
    picker.refilled(
        vec!["Nord".to_owned(), "Dracula".to_owned()],
        &Row::App,
        "ayu",
        SHOWN,
        ENGLISH,
    );
    assert_eq!(picker.selected(), 0);

    // Nothing to step through leaves the keys where they are.
    picker.filter("nothing", SHOWN, ENGLISH);
    picker.select(4);
    picker.stepped(false);
    assert_eq!(picker.selected(), 4);
}
