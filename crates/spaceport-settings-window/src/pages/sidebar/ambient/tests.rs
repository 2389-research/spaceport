//! The ambient picker's gallery drawn on its own: every style is listed under
//! its group, a query keeps only what it matches, the keys step and wrap by
//! the columns the grid draws, a tile picks the style it names, and a click
//! outside the panel or on its close button dismisses it.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::RefCell, rc::Rc};

/// Every report the picker made, in the order its controls made them.
type Reports = Rc<RefCell<Vec<Report>>>;

/// The width of the window the harness draws, and the width its nav rail takes.
const WINDOW: f32 = 960.;
const RAIL: f32 = 184.;

struct Harness {
    reports: Reports,
    current: Ambient,
    items: Vec<Item>,
    navigation_width: f32,
    query: String,
    selected: usize,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let reports = self.reports.clone();
        let scroll = ScrollHandle::new();
        div().size_full().child(picker(
            SettingsLook::new(&Theme::default(), BASE_UI_SIZE),
            Values {
                current: self.current,
                items: &self.items,
                navigation_width: self.navigation_width,
                query: &self.query,
                selected: self.selected,
                viewport_height: 900.,
            },
            Supplied {
                search: div()
                    .debug_selector(|| "search".into())
                    .h(px(28.))
                    .into_any_element(),
                scroll: &scroll,
            },
            move |report, _, _| reports.borrow_mut().push(report.clone()),
        ))
    }
}

/// The gallery listing `items` for `query`, with the keys on `selected`, and
/// every report it makes.
fn harness<'a>(
    cx: &'a mut TestAppContext,
    items: Vec<Item>,
    query: &str,
    selected: usize,
) -> (Reports, &'a mut VisualTestContext) {
    harness_beside(cx, items, query, selected, RAIL)
}

/// The gallery `harness` draws, beside a nav rail that takes
/// `navigation_width` pixels of the window.
fn harness_beside<'a>(
    cx: &'a mut TestAppContext,
    items: Vec<Item>,
    query: &str,
    selected: usize,
    navigation_width: f32,
) -> (Reports, &'a mut VisualTestContext) {
    let reports = Reports::default();
    let recorded = reports.clone();
    let query = query.to_owned();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        current: Ambient::Wayfinder,
        items,
        navigation_width,
        query,
        selected,
    });
    cx.simulate_resize(size(px(WINDOW), px(900.)));
    draw(cx);
    (reports, cx)
}

/// The bounds of `style`'s tile, found by the selector the gallery names it.
fn tile_bounds(cx: &mut VisualTestContext, style: Ambient) -> Bounds<Pixels> {
    let selector: &'static str =
        Box::leak(format!("settings-ambient-tile-{}", style.as_str()).into_boxed_str());
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    draw(cx);
}

/// The last report, taken off the list.
fn reported(reports: &Reports) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// A key press of `key`, as the window hands one to the picker.
fn key(key: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

/// Every group's heading and every family's caption lead the styles they hold,
/// and every style is one tile in [`Ambient::ALL`] order.
#[test]
fn the_gallery_lists_every_style_under_its_group() {
    let listed = items("");
    let headings: Vec<Section> = listed
        .iter()
        .filter_map(|item| match item {
            Item::Heading(section) => Some(*section),
            _ => None,
        })
        .collect();
    assert_eq!(headings, Section::ALL.to_vec());
    let captions: Vec<Family> = listed
        .iter()
        .filter_map(|item| match item {
            Item::Caption(family) => Some(*family),
            _ => None,
        })
        .collect();
    assert_eq!(captions, Family::ALL.to_vec());
    let styles: Vec<Ambient> = listed
        .iter()
        .filter_map(|item| match item {
            Item::Tile(style) => Some(*style),
            _ => None,
        })
        .collect();
    assert_eq!(styles, Ambient::ALL.to_vec(), "every style, once each");
}

/// A style's group and family come from its place in [`Ambient::ALL`], and
/// every style is in one of the three groups.
#[test]
fn every_style_has_one_group_and_the_exo_array_has_four_families() {
    assert_eq!(
        CLASSIC + ALIEN + EXO_FAMILY * Family::ALL.len(),
        Ambient::ALL.len()
    );
    for style in Ambient::ALL {
        let place = place(*style);
        assert_eq!(
            section(*style),
            match place {
                place if place < CLASSIC => Section::Classic,
                place if place < CLASSIC + ALIEN => Section::Alien,
                _ => Section::Exo,
            }
        );
        assert_eq!(
            family(*style).is_some(),
            place >= CLASSIC + ALIEN,
            "{style:?}"
        );
    }
}

/// A query keeps the styles it names, or whose group or family it names, and
/// nothing else.
#[test]
fn a_query_keeps_only_what_matches() {
    let listed = |query: &str| -> Vec<Ambient> {
        items(query)
            .into_iter()
            .filter_map(|item| match item {
                Item::Tile(style) => Some(style),
                _ => None,
            })
            .collect()
    };
    let optics = listed("optics");
    assert_eq!(optics.len(), EXO_FAMILY, "{optics:?}");
    assert!(
        optics
            .iter()
            .all(|style| family(*style) == Some(Family::Optics))
    );
    assert_eq!(listed("Optics"), optics, "a query ignores case");
    assert_eq!(listed("  optics  "), optics, "a query ignores space");
    assert_eq!(listed("alien instruments").len(), ALIEN);
    assert_eq!(listed("Warp"), vec![Ambient::Warp]);
    assert_eq!(listed("strata"), vec![Ambient::Strata]);
    assert!(listed("hlarg").is_empty());
    assert!(items("hlarg").is_empty(), "no heading survives the query");
}

/// The keys step by one tile, or by the columns the grid drew, and wrap at
/// either end of the query's list.
#[test]
fn the_keys_step_and_wrap_by_the_columns() {
    let mut picker = Picker::new(Ambient::Off);
    let count = Ambient::ALL.len();
    assert_eq!(
        picker.selected(),
        0,
        "the picker opens on the style in force"
    );
    assert_eq!(picker.key(&key("down"), 6), Some(Intent::Step));
    assert_eq!(picker.selected(), 6);
    assert_eq!(picker.key(&key("up"), 6), Some(Intent::Step));
    assert_eq!(picker.selected(), 0, "the first row wraps to the last");
    assert_eq!(picker.key(&key("end"), 6), Some(Intent::Step));
    assert_eq!(picker.selected(), count - 1);
    assert_eq!(picker.key(&key("right"), 6), Some(Intent::Step));
    assert_eq!(picker.selected(), 0, "the last tile wraps to the first");
    assert_eq!(picker.key(&key("left"), 6), Some(Intent::Step));
    assert_eq!(picker.selected(), count - 1);
    assert_eq!(picker.key(&key("home"), 6), Some(Intent::Step));
    assert_eq!(picker.selected(), 0);
    // More columns than tiles still steps one wrapped row at a time.
    picker.query("optics");
    assert_eq!(picker.key(&key("down"), 96), Some(Intent::Step));
    assert!(picker.selected() < EXO_FAMILY, "{}", picker.selected());
}

/// A tile's own name is what Enter picks, and Escape closes without picking.
#[test]
fn enter_picks_the_tile_the_keys_are_on_and_escape_dismisses() {
    let mut picker = Picker::new(Ambient::Strata);
    assert_eq!(picker.selected(), 13);
    assert_eq!(
        picker.key(&key("enter"), 6),
        Some(Intent::Pick(Ambient::Strata))
    );
    picker.query("vigil");
    assert_eq!(
        picker.key(&key("enter"), 6),
        Some(Intent::Pick(Ambient::Vigil))
    );
    assert_eq!(picker.key(&key("escape"), 6), Some(Intent::Dismiss));
    // A key the gallery does not use asks for nothing.
    assert_eq!(picker.key(&key("tab"), 6), None);
}

/// A query that leaves nothing keeps only Escape.
#[test]
fn a_query_that_leaves_nothing_still_closes() {
    let mut picker = Picker::new(Ambient::Off);
    picker.query("hlarg");
    assert!(picker.items().is_empty());
    assert_eq!(picker.key(&key("down"), 6), None);
    assert_eq!(picker.key(&key("enter"), 6), None);
    assert_eq!(picker.key(&key("escape"), 6), Some(Intent::Dismiss));
}

/// A window lays as many tiles on a row as its width allows, and a window too
/// narrow for one still lays one.
#[test]
fn the_columns_are_the_tiles_a_window_fits() {
    assert_eq!(columns(960., RAIL), 6);
    assert_eq!(
        columns(
            704. + RAIL + INSET * 2. + PADDING * 2. + GRID_PAD * 2.,
            RAIL
        ),
        6
    );
    assert_eq!(columns(700., RAIL), 4);
    assert_eq!(columns(0., RAIL), 1);
    assert_eq!(columns(f32::NAN, RAIL), 1);
}

/// A nav rail the user dragged wider leaves the grid less room, so a row holds
/// fewer tiles than it did at the rail's first width.
#[test]
fn a_wider_rail_lays_fewer_tiles_on_a_row() {
    assert_eq!(columns(960., RAIL), 6);
    assert_eq!(columns(960., RAIL + TILE + GAP), 5);
}

/// The row the arrow keys step is the row the grid draws, beside the width the
/// rail starts at and the wider one a drag leaves it.
#[gpui::test]
fn the_keys_step_the_rows_the_grid_draws(cx: &mut TestAppContext) {
    for navigation_width in [RAIL, RAIL + TILE + GAP] {
        let (_, cx) = harness_beside(cx, items(""), "", 0, navigation_width);
        let panel = cx.debug_bounds("settings-ambient-picker").unwrap();
        assert!(
            (panel.left() - px(navigation_width + INSET)).abs() <= px(1.),
            "{panel:?} starts beside the rail"
        );
        // The Alien Instruments group holds ten tiles, so the first row of it
        // is a full one: the tiles drawn beside the first of them are the
        // columns the arrow keys step.
        let top = tile_bounds(cx, Ambient::ALL[CLASSIC]).top();
        let drawn = Ambient::ALL
            .iter()
            .filter(|style| (tile_bounds(cx, **style).top() - top).abs() <= px(1.))
            .count();
        assert_eq!(
            drawn,
            columns(WINDOW, navigation_width),
            "the keys step a row the grid drew beside a {navigation_width} wide rail"
        );
    }
}

/// The line above the gallery counts what the query left of the styles there
/// are, or names every one of them while it is empty.
#[test]
fn the_count_names_what_the_query_left() {
    let counted_for = |query: &str| {
        counted(&Values {
            current: Ambient::Off,
            items: &items(query),
            navigation_width: RAIL,
            query,
            selected: 0,
            viewport_height: 900.,
        })
    };
    assert_eq!(
        counted_for(""),
        fl!(
            "settings-ambient-picker-count-all",
            total = Ambient::ALL.len()
        )
    );
    assert_eq!(
        counted_for("optics"),
        fl!(
            "settings-ambient-picker-count",
            shown = EXO_FAMILY,
            total = Ambient::ALL.len(),
        )
    );
    assert_eq!(
        no_match(&Values {
            current: Ambient::Off,
            items: &items("hlarg"),
            navigation_width: RAIL,
            query: "hlarg",
            selected: 0,
            viewport_height: 900.,
        }),
        fl!("settings-ambient-picker-no-match", query = "hlarg")
    );
}

/// The panel draws inside the window, every tile it lists, and a click on one
/// picks the style it names.
#[gpui::test]
fn a_tile_picks_the_style_it_names(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, items(""), "", 15);
    let panel = cx.debug_bounds("settings-ambient-picker").unwrap();
    let gallery = cx.debug_bounds("settings-ambient-gallery").unwrap();
    assert!(gallery.left() >= panel.left() && gallery.right() <= panel.right());
    assert!(gallery.top() >= panel.top() && gallery.bottom() <= panel.bottom());
    assert!(cx.debug_bounds("settings-ambient-no-match").is_none());
    for style in Ambient::ALL {
        assert!(
            cx.debug_bounds(Box::leak(
                format!("settings-ambient-tile-{}", style.as_str()).into_boxed_str()
            ))
            .is_some(),
            "{style:?} is a tile"
        );
    }
    click(cx, "settings-ambient-tile-vigil");
    assert!(
        matches!(reported(&reports), Some(Report::Pick(Ambient::Vigil))),
        "{:?}",
        reports.borrow()
    );
}

/// A query the gallery has nothing for says so, and draws no tile. A click
/// outside the panel, or on its close button, dismisses it.
#[gpui::test]
fn an_empty_query_says_so_and_the_panel_closes(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, items("hlarg"), "hlarg", 0);
    assert!(cx.debug_bounds("settings-ambient-no-match").is_some());
    assert!(cx.debug_bounds("settings-ambient-tile-off").is_none());
    let panel = cx.debug_bounds("settings-ambient-picker").unwrap();
    cx.simulate_click(
        point(panel.right() + px(4.), panel.center().y),
        Default::default(),
    );
    draw(cx);
    assert!(matches!(reported(&reports), Some(Report::Dismiss)));
    click(cx, "settings-ambient-picker-close");
    assert!(matches!(reported(&reports), Some(Report::Dismiss)));
}

/// Every id the picker names is a message, and the three that name their own
/// arguments take them.
#[test]
fn every_id_the_picker_names_is_a_message() {
    for id in MESSAGE_IDS {
        assert!(spaceport_i18n::takes(id).is_some(), "{id} names no message");
    }
    let counts: &[&str] = &["shown", "total"];
    assert_eq!(
        spaceport_i18n::takes("settings-ambient-picker-count"),
        Some(counts)
    );
    let total: &[&str] = &["total"];
    assert_eq!(
        spaceport_i18n::takes("settings-ambient-picker-count-all"),
        Some(total)
    );
    let query: &[&str] = &["query"];
    assert_eq!(
        spaceport_i18n::takes("settings-ambient-picker-no-match"),
        Some(query)
    );
}
