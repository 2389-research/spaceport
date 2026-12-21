//! A sidebar draft writes only the keys it changed, so a reload keeps every
//! other key as the file read it, while a quit still writes a key dragged
//! back to the value the file already had.

use crate::sidebar_draft::{SidebarIntent, SidebarTouched, diff_preferences, touched_preferences};
use crate::{Ambient, AmbientColours, Config, Preference};

/// A saved config and a draft of it that indents rows and colours one host.
fn saved_and_draft() -> (Config, SidebarIntent) {
    let mut saved = Config::default();
    saved.sidebar_style.hosts.insert("Work".into(), 0x112233);
    let mut intent = SidebarIntent::of(&saved);
    intent.style.overrides.indent = Some(20.);
    intent.touched = SidebarTouched::between(&saved.sidebar_style, &intent.style);
    (saved, intent)
}

#[test]
fn a_commit_writes_only_the_keys_that_differ_from_the_file() {
    let (saved, intent) = saved_and_draft();
    assert_eq!(
        diff_preferences(&saved, &intent),
        [Preference::SidebarIndent(Some(20.))]
    );
}

#[test]
fn a_key_dragged_back_to_the_file_s_value_is_still_written_on_quit() {
    let (saved, mut intent) = saved_and_draft();
    intent.style.overrides.indent = None;
    assert_eq!(
        diff_preferences(&saved, &intent),
        [],
        "a commit writes nothing that matches the file"
    );
    assert_eq!(
        touched_preferences(&intent),
        [Preference::SidebarIndent(None)],
        "a quit cannot know what an in-flight save left, so it writes the revert"
    );
}

/// A draft that changes only whose colours the ambient scene draws in writes
/// that one key: every other `[sidebar]` key stays as the file has it.
#[test]
fn a_draft_that_changes_only_the_scene_colours_writes_only_that_key() {
    let saved = Config::default();
    let mut intent = SidebarIntent::of(&saved);
    intent.style.ambient_colours = AmbientColours::Own;
    intent.touched = SidebarTouched::between(&saved.sidebar_style, &intent.style);
    assert_eq!(
        diff_preferences(&saved, &intent),
        [Preference::SidebarAmbientColours(AmbientColours::Own)]
    );
    let mut decided = Config::default();
    intent.overlay(&mut decided);
    let mut expected = Config::default();
    expected.sidebar_style.ambient_colours = AmbientColours::Own;
    assert_eq!(decided.sidebar_style, expected.sidebar_style);
}

/// A draft that changes only the studies that draw their own colours writes
/// that one key: every other `[sidebar]` key stays as the file has it.
#[test]
fn a_draft_that_changes_only_the_colour_studies_writes_only_that_key() {
    let saved = Config::default();
    let mut intent = SidebarIntent::of(&saved);
    intent.style.ambient_colour_studies = vec![Ambient::Strata, Ambient::Ward];
    intent.touched = SidebarTouched::between(&saved.sidebar_style, &intent.style);
    assert_eq!(
        diff_preferences(&saved, &intent),
        [Preference::SidebarAmbientColourStudies(vec![
            Ambient::Strata,
            Ambient::Ward
        ])]
    );
    let mut decided = Config::default();
    intent.overlay(&mut decided);
    let mut expected = Config::default();
    expected.sidebar_style.ambient_colour_studies = vec![Ambient::Strata, Ambient::Ward];
    assert_eq!(decided.sidebar_style, expected.sidebar_style);
}

/// A list toggled back to what the file already holds is still touched, so a
/// quit puts it back, while a commit writes nothing at all.
#[test]
fn a_list_toggled_back_to_the_file_s_list_commits_nothing() {
    let mut saved = Config::default();
    saved.sidebar_style.ambient_colour_studies = vec![Ambient::Strata];
    let mut intent = SidebarIntent::of(&saved);
    intent.style.ambient_colour_studies.clear();
    intent.touched = SidebarTouched::between(&saved.sidebar_style, &intent.style);
    intent.style.ambient_colour_studies = vec![Ambient::Strata];
    assert_eq!(diff_preferences(&saved, &intent), []);
    assert_eq!(
        touched_preferences(&intent),
        [Preference::SidebarAmbientColourStudies(vec![
            Ambient::Strata
        ])],
        "a quit writes the revert, as it does for every touched key"
    );
    // An edit that leaves the list as the file has it with a fresh draft
    // touches nothing and writes nothing.
    let mut no_op = SidebarIntent::of(&saved);
    no_op.style.ambient_colour_studies = vec![Ambient::Strata];
    no_op.touched = SidebarTouched::between(&saved.sidebar_style, &no_op.style);
    assert_eq!(no_op.touched.keys().next(), None);
    assert_eq!(diff_preferences(&saved, &no_op), []);
    assert_eq!(touched_preferences(&no_op), []);
}

#[test]
fn a_host_added_then_dropped_again_is_written_as_removed() {
    let mut saved = Config::default();
    saved.sidebar_style.hosts.insert("Work".into(), 0x112233);
    let mut intent = SidebarIntent::of(&saved);
    intent.style.hosts.clear();
    intent.touched = SidebarTouched::between(&saved.sidebar_style, &intent.style);
    assert_eq!(
        touched_preferences(&intent),
        [Preference::HostColor {
            host: "Work".into(),
            color: None,
        }]
    );
}

#[test]
fn a_rebase_keeps_the_touched_keys_and_takes_the_rest_from_the_file() {
    let (saved, mut intent) = saved_and_draft();
    intent.style.hosts.insert("Work".into(), 0x999999);
    intent.touched = SidebarTouched::between(&saved.sidebar_style, &intent.style);
    let mut loaded = Config::default();
    loaded.sidebar_style.overrides.gap = Some(8.);
    loaded.sidebar_style.hosts.insert("Home".into(), 0x445566);
    intent.rebase(&loaded);
    assert_eq!(intent.style.overrides.indent, Some(20.));
    assert_eq!(intent.style.overrides.gap, Some(8.));
    assert_eq!(
        intent.style.hosts.get("Home").copied(),
        Some(0x445566),
        "a host the draft never touched is the file's"
    );
    assert_eq!(
        intent.style.hosts.get("Work").copied(),
        Some(0x999999),
        "a host the draft changed keeps the draft's colour"
    );
}
