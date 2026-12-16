#![allow(clippy::unwrap_used)]
//! What the shortcut editor draws: its heading, the field the app built, the
//! two lines under it, the refusal the last save earned, and the four buttons
//! that save a draft, unbind it, reset it and close the editor.

use super::render;
use super::{Action, Hosts, Words};
use gpui::prelude::*;
use gpui::{AnyElement, Rgba, TestAppContext, VisualTestContext, Window, div, rgb};
use spaceport_settings::Theme;
use std::cell::Cell;
use std::rc::Rc;

fn words() -> Words {
    Words {
        cancel: "Cancel".into(),
        hint: "Write a shortcut as GPUI names its keys.".into(),
        inherited: "Inherited from Herdr: ctrl-b c".into(),
        note: "Saving keeps the keys Herdr sets.".into(),
        reset: "Reset".into(),
        save: "Save".into(),
        saving: "Saving…".into(),
        title: "Shortcut for Reload Config".into(),
        unbind: "Unbind".into(),
    }
}

/// The refusal colour, as the app hands it over prepared.
fn danger() -> Rgba {
    rgb(0xdd3322)
}

/// The draft the app builds: the field of its own, which a test finds by the
/// selector it gives it.
fn draft() -> AnyElement {
    div()
        .id("shortcut-draft")
        .debug_selector(|| "shortcut-draft".into())
        .child("ctrl-shift-t")
        .into_any_element()
}

/// The editor, over a draft standing in for the field the app builds.
struct Editor {
    pressed: Rc<Cell<Option<Action>>>,
    /// The reason the last save was refused, when one was.
    error: Option<&'static str>,
    /// Whether a save is still on its way.
    saving: bool,
}

impl Render for Editor {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let words = words();
        let pressed = self.pressed.clone();
        let hosts = Hosts {
            error: self.error,
            saving: self.saving,
            words: &words,
        };
        div().size_full().child(render::panel(
            &Theme::default(),
            danger(),
            hosts,
            draft(),
            move |action, button| {
                let pressed = pressed.clone();
                button.on_click(move |_, _, _| pressed.set(Some(action)))
            },
        ))
    }
}

fn open<'a>(
    error: Option<&'static str>,
    saving: bool,
    cx: &'a mut TestAppContext,
) -> (Rc<Cell<Option<Action>>>, &'a mut VisualTestContext) {
    let pressed = Rc::new(Cell::new(None));
    let (_, cx) = cx.add_window_view(|_, _| Editor {
        pressed: pressed.clone(),
        error,
        saving,
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (pressed, cx)
}

#[gpui::test]
fn the_editor_draws_its_heading_field_lines_and_buttons(cx: &mut TestAppContext) {
    let (_, cx) = open(None, false, cx);
    for selector in [
        "shortcut-editor",
        "shortcut-draft",
        "shortcut-hint",
        "shortcut-inherited",
        "shortcut-note",
        "shortcut-save",
        "shortcut-unbind",
        "shortcut-reset",
        "shortcut-cancel",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector} is drawn");
    }
    assert!(
        cx.debug_bounds("shortcut-error").is_none(),
        "a draft no save refused carries no error line"
    );
}

#[gpui::test]
fn a_refused_draft_says_why_under_the_field(cx: &mut TestAppContext) {
    let (_, cx) = open(Some("that chord is already taken"), false, cx);
    let error = cx.debug_bounds("shortcut-error").unwrap();
    let draft = cx.debug_bounds("shortcut-draft").unwrap();
    assert!(
        error.top() >= draft.bottom(),
        "the refusal is drawn under the draft and the lines that explain it"
    );
}

#[gpui::test]
fn each_button_reports_the_action_it_presses(cx: &mut TestAppContext) {
    let (pressed, cx) = open(None, false, cx);
    for (selector, action) in [
        ("shortcut-save", Action::Save),
        ("shortcut-unbind", Action::Unbind),
        ("shortcut-reset", Action::Reset),
        ("shortcut-cancel", Action::Cancel),
    ] {
        let control = cx.debug_bounds(selector).unwrap().center();
        cx.simulate_click(control, Default::default());
        cx.run_until_parked();
        assert_eq!(pressed.replace(None), Some(action), "{selector}");
    }
}

#[gpui::test]
fn a_save_on_its_way_hands_back_buttons_that_do_nothing(cx: &mut TestAppContext) {
    let (pressed, cx) = open(None, true, cx);
    for selector in ["shortcut-save", "shortcut-unbind", "shortcut-reset"] {
        let control = cx.debug_bounds(selector).unwrap().center();
        cx.simulate_click(control, Default::default());
        cx.run_until_parked();
        assert_eq!(pressed.get(), None, "{selector} started a second save");
    }
    let cancel = cx.debug_bounds("shortcut-cancel").unwrap().center();
    cx.simulate_click(cancel, Default::default());
    cx.run_until_parked();
    assert_eq!(
        pressed.get(),
        Some(Action::Cancel),
        "Cancel still closes the editor while a save is on its way"
    );
}
