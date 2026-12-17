//! The Notifications page drawn on its own: each control reports what it asks
//! the window to save, every row the catalog names is where search looks for
//! it, an override dropdown leads with Herdr's value, the delay offers its
//! reset only while this app overrides it, the sound previews only with a
//! window to play in, and every id the page names is a message.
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
    /// The dropdown the page's own reports would leave open.
    open: Option<Dropdown>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let values = Values {
            open: self.open.as_ref(),
            ..self.values
        };
        let reports = self.reports.clone();
        let view = cx.entity().downgrade();
        div().size_full().child(notifications(
            look,
            values,
            |_| None,
            move |report, window, cx| {
                reports.borrow_mut().push(report.clone());
                // The window's own answer to the three the dropdown asks for.
                let next = match &report {
                    Report::Dropdown(DropdownReport::Open(field, options, selected)) => Some(Some(
                        Dropdown::open(*field, options.clone(), *selected, window, cx),
                    )),
                    Report::Dropdown(..) => Some(None),
                    _ => None,
                };
                let Some(next) = next else {
                    return;
                };
                let _ = view.update(cx, |this, cx| {
                    this.open = next;
                    cx.notify();
                });
            },
        ))
    }
}

/// The page's values with Herdr's file read, nothing overridden, and a main
/// window to play a sound in.
fn values() -> Values<'static> {
    Values {
        delay: 1.,
        delay_overridden: false,
        finished: true,
        gate: None,
        herdr: Herdr {
            delivery: Some(ToastDelivery::Herdr),
            position: TOAST_POSITIONS[0].0,
            sound: true,
        },
        open: None,
        overrides: NotificationSettings::default(),
        ready: true,
        source_alive: true,
        volume: 50.,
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
        open: None,
    });
    cx.simulate_resize(size(px(960.), px(1200.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (reports, cx)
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

/// A click on a selector built from a table, which gpui can only look up by a
/// `'static` name.
fn click_named(cx: &mut VisualTestContext, selector: String) {
    click(cx, Box::leak(selector.into_boxed_str()));
}

/// The last report, taken off the list.
fn reported(reports: &Rc<RefCell<Vec<Report>>>) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// Every row the page draws is one the catalog names, so search finds it.
#[gpui::test]
fn every_row_the_page_draws_is_a_catalogued_row(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, values());
    for entry in [
        &catalog::NOTIF_DELIVERY,
        &catalog::NOTIF_FINISHED,
        &catalog::NOTIF_SHOW,
        &catalog::NOTIF_DELAY,
        &catalog::NOTIF_POSITION,
        &catalog::NOTIF_SOUND,
        &catalog::NOTIF_VOLUME,
    ] {
        assert!(cx.debug_bounds(entry.id).is_some(), "{}", entry.id);
    }
}

/// Each delivery reports the one it picks, and the one in force reports
/// nothing.
#[gpui::test]
fn each_delivery_reports_the_one_it_picks(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    for (index, (delivery, _)) in DELIVERIES.iter().enumerate() {
        click_named(cx, format!("notif-delivery-control-{index}"));
        let made = reported(&reports);
        if Some(*delivery) == values().herdr.delivery {
            assert!(made.is_none(), "{delivery:?} saved the delivery in force");
        } else {
            assert!(
                matches!(made, Some(Report::Delivery(picked)) if picked == *delivery),
                "{delivery:?} reported {made:?}"
            );
        }
    }
}

/// The finished-notice switch reports the preference flipping it saves.
#[gpui::test]
fn the_finished_switch_reports_its_flip(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "notif-finished-toggle");
    let made = reported(&reports);
    assert!(
        matches!(
            made,
            Some(Report::Preference(Preference::NotificationFinished(false)))
        ),
        "{made:?}"
    );
}

/// The position row leads with Herdr's value, then the four positions, and
/// reports the entry picked for the window to read.
#[gpui::test]
fn the_position_row_leads_with_herdrs_value(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "notif-position-control");
    let Some(Report::Dropdown(DropdownReport::Open(field, options, selected))) = reported(&reports)
    else {
        panic!("the dropdown did not open");
    };
    assert_eq!(field, DropdownField::ToastPosition);
    assert_eq!(selected, 0, "Herdr's value is in force");
    assert_eq!(options.len(), 1 + TOAST_POSITIONS.len());
    assert!(
        options[0].starts_with("Use Herdr setting"),
        "{}",
        options[0]
    );
    assert_eq!(options[1], message(TOAST_POSITIONS[0].1, &[]));
    click(cx, "notif-position-control-option-2");
    let made = reported(&reports);
    assert!(matches!(
        made,
        Some(Report::Dropdown(DropdownReport::Pick(
            DropdownField::ToastPosition,
            2
        )))
    ));
}

/// The delay steps from the value it shows, and clicking its text asks the
/// window to open its field there.
#[gpui::test]
fn the_delay_steps_from_the_value_it_shows(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "notif-delay-control-plus");
    let made = reported(&reports);
    assert!(
        matches!(
            made,
            Some(Report::Number(
                NumberField::ToastDelay,
                NumberChange::Commit(2.)
            ))
        ),
        "{made:?}"
    );
    let field = cx.debug_bounds("notif-delay-control-field").unwrap();
    cx.simulate_click(
        point(field.left() + px(10.), field.center().y),
        Default::default(),
    );
    cx.run_until_parked();
    let made = reported(&reports);
    assert!(
        matches!(made, Some(Report::TypeNumber(NumberField::ToastDelay, 1.))),
        "{made:?}"
    );
}

/// The reset is drawn only while this app's own file overrides Herdr's delay,
/// and reports the override's removal.
#[gpui::test]
fn the_delay_reset_drops_this_apps_override(cx: &mut TestAppContext) {
    let (reports, cx) = harness(
        cx,
        Values {
            delay_overridden: true,
            ..values()
        },
    );
    click(cx, "notif-delay-reset");
    let made = reported(&reports);
    assert!(
        matches!(
            made,
            Some(Report::Preference(Preference::NotificationDelay(None)))
        ),
        "{made:?}"
    );
}

/// Without an override there is nothing to reset.
#[gpui::test]
fn no_reset_is_drawn_without_an_override(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, values());
    assert!(cx.debug_bounds("notif-delay-reset").is_none());
}

/// The volume field shows the value it is handed, and clicking its text asks
/// the window to open its field there.
#[gpui::test]
fn the_volume_shows_the_value_it_is_handed(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    let field = cx.debug_bounds("notif-volume-control-field").unwrap();
    cx.simulate_click(
        point(field.left() + px(10.), field.center().y),
        Default::default(),
    );
    cx.run_until_parked();
    let made = reported(&reports);
    assert!(
        matches!(
            made,
            Some(Report::TypeNumber(NumberField::SoundVolume, 50.))
        ),
        "{made:?}"
    );
}

/// The sound row previews and saves Herdr's own switch while a window can play
/// it.
#[gpui::test]
fn the_sound_row_previews_and_saves_herdrs_switch(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "notif-sound-test");
    let made = reported(&reports);
    assert!(matches!(made, Some(Report::PreviewSound)), "{made:?}");
    click(cx, "notif-sound-toggle");
    let made = reported(&reports);
    assert!(
        matches!(made, Some(Report::Shared(SharedEdit::Sound(false)))),
        "{made:?}"
    );
}

/// A preview needs a main window, so the button asks for nothing without one.
#[gpui::test]
fn the_sound_preview_needs_a_window(cx: &mut TestAppContext) {
    let (reports, cx) = harness(
        cx,
        Values {
            source_alive: false,
            ..values()
        },
    );
    click(cx, "notif-sound-test");
    assert!(reported(&reports).is_none(), "{:?}", reported(&reports));
}

/// The rows that write Herdr's file say why they are disabled.
#[gpui::test]
fn a_row_herdr_owns_says_why_it_is_disabled(cx: &mut TestAppContext) {
    let (_, cx) = harness(
        cx,
        Values {
            gate: Some("read-only"),
            ready: false,
            ..values()
        },
    );
    for id in ["notif-delivery-reason", "notif-sound-reason"] {
        assert!(cx.debug_bounds(id).is_some(), "{id}");
    }
}

/// Every id the page names is a message in English, so none can go missing
/// from a language, and the delivery and position chips are the settings
/// crate's own tables.
#[test]
fn every_id_the_page_names_is_a_message() {
    let none: &[&str] = &[];
    let ids = MESSAGE_IDS
        .iter()
        .copied()
        .chain(DELIVERIES.iter().map(|(_, id)| *id))
        .chain(TOAST_POSITIONS.iter().map(|(_, id)| *id));
    for id in ids {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
    // The entry that follows Herdr names the value Herdr has.
    assert_eq!(
        spaceport_i18n::takes("settings-use-herdr"),
        Some(&["value"] as &[&str])
    );
}
