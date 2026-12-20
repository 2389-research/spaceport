//! The page drawn on its own: every row search scrolls to is there, the
//! preview shows both sizes or its labelled sample, each control reports what
//! it previewed, and every id the page names is a message.
#![allow(clippy::unwrap_used)]
use super::super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use spaceport_settings::section::Section;
use std::{cell::RefCell, rc::Rc};

/// A page that records every report its controls make.
struct Harness {
    reports: Rc<RefCell<Vec<Report>>>,
    /// The values the file holds; the previewed ones start from them.
    committed: SessionIdentity,
    failed: bool,
    identity: SessionIdentity,
    /// Whether the window has a pane to paint the preview over.
    pane: bool,
    /// Whether the window is typing a custom tint hex.
    typing: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let reports = self.reports.clone();
        let pane = self.pane;
        let typing = self.typing;
        div().size_full().child(session_identity(
            look,
            Values {
                committed: self.committed,
                failed: self.failed,
                identity: self.identity,
            },
            move |_| {
                pane.then(|| Preview {
                    expanded: marked("preview-expanded"),
                    tab: marked("preview-tab"),
                })
            },
            move || typing.then(|| (marked("tint-field"), false)),
            move |report, _, _| reports.borrow_mut().push(report),
        ))
    }
}

/// An element a test can find by name.
fn marked(name: &'static str) -> AnyElement {
    div()
        .size(px(80.))
        .debug_selector(move || name.into())
        .into_any_element()
}

/// A page showing `identity`, with `failed` offering a retry, and no pane or a
/// pane to preview over.
fn harness(
    cx: &mut TestAppContext,
    identity: SessionIdentity,
    failed: bool,
    pane: bool,
) -> (Rc<RefCell<Vec<Report>>>, &mut VisualTestContext) {
    let reports = Rc::new(RefCell::new(Vec::new()));
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        committed: identity,
        failed,
        identity,
        pane,
        typing: false,
    });
    cx.simulate_resize(size(px(960.), px(900.)));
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

/// The last report, taken off the list.
fn reported(reports: &Rc<RefCell<Vec<Report>>>) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// Every row the page draws is a catalog entry, so search can scroll to it and
/// the page's text is the text search matches.
#[gpui::test]
fn the_page_draws_every_row_it_declares(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, SessionIdentity::default(), false, true);
    for entry in [
        &catalog::IDENTITY_ENABLED,
        &catalog::IDENTITY_TREATMENT,
        &catalog::IDENTITY_STARTING_SIZE,
        &catalog::IDENTITY_COLOR,
        &catalog::IDENTITY_TINT,
        &catalog::IDENTITY_MOTION,
    ] {
        assert!(cx.debug_bounds(entry.id).is_some(), "{}", entry.id);
        assert_eq!(entry.section, Section::SessionIdentity, "{}", entry.id);
    }
}

/// A window with a pane paints both sizes, and the page draws no sample of its
/// own under them.
#[gpui::test]
fn a_pane_draws_both_sizes_and_no_sample(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, SessionIdentity::default(), false, true);
    let expanded = cx.debug_bounds("preview-expanded").unwrap();
    let tab = cx.debug_bounds("preview-tab").unwrap();
    assert!(expanded.right() < tab.left(), "the sizes sit side by side");
    assert!(
        cx.debug_bounds("identity-preview-sample").is_none(),
        "a painted preview needs no sample"
    );
}

/// With no pane to paint over, the page draws its own labelled samples, so the
/// controls still show what they change.
#[gpui::test]
fn no_pane_draws_labelled_samples(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx, SessionIdentity::default(), false, false);
    assert!(cx.debug_bounds("identity-preview-sample").is_some());
    assert!(cx.debug_bounds("preview-expanded").is_none());
}

/// Turning the switch on is a preview, and the values it draws are the ones
/// the preview paints.
#[gpui::test]
fn the_switch_reports_the_flip_as_a_preview(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, SessionIdentity::default(), false, true);
    click(cx, "identity-enabled-toggle");
    assert_eq!(
        reported(&reports),
        Some(Report::Preview(SessionIdentityChange::Show(true)))
    );
}

/// A step control previews the neighbouring treatment, and nothing else.
#[gpui::test]
fn the_treatment_steps_preview_their_neighbours(cx: &mut TestAppContext) {
    let identity = SessionIdentity {
        treatment: Treatment::new(2).unwrap(),
        ..SessionIdentity::default()
    };
    let (reports, cx) = harness(cx, identity, false, true);
    click(cx, "identity-treatment-previous");
    assert_eq!(
        reported(&reports),
        Some(Report::Preview(SessionIdentityChange::Treatment(
            Treatment::new(1).unwrap()
        )))
    );
    click(cx, "identity-treatment-next");
    assert_eq!(
        reported(&reports),
        Some(Report::Preview(SessionIdentityChange::Treatment(
            Treatment::new(3).unwrap()
        )))
    );
}

/// Each choice row previews the value its segment names.
#[gpui::test]
fn a_segment_reports_the_value_it_names(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, SessionIdentity::default(), false, true);
    click(cx, "identity-starting-size-1");
    assert_eq!(
        reported(&reports),
        Some(Report::Preview(SessionIdentityChange::StartingSize(
            StartingSize::Tab
        )))
    );
    click(cx, "identity-color-1");
    assert_eq!(
        reported(&reports),
        Some(Report::Preview(SessionIdentityChange::ColorMode(
            ColorMode::Monochrome
        )))
    );
    click(cx, "identity-motion-1");
    assert_eq!(
        reported(&reports),
        Some(Report::Preview(SessionIdentityChange::Motion(
            Motion::Still
        )))
    );
    click(cx, "identity-tint-1");
    assert_eq!(
        reported(&reports),
        Some(Report::Preview(SessionIdentityChange::Tint(Tint::Custom(
            CUSTOM_TINT
        ))))
    );
}

/// The Keep changes control confirms the preview, and a refused write replaces
/// it with the retry.
#[gpui::test]
fn the_last_row_confirms_or_retries(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, SessionIdentity::default(), false, true);
    click(cx, "identity-confirm");
    assert_eq!(reported(&reports), Some(Report::Confirm));
    assert!(cx.debug_bounds("identity-retry").is_none());

    let (reports, cx) = harness(cx, SessionIdentity::default(), true, true);
    assert!(cx.debug_bounds("identity-confirm").is_none());
    click(cx, "identity-retry");
    assert_eq!(reported(&reports), Some(Report::Retry));
}

/// A custom tint shows the colour the file stores, and the theme's accent
/// shows none of its own.
#[gpui::test]
fn a_custom_tint_shows_its_colour(cx: &mut TestAppContext) {
    let identity = SessionIdentity {
        tint: Tint::Custom(0x00_8353),
        ..SessionIdentity::default()
    };
    let (_, cx) = harness(cx, identity, false, true);
    assert!(cx.debug_bounds("identity-tint-swatch").is_some());
    assert!(cx.debug_bounds("identity-tint-hex").is_some());

    let (_, cx) = harness(cx, SessionIdentity::default(), false, true);
    assert!(cx.debug_bounds("identity-tint-swatch").is_none());
}

/// Clicking the hex text asks the window to open its field for a custom tint.
#[gpui::test]
fn clicking_the_custom_tint_hex_asks_to_type_it(cx: &mut TestAppContext) {
    let identity = SessionIdentity {
        tint: Tint::Custom(0x00_8353),
        ..SessionIdentity::default()
    };
    let (reports, cx) = harness(cx, identity, false, true);
    click(cx, "identity-tint-hex");
    assert_eq!(reported(&reports), Some(Report::TypeTint));
}

/// A tint being typed into draws the window's own field in place of the hex
/// text it holds.
#[gpui::test]
fn a_tint_being_typed_into_shows_the_windows_field(cx: &mut TestAppContext) {
    let identity = SessionIdentity {
        tint: Tint::Custom(0x00_8353),
        ..SessionIdentity::default()
    };
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: Rc::new(RefCell::new(Vec::new())),
        committed: identity,
        failed: false,
        identity,
        pane: true,
        typing: true,
    });
    cx.simulate_resize(size(px(960.), px(900.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("identity-tint-hex").is_some());
    assert!(cx.debug_bounds("tint-field").is_some());
}

/// Stepping wraps at both ends of the 1–75 range, so an arrow never leaves the
/// treatments the file can hold.
#[test]
fn stepping_wraps_at_the_ends_of_the_range() {
    assert_eq!(stepped(Treatment::new(1).unwrap(), -1).id(), Treatment::MAX);
    assert_eq!(stepped(Treatment::new(Treatment::MAX).unwrap(), 1).id(), 1);
    assert_eq!(stepped(Treatment::new(40).unwrap(), 1).id(), 41);
    assert_eq!(stepped(Treatment::new(40).unwrap(), -1).id(), 39);
}

/// Every id the page names is a message in English, so none can go missing
/// from a language.
#[test]
fn every_id_the_page_names_is_a_message() {
    let none: &[&str] = &[];
    for id in MESSAGE_IDS {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
    for entry in [
        &catalog::IDENTITY_ENABLED,
        &catalog::IDENTITY_TREATMENT,
        &catalog::IDENTITY_STARTING_SIZE,
        &catalog::IDENTITY_COLOR,
        &catalog::IDENTITY_TINT,
        &catalog::IDENTITY_MOTION,
    ] {
        for id in [entry.title, entry.description] {
            assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
        }
    }
    for id in [
        Section::SessionIdentity.message(),
        Section::SessionIdentity.lead().unwrap(),
    ] {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
}
