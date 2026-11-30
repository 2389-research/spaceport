//! The Window page drawn on its own: the four padded sides step from the value
//! they show, the value a field draws is what its edit opens, and the window's
//! own backdrop sits between the page's two sections.
#![allow(clippy::unwrap_used)]
use super::*;
use core::prelude::v1::test;
use spaceport_settings::Sides;
use std::{cell::RefCell, rc::Rc};

/// A change the page reported, and the field it came from.
type Change = (NumberField, NumberChange);
/// A value the page asked the window to open, and the field it belongs to.
type Edit = (NumberField, f32);

/// What the page reported, as the window would hear it.
#[derive(Clone, Default)]
struct Reports {
    changes: Rc<RefCell<Vec<Change>>>,
    edits: Rc<RefCell<Vec<Edit>>>,
}

impl Reports {
    /// The last change reported, taken off the list.
    fn change(&self) -> Option<Change> {
        self.changes.borrow_mut().pop()
    }

    /// Every value an edit asked the window to open.
    fn edits(&self) -> Vec<Edit> {
        self.edits.borrow().clone()
    }
}

struct Harness {
    reports: Reports,
    padding: Padding,
    preview: Option<NumberPreview>,
    /// The field whose value the window is typing into, if any.
    editing: Option<NumberField>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let reports = self.reports.clone();
        let editing = self.editing;
        div().size_full().p(px(20.)).child(window(
            &theme,
            div()
                .debug_selector(|| "backdrop".into())
                .h(px(40.))
                .into_any_element(),
            self.padding,
            self.preview,
            move |field| {
                (editing == Some(field)).then(|| Editing {
                    input: div().child("8").into_any_element(),
                    invalid: false,
                })
            },
            {
                let reports = reports.clone();
                move |field, change, _, _| reports.changes.borrow_mut().push((field, change))
            },
            move |field, value, _, _| reports.edits.borrow_mut().push((field, value)),
        ))
    }
}

/// The page with `padding` saved, `preview` dragged, and `editing` typed into.
fn harness(
    cx: &mut TestAppContext,
    padding: Padding,
    preview: Option<NumberPreview>,
    editing: Option<NumberField>,
) -> (Reports, &mut VisualTestContext) {
    let reports = Reports::default();
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        padding,
        preview,
        editing,
    });
    cx.run_until_parked();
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

fn sides(start: f32, end: f32) -> Sides {
    Sides::new(start, end).unwrap()
}

fn padding() -> Padding {
    Padding {
        x: sides(8., 2.),
        y: sides(3., 5.),
    }
}

/// The two sections, the backdrop between them and each side's row are the ones
/// search scrolls to; every side steps from the value it shows, which is the
/// preview while one is dragged.
#[gpui::test]
fn each_side_steps_from_the_value_it_shows(cx: &mut TestAppContext) {
    let preview = NumberPreview {
        field: NumberField::TerminalPadding(Axis::X, Side::Start),
        value: 20.,
    };
    let (reports, cx) = harness(cx, padding(), Some(preview), None);
    for selector in [
        "settings-window-section",
        "backdrop",
        "settings-terminal-padding",
        "terminal-padding-left",
        "terminal-padding-right",
        "terminal-padding-top",
        "terminal-padding-bottom",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    for (selector, field, value) in [
        (
            "terminal-padding-left-plus",
            NumberField::TerminalPadding(Axis::X, Side::Start),
            21.,
        ),
        (
            "terminal-padding-right-minus",
            NumberField::TerminalPadding(Axis::X, Side::End),
            1.,
        ),
        (
            "terminal-padding-top-plus",
            NumberField::TerminalPadding(Axis::Y, Side::Start),
            4.,
        ),
        (
            "terminal-padding-bottom-minus",
            NumberField::TerminalPadding(Axis::Y, Side::End),
            4.,
        ),
    ] {
        click(cx, selector);
        assert_eq!(
            reports.change(),
            Some((field, NumberChange::Commit(value))),
            "{selector}"
        );
    }
}

/// What a field draws is what its edit opens, so the text field starts from the
/// number on screen rather than from the file's.
#[gpui::test]
fn the_value_a_field_draws_is_the_one_its_edit_opens(cx: &mut TestAppContext) {
    let preview = NumberPreview {
        field: NumberField::TerminalPadding(Axis::Y, Side::End),
        value: 12.,
    };
    let (reports, cx) = harness(cx, padding(), Some(preview), None);
    // The value is the first thing in the field's frame, ahead of its unit.
    let field = cx.debug_bounds("terminal-padding-bottom-field").unwrap();
    cx.simulate_click(
        point(field.left() + px(10.), field.center().y),
        Default::default(),
    );
    cx.run_until_parked();
    assert_eq!(
        reports.edits(),
        vec![(NumberField::TerminalPadding(Axis::Y, Side::End), 12.)]
    );
}

/// A field the window is typing into draws that text in its value's place, and
/// opening it again is the window's business, not the page's.
#[gpui::test]
fn a_typed_field_draws_the_text_it_is_typed_into(cx: &mut TestAppContext) {
    let typed = NumberField::TerminalPadding(Axis::X, Side::Start);
    let (reports, cx) = harness(cx, padding(), None, Some(typed));
    let field = cx.debug_bounds("terminal-padding-left-field").unwrap();
    cx.simulate_click(
        point(field.left() + px(10.), field.center().y),
        Default::default(),
    );
    cx.run_until_parked();
    assert!(reports.edits().is_empty(), "the typed text owns the click");
    // The side still steps from the value it showed.
    click(cx, "terminal-padding-left-plus");
    assert_eq!(reports.change(), Some((typed, NumberChange::Commit(9.))));
}

/// Each side is drawn once, so search finds one row per side.
#[test]
fn each_side_is_drawn_once() {
    let ids: Vec<&str> = PADDING_SIDES
        .iter()
        .map(|&(axis, side)| NumberField::TerminalPadding(axis, side).selector())
        .collect();
    let mut unique = ids.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), ids.len(), "{ids:?}");
}

/// Every id the page names is a message in English, so none can go missing
/// from a language: its two sections' own, and each side's catalogued row.
#[test]
fn every_id_the_page_names_is_a_message() {
    let none: &[&str] = &[];
    for id in MESSAGE_IDS {
        assert_eq!(spaceport_i18n::takes(id), Some(none), "{id}");
    }
    for (axis, side) in PADDING_SIDES {
        let (entry, control) = padding_ids(axis, side);
        assert_eq!(
            spaceport_i18n::takes(entry.title),
            Some(none),
            "{}",
            entry.title
        );
        assert_eq!(NumberField::TerminalPadding(axis, side).selector(), control);
    }
}
