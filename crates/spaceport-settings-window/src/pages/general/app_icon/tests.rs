//! The app icon picker on its own: every card reports the icon it draws, the
//! chosen one reports nothing, and a window that cannot save makes none of
//! them a control.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::RefCell, rc::Rc};

struct Harness {
    picked: Rc<RefCell<Vec<AppIcon>>>,
    chosen: AppIcon,
    enabled: bool,
    /// The picker's own focus, which no test here presses a key through.
    focus: FocusHandle,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let picked = self.picked.clone();
        div().size_full().child(picker(
            SettingsLook::new(&Theme::default(), BASE_UI_SIZE),
            self.chosen,
            self.enabled,
            Keys {
                focus: self.focus.clone(),
                on_key_down: Box::new(|_, _, _| {}),
            },
            move |icon, _, _| picked.borrow_mut().push(icon),
        ))
    }
}

fn harness(
    cx: &mut TestAppContext,
    chosen: AppIcon,
    enabled: bool,
) -> (Rc<RefCell<Vec<AppIcon>>>, &mut VisualTestContext) {
    let picked: Rc<RefCell<Vec<AppIcon>>> = Rc::default();
    let recorded = picked.clone();
    let (_, cx) = cx.add_window_view(move |_, cx| Harness {
        picked: recorded,
        chosen,
        enabled,
        focus: cx.focus_handle(),
    });
    cx.simulate_resize(size(px(720.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (picked, cx)
}

fn click(cx: &mut VisualTestContext, selector: String) {
    let selector = Box::leak(selector.into_boxed_str());
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    cx.run_until_parked();
}

#[gpui::test]
fn each_card_reports_the_icon_it_draws(cx: &mut TestAppContext) {
    let (picked, cx) = harness(cx, AppIcon::Default, true);
    for &icon in AppIcon::ALL {
        click(cx, format!("app-icon-{}", icon.name()));
    }
    assert_eq!(
        *picked.borrow(),
        AppIcon::ALL
            .iter()
            .copied()
            .filter(|icon| *icon != AppIcon::Default)
            .collect::<Vec<_>>()
    );
}

#[gpui::test]
fn a_disabled_picker_reports_nothing(cx: &mut TestAppContext) {
    let (picked, cx) = harness(cx, AppIcon::Default, false);
    for &icon in AppIcon::ALL {
        click(cx, format!("app-icon-{}", icon.name()));
    }
    assert!(picked.borrow().is_empty());
}
