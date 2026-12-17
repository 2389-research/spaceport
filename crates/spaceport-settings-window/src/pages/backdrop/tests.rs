//! The backdrop drawn on its own: a tile reports the mode it switches to, the
//! ruler reports the value a drag holds and the one a release writes, the
//! picture's links and the material switch report what they ask for, and every
//! id the page names is a message.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::RefCell, rc::Rc};

/// A config as the window has one saved.
fn config(opacity: f32, image: Option<&str>) -> Backdrop {
    Backdrop {
        opacity,
        blur: false,
        image: image.map(Into::into),
        ..Backdrop::default()
    }
}

/// A page that keeps the state the window keeps, and records every report its
/// controls make.
struct Harness {
    backdrop: Backdrop,
    /// The opacity under the pointer while the button is down, as the window
    /// keeps it.
    held: Option<f32>,
    /// Whether this system has more than one blur to pick.
    offers_materials: bool,
    reports: Rc<RefCell<Vec<Report>>>,
    /// The opacity being written.
    showing: Option<f32>,
    /// The UI font size the window is configured with.
    ui_size: f32,
}

impl Harness {
    /// The values one render draws; the picture's name is the file's own.
    fn values(&self, theme: &Theme) -> Values<'_> {
        Values {
            accent: rgb(theme.primary()),
            backdrop: &self.backdrop,
            held: self.held,
            offers_materials: self.offers_materials,
            picture: self
                .backdrop
                .image
                .as_deref()
                .and_then(|image| image.file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            showing: self.showing,
        }
    }
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, self.ui_size);
        let values = self.values(&theme);
        let reports = self.reports.clone();
        let view = cx.entity().downgrade();
        div()
            .size_full()
            .p(px(20.))
            .child(backdrop(look, values, move |report, _, cx| {
                reports.borrow_mut().push(report.clone());
                // The window answers a held value by keeping and showing it, and
                // a release by dropping it for the save's own value.
                let _ = view.update(cx, |harness, cx| {
                    match report {
                        Report::Hold(value) => harness.held = Some(value),
                        Report::Release => harness.held = None,
                        Report::Opacity(_) => harness.held = None,
                        Report::Blur(_)
                        | Report::Choose
                        | Report::Clear
                        | Report::Material(_)
                        | Report::Mode(_) => {}
                    }
                    cx.notify();
                });
            }))
    }
}

/// The page drawing `backdrop`, and every report it makes.
fn harness(
    cx: &mut TestAppContext,
    backdrop: Backdrop,
) -> (
    Entity<Harness>,
    Rc<RefCell<Vec<Report>>>,
    &mut VisualTestContext,
) {
    let reports = Rc::new(RefCell::new(Vec::new()));
    let recorded = reports.clone();
    let (view, cx) = cx.add_window_view(move |_, _| Harness {
        backdrop,
        held: None,
        offers_materials: false,
        reports: recorded,
        showing: None,
        ui_size: BASE_UI_SIZE,
    });
    cx.simulate_resize(size(px(960.), px(1200.)));
    (view, reports, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    cx.run_until_parked();
}

/// The knob's centre along the track.
fn knob_x(cx: &mut VisualTestContext) -> Pixels {
    cx.debug_bounds("settings-backdrop-knob")
        .unwrap_or_else(|| panic!("the ruler draws its knob"))
        .center()
        .x
}

/// The last report, taken off the list.
fn reported(reports: &Rc<RefCell<Vec<Report>>>) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// What a picture behind the window means, and that a picture under a solid
/// background is still the picture mode.
#[test]
fn the_mode_follows_the_config() {
    assert_eq!(Mode::of(&config(1., None)), Mode::Solid);
    assert_eq!(Mode::of(&config(0.7, None)), Mode::Translucent);
    assert_eq!(
        Mode::of(&config(0.7, Some("/pictures/sea.jpg"))),
        Mode::Picture
    );
    assert_eq!(Mode::of(&config(1., Some("/a.png"))), Mode::Picture);
}

/// The ruler's ends are its own: a value outside them pins to the end it is
/// past, and every whole percent round-trips.
#[test]
fn the_ruler_maps_whole_percents_from_ten_to_a_hundred() {
    assert_eq!(opacity_at(0.), 0.1);
    assert_eq!(opacity_at(1.), 1.);
    assert_eq!(opacity_at(0.5), 0.55);
    // 95% is one step from the end, not a guess between marks.
    assert_eq!(opacity_at(85. / 90.), 0.95);
    assert_eq!(opacity_at(-3.), 0.1);
    assert_eq!(opacity_at(7.), 1.);
    for percent in 10..=100 {
        let opacity = percent as f32 / 100.;
        assert_eq!(opacity_at(fraction(opacity)), opacity, "{percent}%");
    }
    // A value from the file outside the ruler pins to its end.
    assert_eq!(fraction(0.05), 0.);
    assert_eq!(fraction(1.5), 1.);
}

/// Every tile is a picture of its mode, the one in use reports nothing, and the
/// row search scrolls to is the catalog's.
#[gpui::test]
fn a_tile_reports_the_mode_it_switches_to(cx: &mut TestAppContext) {
    let (_view, reports, cx) = harness(cx, config(1., None));
    draw(cx);
    assert!(cx.debug_bounds(catalog::THEME_BACKDROP.id).is_some());
    for mode in MODES {
        click(cx, mode.selector());
        let made = reported(&reports);
        if mode == Mode::Solid {
            assert!(made.is_none(), "{mode:?} reported the mode in use");
        } else {
            assert_eq!(made, Some(Report::Mode(mode)), "{mode:?}");
        }
    }
}

/// Each mode shows all three tiles and only its own controls, and the tiles stay
/// in one row inside the card.
#[gpui::test]
fn each_mode_shows_only_its_own_controls(cx: &mut TestAppContext) {
    let (view, _reports, cx) = harness(cx, config(1., None));
    for (backdrop, ruler, blur, picture) in [
        (config(1., None), false, false, false),
        (config(0.8, None), true, true, false),
        (config(0.75, Some("/pictures/sea.jpg")), true, false, true),
    ] {
        view.update(cx, |harness, cx| {
            harness.backdrop = backdrop;
            cx.notify();
        });
        draw(cx);
        for mode in MODES {
            assert!(cx.debug_bounds(mode.selector()).is_some(), "{mode:?}");
        }
        assert_eq!(
            cx.debug_bounds("settings-backdrop-opacity").is_some(),
            ruler
        );
        assert_eq!(cx.debug_bounds("settings-backdrop-blur").is_some(), blur);
        assert_eq!(
            cx.debug_bounds("settings-backdrop-remove").is_some(),
            picture
        );
        let card = cx.debug_bounds("settings-backdrop").unwrap();
        let solid = cx.debug_bounds(Mode::Solid.selector()).unwrap();
        let last = cx.debug_bounds(Mode::Picture.selector()).unwrap();
        assert_eq!(solid.top(), last.top());
        assert!(last.right() <= card.right());
    }
}

/// A press lands where it is, a drag follows the pointer without writing
/// anything, and the release reports the value the pointer holds.
#[gpui::test]
fn a_drag_reports_the_value_held_and_the_one_released(cx: &mut TestAppContext) {
    let (view, reports, cx) = harness(cx, config(0.85, None));
    draw(cx);
    let track = cx.debug_bounds(TRACK_ID).unwrap();
    let at = |fraction: f32| point(track.left() + track.size.width * fraction, track.center().y);
    // 85% sits 75/90 along the track.
    assert!((knob_x(cx) - at(75. / 90.).x).abs() < px(1.));

    // A press lands at once, then the knob follows the pointer.
    cx.simulate_mouse_down(at(0.5), MouseButton::Left, Modifiers::default());
    draw(cx);
    assert_eq!(reported(&reports), Some(Report::Hold(0.55)));
    assert!(
        (knob_x(cx) - at(0.5).x).abs() < px(1.),
        "the held value shows"
    );
    cx.simulate_mouse_move(at(0.25), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(at(0.), MouseButton::Left, Modifiers::default());
    draw(cx);
    assert_eq!(reported(&reports), Some(Report::Hold(0.1)));
    assert!((knob_x(cx) - at(0.).x).abs() < px(1.));
    // The saved opacity is untouched while the button is down.
    assert_eq!(
        view.read_with(cx, |harness, _| harness.backdrop.opacity),
        0.85
    );

    // The release asks the window to write what it holds; the knob goes back
    // to the saved value once it is answered.
    cx.simulate_mouse_up(at(0.), MouseButton::Left, Modifiers::default());
    draw(cx);
    assert_eq!(reported(&reports), Some(Report::Release));
    assert!((knob_x(cx) - at(75. / 90.).x).abs() < px(1.));
    for mark in MARKS {
        assert!(
            cx.debug_bounds(mark_selector(mark)).is_some(),
            "mark {mark}"
        );
    }
}

/// A press answered and released with no frame between them still writes:
/// the release carries no value of its own, so it cannot be stale.
#[gpui::test]
fn a_press_released_within_one_frame_still_writes(cx: &mut TestAppContext) {
    let (view, reports, cx) = harness(cx, config(0.85, None));
    draw(cx);
    let track = cx.debug_bounds(TRACK_ID).unwrap();
    let at = |fraction: f32| point(track.left() + track.size.width * fraction, track.center().y);
    cx.simulate_mouse_down(at(0.5), MouseButton::Left, Modifiers::default());
    // No draw: the release cannot have read a capture of the press's value.
    cx.simulate_mouse_up(at(0.5), MouseButton::Left, Modifiers::default());
    draw(cx);
    assert_eq!(
        reports.borrow().as_slice(),
        &[Report::Hold(0.55), Report::Release],
        "the hold and the release, nothing else; the release is reported even without an intervening frame"
    );
    reports.borrow_mut().clear();
    view.update(cx, |harness, cx| {
        // The app answers Release from its own held value.
        assert_eq!(harness.held, None, "the window wrote what it held");
        let _ = cx;
    });
}

/// A mark jumps to the percent it names.
#[gpui::test]
fn a_mark_reports_the_percent_it_names(cx: &mut TestAppContext) {
    let (_view, reports, cx) = harness(cx, config(0.85, None));
    draw(cx);
    click(cx, mark_selector(50));
    assert_eq!(reported(&reports), Some(Report::Opacity(0.5)));
}

/// A write in flight shows its own value, and the saved one returns when it
/// ends, whether it succeeded or not.
#[gpui::test]
fn a_write_shows_its_value_only_while_it_runs(cx: &mut TestAppContext) {
    let (view, _reports, cx) = harness(cx, config(0.85, None));
    view.update(cx, |harness, cx| {
        harness.showing = Some(0.1);
        cx.notify();
    });
    draw(cx);
    let track = cx.debug_bounds(TRACK_ID).unwrap();
    assert!((knob_x(cx) - track.left()).abs() < px(1.));
    view.update(cx, |harness, cx| {
        harness.showing = None;
        cx.notify();
    });
    draw(cx);
    let saved = track.left() + track.size.width * (75. / 90.);
    assert!((knob_x(cx) - saved).abs() < px(1.));
    assert_eq!(
        view.read_with(cx, |harness, _| harness.backdrop.opacity),
        0.85
    );
}

/// The picture's links ask for a chooser and for the picture's removal, and the
/// row shows the file's own name beside them.
#[gpui::test]
fn the_picture_row_reports_the_picture_it_asks_for(cx: &mut TestAppContext) {
    let (_view, reports, cx) = harness(cx, config(0.75, Some("/pictures/sea.jpg")));
    draw(cx);
    click(cx, "settings-backdrop-change");
    assert_eq!(reported(&reports), Some(Report::Choose));
    click(cx, "settings-backdrop-remove");
    assert_eq!(reported(&reports), Some(Report::Clear));
}

/// The blur switch reports its flip, and the material's appears only where the
/// system has a second blur to pick.
#[gpui::test]
fn the_blur_and_material_switches_report_their_flip(cx: &mut TestAppContext) {
    let (view, reports, cx) = harness(cx, config(0.8, None));
    draw(cx);
    // One blur only: there is no material to pick.
    assert!(cx.debug_bounds("settings-backdrop-mica").is_none());
    // Blur is off, so the switch asks for it.
    click(cx, "settings-backdrop-blur");
    assert_eq!(reported(&reports), Some(Report::Blur(true)));

    view.update(cx, |harness, cx| {
        harness.backdrop.blur = true;
        harness.offers_materials = true;
        cx.notify();
    });
    draw(cx);
    // Acrylic is the default, so the switch asks for Mica.
    assert_eq!(
        view.read_with(cx, |harness, _| harness.backdrop.material),
        Material::Acrylic
    );
    click(cx, "settings-backdrop-mica");
    assert_eq!(reported(&reports), Some(Report::Material(Material::Mica)));
}

/// The Blur and Material switches word their labels at the page's own UI size,
/// so a window set larger draws them larger.
#[gpui::test]
fn the_switch_labels_follow_the_ui_size(cx: &mut TestAppContext) {
    let (view, _reports, cx) = harness(cx, config(0.8, None));
    view.update(cx, |harness, cx| {
        harness.backdrop.blur = true;
        harness.offers_materials = true;
        cx.notify();
    });
    draw(cx);
    let label = |cx: &mut VisualTestContext, selector: &'static str| {
        f32::from(
            cx.debug_bounds(selector)
                .unwrap_or_else(|| panic!("missing {selector}"))
                .size
                .height,
        )
    };
    let blur = label(cx, "settings-backdrop-blur-label");
    let mica = label(cx, "settings-backdrop-mica-label");
    assert!(blur > 0. && mica > 0., "both switches draw a label");

    view.update(cx, |harness, cx| {
        harness.ui_size = 20.;
        cx.notify();
    });
    draw(cx);
    for (selector, before) in [
        ("settings-backdrop-blur-label", blur),
        ("settings-backdrop-mica-label", mica),
    ] {
        let after = label(cx, selector);
        assert!(
            after > before * 1.5,
            "{selector} draws at {after} px, from {before} px"
        );
    }
}

/// The debug selector a mark is found by. `debug_bounds` takes a
/// `&'static str`, so the string is leaked on purpose: test-only, bounded
/// by the four marks a run names.
fn mark_selector(mark: i32) -> &'static str {
    Box::leak(format!("settings-backdrop-mark-{mark}").into_boxed_str())
}

/// Every id the page names is a message in English, so none can go missing from
/// a language, and the bubble takes the percent it shows.
#[test]
fn every_id_the_page_names_is_a_message() {
    let none: &[&str] = &[];
    for id in MESSAGE_IDS.iter().copied().filter(|id| *id != PERCENT) {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
    assert_eq!(
        spaceport_i18n::takes(PERCENT),
        Some(&["percent"] as &[&str])
    );
}
