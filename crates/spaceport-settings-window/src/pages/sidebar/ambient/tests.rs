//! The ambient picker's gallery drawn on its own: every style is listed under
//! its group, a query keeps only what it matches, the keys step and wrap by
//! the columns the grid draws, a tile picks the style it names, and a click
//! outside the panel or on its close button dismisses it.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::grid::grid_width;
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::{AmbientColours, AmbientOrnaments, Theme};
use std::{cell::RefCell, rc::Rc};

mod far_reach;

/// Every report the picker made, in the order its controls made them.
type Reports = Rc<RefCell<Vec<Report>>>;

struct Harness {
    reports: Reports,
    current: Ambient,
    items: Vec<Item>,
    query: String,
    selected: usize,
    theme: Theme,
    /// Whether the gallery is drawn as the main window's popover rather than
    /// the Settings page's panel.
    popover: bool,
    /// The gallery's own keyboard, which the window focuses when its keys step
    /// into the list.
    gallery: FocusHandle,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let reports = self.reports.clone();
        let scroll = ScrollHandle::new();
        let values = Values {
            current: self.current,
            colours: AmbientColours::default(),
            ornaments: AmbientOrnaments::default(),
            items: &self.items,
            query: &self.query,
            selected: self.selected,
            tile_width: match self.popover {
                true => popover_tile_width(POPOVER_WIDTH),
                false => tile_width(960.),
            },
            gallery_height: match self.popover {
                true => popover_gallery_height(900.),
                false => gallery_height(900.),
            },
        };
        let search = div()
            .debug_selector(|| "search".into())
            .h(px(28.))
            .into_any_element();
        let keys = || Keys {
            focus: self.gallery.clone(),
            // The window answers the gallery's keys; here only the a11y tree
            // they leave behind is read.
            on_key_down: Box::new(|_: &KeyDownEvent, _: &mut Window, _: &mut App| {}),
        };
        let draw =
            move |report: Report, _: &mut Window, _: &mut App| reports.borrow_mut().push(report);
        let drawn = match self.popover {
            true => popover(
                SettingsLook::new(&self.theme, BASE_UI_SIZE),
                values,
                Supplied {
                    search,
                    scroll: &scroll,
                    keys: keys(),
                },
                draw,
            )
            .into_any_element(),
            false => picker(
                SettingsLook::new(&self.theme, BASE_UI_SIZE),
                values,
                Supplied {
                    search,
                    scroll: &scroll,
                    keys: keys(),
                },
                draw,
            )
            .into_any_element(),
        };
        div().size_full().child(drawn)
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
    harness_in(cx, items, query, selected, Theme::default())
}

/// The same gallery drawn in `theme`.
fn harness_in<'a>(
    cx: &'a mut TestAppContext,
    items: Vec<Item>,
    query: &str,
    selected: usize,
    theme: Theme,
) -> (Reports, &'a mut VisualTestContext) {
    let reports = Reports::default();
    let recorded = reports.clone();
    let query = query.to_owned();
    let (_, cx) = cx.add_window_view(move |_, cx| Harness {
        reports: recorded,
        current: Ambient::Wayfinder,
        items,
        query,
        selected,
        theme,
        popover: false,
        gallery: cx.focus_handle(),
    });
    cx.simulate_resize(size(px(960.), px(900.)));
    draw(cx);
    (reports, cx)
}

/// The same gallery as the popover the main window opens beside the sidebar.
fn popover_harness(cx: &mut TestAppContext) -> (Reports, &mut VisualTestContext) {
    let reports = Reports::default();
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, cx| Harness {
        reports: recorded,
        current: Ambient::Wayfinder,
        items: items(""),
        query: String::new(),
        selected: 0,
        theme: Theme::default(),
        popover: true,
        gallery: cx.focus_handle(),
    });
    cx.simulate_resize(size(px(960.), px(900.)));
    draw(cx);
    (reports, cx)
}

/// `name`, leaked for a `debug_bounds` lookup, which takes a `'static` one.
fn selector(name: core::fmt::Arguments<'_>) -> &'static str {
    Box::leak(format!("{name}").into_boxed_str())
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

/// Where `ambient` sits among the gallery's tiles, which is the tile the keys
/// open on and the one Enter picks.
fn placed(ambient: Ambient) -> usize {
    items("")
        .into_iter()
        .filter_map(|item| match item {
            Item::Tile(style) => Some(style),
            _ => None,
        })
        .position(|style| style == ambient)
        .unwrap_or_else(|| panic!("{ambient:?} is a tile"))
}

/// The last report, taken off the list.
fn reported(reports: &Reports) -> Option<Report> {
    // The last report that is not a preview, and the reports before it let go:
    // a pointer resting on a tile previews it on its way to picking it.
    let mut reports = reports.borrow_mut();
    let last = reports
        .iter()
        .rposition(|report| !matches!(report, Report::Preview(_)))?;
    let report = reports.remove(last);
    reports.clear();
    Some(report)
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
    // A group whose styles have not landed yet lists no heading, because the
    // gallery skips a group with no tile in it: the Night Shift's group is
    // listed by the picker slice that gives it styles to draw.
    let with_styles: Vec<Section> = Section::ALL
        .iter()
        .copied()
        .filter(|group| Ambient::ALL.iter().any(|style| section(*style) == *group))
        .collect();
    assert_eq!(headings, with_styles);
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

/// A style's group and family come from the scene it draws, and every style is
/// in exactly one of the gallery's groups: the beacon has its own, rather than
/// landing under a fabricated Exo family.
#[test]
fn every_style_has_one_group_and_only_the_exo_array_has_families() {
    assert_eq!(section(Ambient::Off), Section::Off);
    assert_eq!(section(Ambient::Beacon), Section::Fleet);
    assert_eq!(section(Ambient::Garden), Section::Fleet);
    assert_eq!(section(Ambient::Lock), Section::Alien);
    assert_eq!(section(Ambient::Cleavage), Section::Exo);
    assert_eq!(family(Ambient::Beacon), None);
    assert_eq!(family(Ambient::Lock), None);
    // Every group holds the styles whose scene names it. The Night Shift's own
    // styles land with the picker slice that draws them, so its group holds none
    // yet and borrows none from another: a style's group comes from the scene it
    // draws and never from its neighbours in [`Ambient::ALL`].
    for listed in Section::ALL
        .iter()
        .copied()
        .filter(|group| *group != Section::NightShift)
    {
        assert!(
            Ambient::ALL.iter().any(|style| section(*style) == listed),
            "{listed:?} lists no style"
        );
    }
    assert!(
        !Ambient::ALL
            .iter()
            .any(|style| section(*style) == Section::NightShift)
    );
    for style in Ambient::ALL {
        let group = section(*style);
        assert!(Section::ALL.contains(&group), "{style:?}");
        assert_eq!(family(*style).is_some(), group == Section::Exo, "{style:?}");
        if let Some(family) = family(*style) {
            assert!(
                Ambient::ALL
                    .iter()
                    .filter(|other| self::family(**other) == Some(family))
                    .count()
                    == EXO_FAMILY,
                "{style:?} left {family:?} a family of another size"
            );
        }
    }
}

/// The Duty Cycle is one group holding its seven studies, listed after the Exo
/// Array's sixteen, in the handoff's own order.
#[test]
fn the_duty_cycle_section_lists_its_seven_studies_last() {
    let listed = items("");
    let heading = listed
        .iter()
        .position(|item| matches!(item, Item::Heading(Section::DutyCycle)))
        .expect("the Duty Cycle is a heading");
    assert_eq!(section(Ambient::Branchia), Section::DutyCycle);
    assert_eq!(section(Ambient::Assay), Section::DutyCycle);
    let tiles: Vec<Ambient> = listed[heading + 1..]
        .iter()
        .take_while(|item| !matches!(item, Item::Heading(_)))
        .filter_map(|item| match item {
            Item::Tile(style) => Some(*style),
            _ => None,
        })
        .collect();
    assert_eq!(
        tiles,
        vec![
            Ambient::Branchia,
            Ambient::Detent,
            Ambient::Caduceus,
            Ambient::Sounding,
            Ambient::Selvage,
            Ambient::Umbra,
            Ambient::Assay,
        ],
        "the handoff's picker order"
    );
    let names: Vec<String> = tiles
        .iter()
        .map(|style| message(style.message(), &[]))
        .collect();
    assert_eq!(
        names,
        [
            "Branchia", "Detent", "Caduceus", "Sounding", "Selvage", "Umbra", "Assay"
        ],
        "the handoff's own names"
    );
    // The run after the heading is the seven and no more: another family's
    // heading follows them, and the Exo Array's own comes before.
    assert!(
        matches!(listed[heading + tiles.len() + 1], Item::Heading(_)),
        "another family's heading follows the Duty Cycle's seven"
    );
    assert!(
        listed[..heading]
            .iter()
            .any(|item| matches!(item, Item::Heading(Section::Exo)))
    );
}

/// The gallery draws the Duty Cycle's seven tiles, each with the study's own
/// preview in its 2:1 box, and a click on one picks the style it names.
#[gpui::test]
fn the_duty_cycle_tiles_draw_their_own_previews(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, items("duty cycle"), "duty cycle", 0);
    for style in [
        Ambient::Branchia,
        Ambient::Detent,
        Ambient::Caduceus,
        Ambient::Sounding,
        Ambient::Selvage,
        Ambient::Umbra,
        Ambient::Assay,
    ] {
        assert!(
            cx.debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}",
                style.as_str()
            )))
            .is_some(),
            "{style:?} is a tile"
        );
        let thumb = cx
            .debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}-thumb",
                style.as_str()
            )))
            .unwrap_or_else(|| panic!("{style:?} has no preview"));
        assert!(
            (thumb.size.height * 2. - thumb.size.width).abs() <= px(1.),
            "{style:?} draws its preview off a 2:1 box: {thumb:?}"
        );
    }
    click(cx, "settings-ambient-tile-umbra");
    assert!(
        matches!(reported(&reports), Some(Report::Pick(Ambient::Umbra))),
        "{:?}",
        reports.borrow()
    );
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
    assert_eq!(
        listed("alien instruments").len(),
        Ambient::ALL
            .iter()
            .filter(|style| section(**style) == Section::Alien)
            .count()
    );
    assert_eq!(
        listed("fleet"),
        vec![Ambient::Beacon, Ambient::Garden],
        "the fleet's two scenes answer to its name"
    );
    assert_eq!(
        listed("duty cycle"),
        vec![
            Ambient::Branchia,
            Ambient::Detent,
            Ambient::Caduceus,
            Ambient::Sounding,
            Ambient::Selvage,
            Ambient::Umbra,
            Ambient::Assay,
        ],
        "the Duty Cycle's seven answer to its name"
    );
    assert_eq!(
        listed("far reach").len(),
        Ambient::ALL
            .iter()
            .filter(|style| section(**style) == Section::FarReach)
            .count(),
        "the Far Reach's twenty answer to its name"
    );
    assert_eq!(listed("phase lock"), vec![Ambient::Lock]);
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
    assert_eq!(picker.selected(), placed(Ambient::Strata));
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

/// A query the gallery already lists changes nothing, so the field's own clear
/// as the picker opens cannot move the keys off the scene in force.
#[test]
fn a_query_already_listed_leaves_the_keys_alone() {
    let mut picker = Picker::new(Ambient::Vigil);
    let opened = picker.selected();
    assert_eq!(opened, placed(Ambient::Vigil));
    picker.query("");
    assert_eq!(
        picker.selected(),
        opened,
        "the empty query is the one it has"
    );
    picker.query("   ");
    assert_eq!(picker.selected(), opened, "space alone is still empty");
    picker.query("optics");
    assert_eq!(picker.selected(), 0, "a new query starts at the first tile");
    picker.key(&key("right"), 6);
    let moved = picker.selected();
    assert_eq!(moved, 1);
    picker.query("OPTICS");
    assert_eq!(picker.selected(), moved, "the same query in another case");
}

/// A key with a modifier is the field's own editing, never the gallery's.
#[test]
fn a_modified_key_is_left_to_the_field() {
    let mut picker = Picker::new(Ambient::Off);
    picker.key(&key("right"), 6);
    let moved = picker.selected();
    for modified in ["shift-left", "cmd-left", "ctrl-home", "alt-end", "fn-left"] {
        assert_eq!(picker.key(&key(modified), 6), None, "{modified}");
    }
    assert_eq!(picker.selected(), moved, "no modified key moved the keys");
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
    assert_eq!(columns(960.), 6);
    assert_eq!(
        columns(704. + NAV + INSET * 2. + BORDER * 2. + PADDING * 2. + GRID_PAD * 2.),
        6
    );
    // Four tiles and the gaps between them are the least a grid holds four in.
    assert_eq!(
        columns(
            TILE * 4. + GAP * 3. + NAV + INSET * 2. + BORDER * 2. + PADDING * 2. + GRID_PAD * 2.
        ),
        4
    );
    assert_eq!(columns(0.), 1);
    assert_eq!(columns(f32::NAN), 1);
}

/// The columns share the grid between them, so six tiles at the window's own
/// size are the mockup's 110 pixels each, and no window draws one narrower than
/// the least a tile takes.
#[test]
fn the_tiles_share_the_grid_the_columns_draw() {
    for width in [960., 1200., 700., 640., 0.] {
        let columns = columns(width);
        let drawn = columns as f32 * tile_width(width) + GAP * (columns - 1) as f32;
        assert!(tile_width(width) >= TILE, "{width} draws a narrow tile");
        assert!(
            drawn <= grid_width(width).max(TILE) + 1e-3,
            "{width} draws past its grid"
        );
        // One more tile would not fit, so the row the grid draws is the row
        // the keys step.
        assert!(
            drawn + GAP + TILE > grid_width(width).max(TILE) + 1e-3,
            "{width} holds another tile than the keys count"
        );
    }
    assert!(
        (tile_width(960.) - 110.).abs() < 0.5,
        "six tiles at the window's own size are the mockup's 110"
    );
    assert_eq!(tile_width(f32::NAN), TILE);
}

/// The row the grid draws is the row the keys step: a window's own width lays
/// its columns on one line of tiles.
#[gpui::test]
fn the_grid_draws_the_columns_the_keys_step(cx: &mut TestAppContext) {
    // One line of tiles, with none of the headings a group draws above them.
    let listed: Vec<Item> = items("")
        .into_iter()
        .filter(|item| matches!(item, Item::Tile(_)))
        .collect();
    let (_, cx) = harness(cx, listed, "", 0);
    let columns = columns(960.);
    assert_eq!(columns, 6);
    let tops: Vec<Pixels> = Ambient::ALL
        .iter()
        .take(columns)
        .map(|style| {
            cx.debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}",
                style.as_str()
            )))
            .unwrap_or_else(|| panic!("{style:?} is a tile"))
            .top()
        })
        .collect();
    assert!(
        tops.windows(2).all(|pair| pair[0] == pair[1]),
        "the first {columns} tiles share a line: {tops:?}"
    );
    let next = cx
        .debug_bounds(selector(format_args!(
            "settings-ambient-tile-{}",
            Ambient::ALL[columns].as_str()
        )))
        .unwrap_or_else(|| panic!("the tile past the first row is drawn"));
    assert!(next.top() > tops[0], "the next tile starts a row");
    // The gallery the query leaves alone draws the same line inside a group:
    // the ten Alien Instruments are six tiles and then four.
    let (_, cx) = harness(cx, items("alien"), "alien", 0);
    let alien: Vec<Ambient> = Ambient::ALL
        .iter()
        .copied()
        .filter(|style| section(*style) == Section::Alien)
        .collect();
    let rows: Vec<Pixels> = alien
        .iter()
        .map(|style| {
            cx.debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}",
                style.as_str()
            )))
            .unwrap_or_else(|| panic!("{style:?} is a tile"))
            .top()
        })
        .collect();
    let breaks = rows.windows(2).filter(|pair| pair[0] != pair[1]).count();
    assert_eq!(breaks, 1, "one line breaks the ten: {rows:?}");
    assert_eq!(
        rows.iter().filter(|top| **top == rows[0]).count(),
        columns,
        "the first line holds a row of tiles: {rows:?}"
    );
}

/// The line above the gallery counts what the query left of the fifty-six
/// there are, or names the fifty-six while it is empty.
#[test]
fn the_count_names_what_the_query_left() {
    let counted_for = |query: &str| {
        counted(&Values {
            current: Ambient::Off,
            colours: AmbientColours::default(),
            ornaments: AmbientOrnaments::default(),
            items: &items(query),
            query,
            selected: 0,
            tile_width: tile_width(960.),
            gallery_height: gallery_height(900.),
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
            total = Ambient::ALL.len()
        )
    );
    assert_eq!(
        no_match(&Values {
            current: Ambient::Off,
            colours: AmbientColours::default(),
            ornaments: AmbientOrnaments::default(),
            items: &items("hlarg"),
            query: "hlarg",
            selected: 0,
            tile_width: tile_width(960.),
            gallery_height: gallery_height(900.),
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
            cx.debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}",
                style.as_str()
            )))
            .is_some(),
            "{style:?} is a tile"
        );
        let thumb = cx
            .debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}-thumb",
                style.as_str()
            )))
            .unwrap_or_else(|| panic!("{style:?} has no preview"));
        assert!(
            (thumb.size.height * 2. - thumb.size.width).abs() <= px(1.),
            "{style:?} draws its preview off a 2:1 box: {thumb:?}"
        );
    }
    click(cx, "settings-ambient-tile-lock");
    assert!(
        matches!(reported(&reports), Some(Report::Pick(Ambient::Lock))),
        "{:?}",
        reports.borrow()
    );
}

/// A light window draws the same gallery and the same previews, and the inks a
/// preview is painted in are the ones that window's theme carries: nothing in
/// the picker is a fixed colour.
#[gpui::test]
fn a_light_window_draws_the_same_gallery(cx: &mut TestAppContext) {
    // The mockup's light tokens on a theme that needs nothing installed.
    let light = Theme {
        active: 0xe4e1d8,
        background: 0xf7f6f2,
        foreground: 0x23211d,
        muted: 0x8a847a,
        surface: 0xffffff,
        ..Theme::default()
    };
    assert_ne!(
        Ink::of(&light),
        Ink::of(&Theme::default()),
        "a light theme inks a preview differently"
    );
    let (_, cx) = harness_in(cx, items(""), "", 0, light);
    assert!(cx.debug_bounds("settings-ambient-picker").is_some());
    for style in [Ambient::Off, Ambient::Strata, Ambient::Wayfinder] {
        assert!(
            cx.debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}-thumb",
                style.as_str()
            )))
            .is_some(),
            "{style:?} draws its preview in the light theme"
        );
    }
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

/// The main window opens the same gallery as a popover at its own width: the
/// body the Settings panel draws, in a box narrow enough for the tiles to wrap
/// at the columns its keys step, and a tile still picks the style it names.
#[gpui::test]
fn the_popover_draws_the_gallery_at_its_own_width(cx: &mut TestAppContext) {
    let columns = popover_columns(POPOVER_WIDTH);
    assert_eq!(columns, 3, "the popover wraps at three tiles a row");
    let (reports, cx) = popover_harness(cx);
    let panel = cx
        .debug_bounds("sidebar-ambient-popover")
        .expect("the popover draws");
    assert_eq!(panel.size.width, px(POPOVER_WIDTH));
    assert!(
        cx.debug_bounds("settings-ambient-search").is_some(),
        "the popover keeps the field that filters it"
    );
    // Every tile is the width the panel's grid shares out, and the first row
    // holds the columns the keys step.
    let tile = cx
        .debug_bounds("settings-ambient-tile-vigil")
        .expect("every style is a tile");
    assert_eq!(tile.size.width, px(popover_tile_width(POPOVER_WIDTH)));
    let alien: Vec<Ambient> = Ambient::ALL
        .iter()
        .copied()
        .filter(|style| section(*style) == Section::Alien)
        .collect();
    let tops: Vec<Pixels> = alien
        .iter()
        .map(|style| {
            cx.debug_bounds(selector(format_args!(
                "settings-ambient-tile-{}",
                style.as_str()
            )))
            .unwrap_or_else(|| panic!("{style:?} is a tile"))
            .top()
        })
        .collect();
    assert_eq!(
        tops.iter().filter(|top| **top == tops[0]).count(),
        columns,
        "the popover's first row holds the columns its keys step: {tops:?}"
    );
    // The tile the gallery opens on is in view, and a click on it still picks
    // the style it names.
    click(cx, "settings-ambient-tile-off");
    assert!(
        matches!(reported(&reports), Some(Report::Pick(Ambient::Off))),
        "{:?}",
        reports.borrow()
    );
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

/// A preview is painted in the inks the config asks for: the study's own duotone
/// in the variant for the side the window's panel is on, or the window's own two
/// inks while the setting asks for them, which is what the layer behind the
/// sidebar's rows draws too.
#[test]
fn a_preview_takes_the_inks_the_setting_asks_for() {
    let dark_theme = Theme::default();
    let light_theme = Theme {
        active: 0xe4e1d8,
        background: 0xf7f6f2,
        foreground: 0x23211d,
        muted: 0x8a847a,
        surface: 0xffffff,
        ..Theme::default()
    };
    for (theme, primary, muted) in [
        (&dark_theme, 0xff795c, 0xffde8d),
        (&light_theme, 0xa02e11, 0x705200),
    ] {
        let look = SettingsLook::new(theme, BASE_UI_SIZE);
        let own = preview_ink(look, Ambient::Strata, AmbientColours::Own);
        assert_eq!(own.accent, primary, "Strata's own primary");
        assert_eq!(own.star, muted, "Strata's own muted");
        assert_eq!(
            preview_ink(look, Ambient::Strata, AmbientColours::Theme),
            Ink::of(theme),
            "the theme's inks are the default"
        );
        // A style with no study keeps the window's own inks either way.
        for style in [Ambient::Off, Ambient::Beacon] {
            assert_eq!(
                preview_ink(look, style, AmbientColours::Own),
                Ink::of(theme)
            );
        }
    }
}

/// The last frame's accessibility tree, drawn with accessibility on.
fn drawn_tree(cx: &mut VisualTestContext) -> serde_json::Value {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let json = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was activated, so the tree exists"));
    serde_json::from_str(&json).unwrap_or_else(|_| panic!("the tree is JSON"))
}

/// The node of `tree` that holds the keyboard, as the tile a screen reader
/// hears as focused names it.
fn node<'a>(tree: &'a serde_json::Value, id: &str) -> &'a serde_json::Value {
    tree["nodes"]
        .get(id)
        .unwrap_or_else(|| panic!("{id} names a node in the tree"))
}

/// The keys move a cursor whose tile nothing announced, so a reader heard the
/// arrows in silence (reported against #1218 and #1219). The gallery is the
/// container the cursor lives in, and the window hands it the keyboard when its
/// keys step out of the field: that is what lets the tile they are on name
/// itself the list's active descendant, which is the node assistive technology
/// announces.
#[gpui::test]
fn the_gallery_names_the_cursor_for_assistive_technology(cx: &mut TestAppContext) {
    let cursor = Ambient::Wayfinder;
    let reports = Reports::default();
    let recorded = reports.clone();
    let (view, cx) = cx.add_window_view(move |_, cx| Harness {
        reports: recorded,
        current: cursor,
        items: items(""),
        query: String::new(),
        selected: placed(cursor),
        theme: Theme::default(),
        popover: false,
        gallery: cx.focus_handle(),
    });
    cx.simulate_resize(size(px(960.), px(900.)));
    cx.simulate_accessibility_activation();
    draw(cx);
    // The window hands the gallery the keyboard the first time its keys step.
    let gallery = view.read_with(cx, |harness, _| harness.gallery.clone());
    cx.update(|window, cx| window.focus(&gallery, cx));
    let tree = drawn_tree(cx);

    let dialog = tree["nodes"]
        .as_object()
        .unwrap_or_else(|| panic!("the tree holds nodes"))
        .values()
        .find(|node| node["aria"]["role"] == "Dialog")
        .unwrap_or_else(|| panic!("the panel is announced as a dialog"));
    assert_eq!(
        dialog["aria"]["label"], "Ambient scene",
        "the dialog names what it chooses"
    );

    let list = tree["gpui_focus"]
        .as_str()
        .map(|id| node(&tree, id))
        .unwrap_or_else(|| panic!("the gallery holds the keyboard"));
    assert_eq!(
        list["aria"]["role"], "ListBox",
        "the gallery the cursor lives in is the focused container"
    );
    assert!(
        list["aria"]["label"].is_string(),
        "the gallery names what it lists"
    );

    let active = tree["active_descendant_focus"]
        .as_str()
        .map(|id| node(&tree, id))
        .unwrap_or_else(|| panic!("the keys' cursor is announced"));
    assert_eq!(
        active["aria"]["role"], "ListBoxOption",
        "the cursor is one of the list's options"
    );
    assert_eq!(
        active["aria"]["label"],
        message(cursor.message(), &[]),
        "the cursor names its style"
    );
    assert_eq!(
        active["aria"]["selected"], true,
        "the cursor reads as the chosen style"
    );
}
