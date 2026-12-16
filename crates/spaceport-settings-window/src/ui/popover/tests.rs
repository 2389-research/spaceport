#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use core::prelude::v1::test;
use spaceport_settings::{AgentIdleIcon, Theme};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct Harness {
    open: Option<Dropdown>,
    picked: Rc<Cell<Option<usize>>>,
    opens: Rc<Cell<u32>>,
    enabled: bool,
    keys: Rc<RefCell<Vec<Option<usize>>>>,
    options: Vec<SharedString>,
}

fn options() -> Vec<SharedString> {
    vec!["Top left".into(), "Top right".into(), "Bottom".into()]
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let picked = self.picked.clone();
        let opens = self.opens.clone();
        let keys = self.keys.clone();
        let options = self.options.clone();
        let routed = cx.entity().downgrade();
        let (opener, picker, dismisser) = (
            cx.entity().downgrade(),
            cx.entity().downgrade(),
            cx.entity().downgrade(),
        );
        div()
            .size_full()
            .relative()
            .p(px(40.))
            .on_key_down(move |event, _, cx| {
                let _ = routed.update(cx, |this, _| {
                    if let Some(open) = this.open.as_mut() {
                        keys.borrow_mut().push(open.key(event));
                    }
                });
            })
            .child(dropdown(
                &theme,
                "notif-position-control",
                "Top right",
                false,
                self.enabled,
                self.open
                    .as_ref()
                    .filter(|open| open.field == DropdownField::ToastPosition),
                move |window, cx| {
                    opens.set(opens.get() + 1);
                    let _ = opener.update(cx, |this, cx| {
                        this.open = Some(Dropdown::open(
                            DropdownField::ToastPosition,
                            options.clone(),
                            1,
                            window,
                            cx,
                        ));
                        cx.notify();
                    });
                },
                move |index, _, cx| {
                    picked.set(Some(index));
                    let _ = picker.update(cx, |this, cx| {
                        this.open = None;
                        cx.notify();
                    });
                },
                move |_, cx| {
                    let _ = dismisser.update(cx, |this, cx| {
                        this.open = None;
                        cx.notify();
                    });
                },
            ))
    }
}

fn click_button(cx: &mut VisualTestContext) {
    let center = cx.debug_bounds("notif-position-control").unwrap().center();
    cx.simulate_click(center, Default::default());
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// Debug selectors are `&'static str`; a handful of test names may leak.
fn leak(name: String) -> &'static str {
    Box::leak(name.into_boxed_str())
}

/// Where the open list painted, and where it painted `option`.
fn list_and_option(cx: &mut VisualTestContext, option: usize) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let id = DropdownField::ToastPosition.selector();
    let list = leak(format!("{id}-list"));
    let row = leak(format!("{id}-option-{option}"));
    (
        cx.debug_bounds(list).unwrap_or_else(|| panic!("no {list}")),
        cx.debug_bounds(row).unwrap_or_else(|| panic!("no {row}")),
    )
}

#[gpui::test]
fn dropdown_opens_picks_and_dismisses(cx: &mut TestAppContext) {
    let picked = Rc::new(Cell::new(None));
    let opens = Rc::new(Cell::new(0));
    let keys = Rc::new(RefCell::new(Vec::new()));
    let (view, cx) = cx.add_window_view(|_, _| Harness {
        open: None,
        picked: picked.clone(),
        opens: opens.clone(),
        enabled: true,
        keys: keys.clone(),
        options: options(),
    });
    draw(cx);
    click_button(cx);
    draw(cx);
    let option = cx
        .debug_bounds("notif-position-control-option-2")
        .expect("list open");
    let anchor = cx.debug_bounds("notif-position-control").unwrap();
    assert!(option.top() >= anchor.bottom(), "list below the button");
    cx.simulate_click(option.center(), Default::default());
    draw(cx);
    assert_eq!(picked.get(), Some(2));
    view.read_with(cx, |view, _| assert!(view.open.is_none()));

    // Clicking far from the list closes it without picking.
    picked.set(None);
    click_button(cx);
    draw(cx);
    view.read_with(cx, |view, _| assert!(view.open.is_some()));
    cx.simulate_click(point(px(700.), px(500.)), Default::default());
    draw(cx);
    view.read_with(cx, |view, _| assert!(view.open.is_none()));
    assert_eq!(picked.get(), None);

    // A second click on the button closes the list and leaves it closed.
    opens.set(0);
    click_button(cx);
    draw(cx);
    assert_eq!(opens.get(), 1);
    click_button(cx);
    draw(cx);
    view.read_with(cx, |view, _| assert!(view.open.is_none()));
    assert_eq!(opens.get(), 1, "closing click must not reopen");
    assert!(cx.debug_bounds("notif-position-control-option-0").is_none());

    // A press on the open button that is released elsewhere leaves no stale
    // flag: the next real click on the closed button still opens.
    click_button(cx);
    draw(cx);
    let center = cx.debug_bounds("notif-position-control").unwrap().center();
    cx.simulate_mouse_down(center, MouseButton::Left, Default::default());
    cx.simulate_mouse_up(
        point(px(700.), px(500.)),
        MouseButton::Left,
        Default::default(),
    );
    draw(cx);
    view.read_with(cx, |view, _| assert!(view.open.is_none()));
    opens.set(0);
    click_button(cx);
    draw(cx);
    assert_eq!(
        opens.get(),
        1,
        "stale closing flag must not swallow the open"
    );
    view.read_with(cx, |view, _| assert!(view.open.is_some()));
    click_button(cx);
    draw(cx);

    // Keyboard focus and routing.
    click_button(cx);
    draw(cx);
    let focus = view.read_with(cx, |view, _| view.open.as_ref().unwrap().focus().clone());
    cx.update(|window, _| assert!(focus.is_focused(window), "list holds focus"));
    cx.simulate_keystrokes("down");
    view.read_with(cx, |view, _| {
        assert_eq!(view.open.as_ref().unwrap().selected, 2)
    });
    assert_eq!(*keys.borrow(), vec![None]);
    view.update(cx, |view, _| {
        let open = view.open.as_mut().unwrap();
        let key = |s: &'static str| KeyDownEvent {
            keystroke: Keystroke::parse(s).unwrap(),
            is_held: false,
            prefer_character_input: false,
        };
        assert_eq!(open.key(&key("down")), None);
        assert_eq!(open.selected, 0, "wraps");
        assert_eq!(open.key(&key("up")), None);
        assert_eq!(open.selected, 2);
        assert_eq!(open.key(&key("enter")), Some(2));
        assert_eq!(open.key(&key("escape")), Some(usize::MAX));
    });
    // Enter on an out-of-range selection picks nothing.
    view.update(cx, |view, _| {
        let open = view.open.as_mut().unwrap();
        open.selected = 9;
        let enter = KeyDownEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
            is_held: false,
            prefer_character_input: false,
        };
        assert_eq!(open.key(&enter), None);
    });

    // A disabled dropdown never shows its list.
    view.update(cx, |view, _| view.enabled = false);
    draw(cx);
    assert!(cx.debug_bounds("notif-position-control-option-0").is_none());
}

/// The idle icon list is longer than the picker's capped height, so a keyboard
/// selection that wraps past the visible rows scrolls its row into view: Enter
/// saves the option the user can see.
#[gpui::test]
fn a_wrapped_keyboard_selection_scrolls_into_view(cx: &mut TestAppContext) {
    let icons: Vec<SharedString> = AgentIdleIcon::ALL
        .iter()
        .map(|icon| message(icon.message(), &[]).into())
        .collect();
    let (view, cx) = cx.add_window_view(|_, _| Harness {
        open: None,
        picked: Rc::new(Cell::new(None)),
        opens: Rc::new(Cell::new(0)),
        enabled: true,
        keys: Rc::new(RefCell::new(Vec::new())),
        options: icons.clone(),
    });
    draw(cx);
    click_button(cx);
    draw(cx);
    let last = icons.len() - 1;
    let (list, row) = list_and_option(cx, last);
    assert!(
        row.bottom() > list.bottom(),
        "the fixture must overflow: {row:?} in {list:?}"
    );

    // Up from the first option wraps to the last, which the list then shows.
    cx.simulate_keystrokes("up");
    cx.simulate_keystrokes("up");
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.open.as_ref().unwrap().selected, last)
    });
    let (list, row) = list_and_option(cx, last);
    assert!(
        row.top() >= list.top() - px(1.) && row.bottom() <= list.bottom() + px(1.),
        "the wrapped selection stays in the list: {row:?} in {list:?}"
    );

    // Down wraps back to the first option, and the list follows it up.
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("down");
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.open.as_ref().unwrap().selected, 1)
    });
    let (list, row) = list_and_option(cx, 1);
    assert!(
        row.top() >= list.top() - px(1.) && row.bottom() <= list.bottom() + px(1.),
        "the selection after the wrap stays in the list: {row:?} in {list:?}"
    );
}

/// The words around Herdr's value are found from the message the kit uses, so
/// the value alone is what the button mutes.
#[test]
fn follow_herdr_value_finds_the_value_in_the_message() {
    let label = spaceport_i18n::fl!("settings-use-herdr", value = VALUE_MARK)
        .replace(VALUE_MARK, "Top left");
    let value = follow_herdr_value(&label).unwrap();
    assert_eq!(&label[value], "Top left");
    assert_eq!(follow_herdr_value("Top left"), None);
}

/// An override leads with Herdr's value, then Spaceport's choices, and the one
/// in force is what the button shows.
#[test]
fn an_override_leads_with_herdrs_value_and_shows_the_one_in_force() {
    let over = Override::on_off(DropdownField::ClipboardEnabled, true, Some(false));
    assert_eq!(over.selected(), 2);
    assert_eq!(over.label(), message("settings-off", &[]));
    assert_eq!(over.options()[2], over.label());
    assert!(over.options()[0].starts_with("Use Herdr setting"));

    let positions = spaceport_settings::fields::TOAST_POSITIONS;
    let over = Override::position(
        DropdownField::ToastPosition,
        &positions,
        positions[2].0,
        Some(positions[0].0),
    );
    assert_eq!(over.selected(), 1, "the local choice after Herdr's value");
    assert_eq!(over.label(), message(positions[0].1, &[]));
    assert_eq!(over.options().len(), 1 + positions.len());
}
