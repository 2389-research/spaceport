//! The Theme page drawn on its own: each control reports the value it asks for,
//! every row the catalog names is where search looks for it, the pair's side
//! row is drawn only while the theme follows the system, the open-file button
//! only while the saved theme is a file, and every id the page names is a
//! message.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::RefCell, rc::Rc};

/// A page that records every report its controls make.
struct Harness {
    reports: Rc<RefCell<Vec<Report>>>,
    values: Values<'static>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let reports = self.reports.clone();
        div().size_full().p(px(20.)).child(super::theme(
            look,
            self.values.clone(),
            Supplied {
                search: div()
                    .debug_selector(|| "search".into())
                    .h(px(32.))
                    .into_any_element(),
                results: div()
                    .debug_selector(|| "results".into())
                    .flex_1()
                    .into_any_element(),
                window: div()
                    .debug_selector(|| "window-rows".into())
                    .h(px(40.))
                    .into_any_element(),
            },
            move |report, _, _| reports.borrow_mut().push(report.clone()),
        ))
    }
}

/// The page's values: a single dark theme of this app's own, both libraries
/// listed, and no file behind the saved theme.
fn values() -> Values<'static> {
    Values {
        contrast_from_system: false,
        drafted_theme: "Nord",
        editing_light: false,
        follows_herdr: false,
        high_contrast: false,
        is_light: false,
        open_file: None,
        sources: Sources::ALL,
    }
}

/// The page showing `values`, and every report it makes.
fn harness<'a>(
    cx: &'a mut TestAppContext,
    values: Values<'static>,
) -> (Rc<RefCell<Vec<Report>>>, &'a mut VisualTestContext) {
    let reports = Rc::new(RefCell::new(Vec::new()));
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        values,
    });
    cx.simulate_resize(size(px(960.), px(1200.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (reports, cx)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    cx.run_until_parked();
}

/// A click on a selector built from a table, which gpui can only look up by a
/// `'static` name.
fn click_named(cx: &mut VisualTestContext, selector: String) {
    click(cx, Box::leak(selector.into_boxed_str()));
}

/// The last report, taken off the list.
fn reported(reports: &Rc<RefCell<Vec<Report>>>) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// Every row the page draws is one the catalog names, so search finds it, and
/// the rows the window hands in are where the page places them.
#[gpui::test]
fn every_row_the_page_draws_is_a_catalogued_row(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, values());
    for entry in [
        &catalog::THEME_MODE,
        &catalog::THEME_FOLLOW,
        &catalog::THEME_CONTRAST,
        &catalog::THEME_SOURCE,
    ] {
        assert!(cx.debug_bounds(entry.id).is_some(), "{}", entry.id);
    }
    for selector in ["search", "results", "window-rows"] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    assert!(cx.debug_bounds("theme-source-control-0").is_some());
    assert!(cx.debug_bounds("theme-source-control-1").is_some());
    assert!(cx.debug_bounds("theme-source-control-2").is_some());
}

/// Each mode reports the one it picks, and the mode in force reports nothing.
#[gpui::test]
fn each_mode_reports_the_one_it_picks(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    for (index, mode) in [Mode::Light, Mode::Dark, Mode::System]
        .into_iter()
        .enumerate()
    {
        click_named(cx, format!("theme-mode-control-{index}"));
        let made = reported(&reports);
        if mode == Mode::Dark {
            assert!(made.is_none(), "the mode in force reported {made:?}");
        } else {
            assert!(
                matches!(made, Some(Report::Mode(picked)) if picked == mode),
                "{mode:?} reported {made:?}"
            );
        }
    }
}

/// A theme that follows the system draws the side row, which reports the side
/// the grid is to edit.
#[gpui::test]
fn the_side_row_reports_the_side_it_picks(cx: &mut TestAppContext) {
    let (reports, cx) = harness(
        cx,
        Values {
            drafted_theme: "light:Nord,dark:Dracula",
            ..values()
        },
    );
    assert!(cx.debug_bounds("theme-side").is_some());
    assert!(cx.debug_bounds("theme-side-control-0").is_some());
    click(cx, "theme-side-control-0");
    assert!(
        matches!(reported(&reports), Some(Report::Side(true))),
        "the light side is the one picked"
    );
}

/// A single theme has no pair for the side row to choose between.
#[gpui::test]
fn a_single_theme_draws_no_side_row(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, values());
    assert!(cx.debug_bounds("theme-side").is_none());
    assert!(cx.debug_bounds("theme-side-control-0").is_none());
}

/// The follow switch reports the state it moves to, in both directions.
#[gpui::test]
fn the_follow_switch_reports_the_state_it_moves_to(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "theme-follow-toggle");
    assert!(
        matches!(reported(&reports), Some(Report::Follow(true))),
        "following Herdr's own theme"
    );
    let (reports, cx) = harness(
        cx,
        Values {
            follows_herdr: true,
            ..values()
        },
    );
    click(cx, "theme-follow-toggle");
    assert!(
        matches!(reported(&reports), Some(Report::Follow(false))),
        "no longer following Herdr's own theme"
    );
}

/// The last frame's accessibility tree, drawn with accessibility on.
fn drawn_tree(cx: &mut VisualTestContext) -> String {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"))
}

/// The node of `tree` a screen reader hears as the switch named `label`.
fn switch_node<'a>(tree: &'a str, label: &str) -> &'a str {
    let wanted = format!("\"label\": \"{label}\"");
    tree.split("\"accesskit_id\": \"")
        .skip(1)
        .find(|node| node.contains("\"role\": \"Switch\"") && node.contains(wanted.as_str()))
        .unwrap_or_else(|| panic!("no switch named {label}"))
}

/// While the system's own contrast theme forces High, the switch shows it and
/// cannot change it, and the row says the system sets it.
#[gpui::test]
fn a_system_contrast_theme_draws_high_on_a_switch_that_cannot_change_it(cx: &mut TestAppContext) {
    let (reports, cx) = harness(
        cx,
        Values {
            contrast_from_system: true,
            high_contrast: true,
            ..values()
        },
    );
    let title = message(catalog::THEME_CONTRAST.title, &[]);
    cx.simulate_accessibility_activation();
    let tree = drawn_tree(cx);
    let switch = switch_node(&tree, &title);
    assert!(
        switch.contains("\"toggled\": \"True\""),
        "the switch shows High: {switch}"
    );
    assert!(
        cx.debug_bounds("theme-contrast-reason").is_some(),
        "the row says the system sets it"
    );
    assert!(
        cx.debug_bounds("theme-contrast-description").is_none(),
        "the reason replaces the description"
    );
    click(cx, "theme-contrast-toggle");
    assert!(
        reports.borrow().is_empty(),
        "the switch cannot change it: {:?}",
        reports.borrow()
    );
}

/// Without a system contrast theme the switch is the one that writes.
#[gpui::test]
fn a_system_setting_does_not_disable_the_contrast_switch_otherwise(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, values());
    assert!(cx.debug_bounds("theme-contrast-reason").is_none());
}

/// The contrast switch reports the contrast it switches to, in both directions.
#[gpui::test]
fn the_contrast_switch_reports_the_contrast_it_switches_to(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "theme-contrast-toggle");
    assert!(
        matches!(reported(&reports), Some(Report::Contrast(Contrast::High))),
        "the high contrast"
    );
    let (reports, cx) = harness(
        cx,
        Values {
            high_contrast: true,
            ..values()
        },
    );
    click(cx, "theme-contrast-toggle");
    assert!(
        matches!(
            reported(&reports),
            Some(Report::Contrast(Contrast::Standard))
        ),
        "the standard contrast"
    );
}

/// Each library segment reports the libraries it lists, and the ones already
/// listed report nothing.
#[gpui::test]
fn each_library_reports_the_sources_it_lists(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    for (index, sources) in [
        (0, None),
        (
            1,
            Some(Sources {
                ghostty: true,
                herdr: false,
            }),
        ),
        (
            2,
            Some(Sources {
                ghostty: false,
                herdr: true,
            }),
        ),
    ] {
        click_named(cx, format!("theme-source-control-{index}"));
        let made = reported(&reports);
        match sources {
            None => assert!(made.is_none(), "both libraries reported {made:?}"),
            Some(sources) => assert!(
                matches!(made, Some(Report::Sources(picked)) if picked == sources),
                "segment {index} reported {made:?}"
            ),
        }
    }
}

/// A library Herdr does not list marks the strip at the one it does: the
/// segment in force reports nothing, and the one beside it reports its own.
#[gpui::test]
fn the_strip_marks_the_library_that_is_listed(cx: &mut TestAppContext) {
    let (reports, cx) = harness(
        cx,
        Values {
            sources: Sources {
                ghostty: false,
                herdr: true,
            },
            ..values()
        },
    );
    click(cx, "theme-source-control-2");
    assert!(
        reported(&reports).is_none(),
        "only Herdr's themes are listed"
    );
    click(cx, "theme-source-control-0");
    assert!(
        matches!(reported(&reports), Some(Report::Sources(sources)) if sources == Sources::ALL),
        "both libraries"
    );
}

/// The open-file button opens the file the saved theme is, when it is one.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn the_open_file_button_opens_the_saved_theme(cx: &mut TestAppContext) {
    let path = PathBuf::from("/themes/nord");
    let (reports, cx) = harness(
        cx,
        Values {
            open_file: Some(path.clone()),
            ..values()
        },
    );
    click(cx, "theme-open-file");
    assert!(
        matches!(reported(&reports), Some(Report::OpenFile(opened)) if opened == path),
        "the saved theme's file"
    );
}

/// A saved theme that is not a file leaves nothing to open.
#[gpui::test]
fn no_open_file_button_without_a_file(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, values());
    assert!(cx.debug_bounds("theme-open-file").is_none());
}

/// A saved theme names a file only when it is one: an absolute path is kept as
/// it is, a `~/` path expands to the home directory, and a theme's own name
/// is not a path at all. Absolute means the platform's own rule, so the
/// fixture is built from the temp root rather than spelled with a slash.
#[test]
fn theme_file_reads_a_saved_theme_as_a_path() {
    let absolute = std::env::temp_dir().join("themes").join("nord");
    assert_eq!(theme_file(&absolute.display().to_string()), Some(absolute));
    // `~/` expands against `HOME` exactly as the implementation reads it; a
    // platform without that variable declines the path.
    match std::env::var_os("HOME") {
        Some(home) => assert_eq!(
            theme_file("~/themes/nord"),
            Some(PathBuf::from(home).join("themes/nord"))
        ),
        None => assert_eq!(theme_file("~/themes/nord"), None),
    }
    assert_eq!(theme_file("Nord"), None);
}

/// Every id the page names is a message in English, so none can go missing
/// from a language, and the pair's description names the theme on each side.
#[test]
fn every_id_the_page_names_is_a_message() {
    let none: &[&str] = &[];
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    let ids = MESSAGE_IDS.iter().copied().chain([OPEN_FILE]);
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let ids = MESSAGE_IDS.iter().copied();
    for id in ids {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
    assert_eq!(
        spaceport_i18n::takes(SIDE_HINT),
        Some(&["dark", "light"] as &[&str])
    );
}
