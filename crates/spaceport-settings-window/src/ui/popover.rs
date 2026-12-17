//! Dropdown: a button that opens a floating option list beneath itself. The
//! list renders inside the button's subtree via `deferred(anchored(..))`, so
//! no bounds are passed around and it paints above the page.
use crate::look::SettingsLook;
use gpui::{prelude::*, *};
use spaceport_i18n::{fl, message};
use spaceport_settings::corners;
use spaceport_settings::fields::{
    DropdownField, on_off_message, on_off_messages, position_message,
};
use spaceport_widgets::direction::Logical;
use spaceport_widgets::motion::pop_in;
use std::{cell::RefCell, collections::HashSet, ops::Range, rc::Rc};

/// Where Herdr's value goes in the message the kit uses for a label that
/// follows Herdr. Formatted around a character no value holds, so the message
/// shows where the value sits in any language.
pub const VALUE_MARK: &str = "\u{0}";

thread_local! {
    /// Dropdowns whose list was open when the button went down; the click that
    /// follows closes instead of reopening.
    static CLOSING: RefCell<HashSet<&'static str>> = RefCell::new(HashSet::new());
}

/// The open popover the view holds in `self.dropdown: Option<Dropdown>`.
pub struct Dropdown {
    pub field: DropdownField,
    pub options: Vec<SharedString>,
    pub selected: usize,
    focus: FocusHandle,
    /// Where the list scrolled to, so the highlighted row stays visible.
    scroll: ScrollHandle,
}

impl Dropdown {
    pub fn open(
        field: DropdownField,
        options: Vec<SharedString>,
        selected: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        // The list opens on the entry in force, which may sit below its box.
        let scroll = ScrollHandle::new();
        scroll.scroll_to_item(selected);
        Self {
            field,
            options,
            selected,
            focus,
            scroll,
        }
    }

    pub fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    /// Up/Down/Enter/Escape. Returns `Some(index)` on Enter, `Some(usize::MAX)`
    /// on Escape (the caller closes), else `None`.
    pub fn key(&mut self, event: &KeyDownEvent) -> Option<usize> {
        let count = self.options.len();
        match event.keystroke.key.as_str() {
            "down" if count > 0 => self.select((self.selected + 1) % count),
            "up" if count > 0 => self.select((self.selected + count - 1) % count),
            "enter" => return (self.selected < count).then_some(self.selected),
            "escape" => return Some(usize::MAX),
            _ => {}
        }
        None
    }

    /// Highlights `index` and asks the list to scroll to it, so a key that
    /// wrapped the highlight to the other end also brings that row into view.
    fn select(&mut self, index: usize) {
        self.selected = index;
        self.scroll.scroll_to_item(index);
    }
}

/// The button, plus its list when `open` is this dropdown.
#[allow(clippy::too_many_arguments)]
pub fn dropdown(
    look: SettingsLook<'_>,
    id: &'static str,
    label: impl Into<SharedString>,
    shared_prefix: bool,
    enabled: bool,
    open: Option<&Dropdown>,
    on_open: impl Fn(&mut Window, &mut App) + 'static,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let open = open.filter(|_| enabled);
    let was_open = open.is_some();
    let on_dismiss = Rc::new(on_dismiss);
    let dismiss_button = on_dismiss.clone();
    let dismiss_list = on_dismiss;
    let label_el = match follow_herdr_value(&label).filter(|_| shared_prefix) {
        // One line, so the words around Herdr's value stay a single message.
        Some(value) => {
            let muted = HighlightStyle {
                color: Some(rgb(look.muted).into()),
                ..Default::default()
            };
            let around = [0..value.start, value.end..label.len()];
            div().child(
                StyledText::new(label.clone()).with_highlights(
                    around
                        .into_iter()
                        .filter(|range| !range.is_empty())
                        .map(|range| (range, muted)),
                ),
            )
        }
        None => div().child(label.clone()),
    };
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .relative()
        .row()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .flex_none()
        .min_w(px(150.))
        .px(px(10.))
        .py(px(4.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(look.active))
        .bg(rgb(look.surface))
        .text_color(rgb(look.foreground))
        .when(!enabled, |button| button.opacity(0.5))
        .when(enabled, |button| {
            button
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if was_open {
                        CLOSING.with(|closing| closing.borrow_mut().insert(id));
                        dismiss_button(window, cx);
                    } else {
                        // A press that never became a click leaves a stale flag.
                        CLOSING.with(|closing| closing.borrow_mut().remove(id));
                    }
                })
                .on_click(move |_, window, cx| {
                    if !CLOSING.with(|closing| closing.borrow_mut().remove(id)) {
                        on_open(window, cx);
                    }
                })
        })
        .child(label_el)
        .child(div().text_color(rgb(look.subtext())).child("⌄"))
        .children(open.map(|open| {
            deferred(anchored().snap_to_window_with_margin(px(8.)).child(pop_in(
                popover_list(look, open, on_pick, move |window, cx| {
                    dismiss_list(window, cx)
                }),
                SharedString::from(format!("{id}-list")),
            )))
            .with_priority(1)
        }))
}

/// An override dropdown's entries: the value Herdr has first, then Spaceport's
/// own choices, with the one in force selected. Only the window can write the
/// file the first entry follows, so a page reports the entries it asks for.
pub struct Override {
    field: DropdownField,
    /// Herdr's own value, as the first entry shows it.
    shared: String,
    /// Spaceport's choices, after Herdr's value.
    choices: Vec<String>,
    /// The index into `choices` of the one in force, if one is.
    local: Option<usize>,
}

impl Override {
    /// An override of a setting that is only on or off, its choices on first.
    pub fn on_off(field: DropdownField, shared: bool, local: Option<bool>) -> Self {
        Self {
            field,
            shared: message(on_off_message(shared), &[]),
            choices: on_off_messages().map(|id| message(id, &[])).to_vec(),
            local: local.map(|on| usize::from(!on)),
        }
    }

    /// An override of a choice among `positions`, each named by its message.
    pub fn position<T: Copy + PartialEq>(
        field: DropdownField,
        positions: &[(T, &'static str)],
        shared: T,
        local: Option<T>,
    ) -> Self {
        Self {
            field,
            shared: position_name(positions, &shared),
            choices: position_names(positions),
            local: local.and_then(|choice| position_index(positions, choice)),
        }
    }

    /// The label the button shows: the local choice, or what Herdr has.
    pub fn label(&self) -> String {
        match self.local.and_then(|index| self.choices.get(index)) {
            Some(choice) => choice.clone(),
            None => fl!("settings-use-herdr", value = self.shared.as_str()),
        }
    }

    /// The entries the list shows, Herdr's value first.
    pub fn options(&self) -> Vec<SharedString> {
        std::iter::once(fl!("settings-use-herdr", value = self.shared.as_str()))
            .chain(self.choices.iter().cloned())
            .map(SharedString::from)
            .collect()
    }

    /// The entry in force: Herdr's value, or the local choice after it.
    pub fn selected(&self) -> usize {
        self.local.map_or(0, |index| index + 1)
    }
}

/// What an override dropdown asks the window to do with its list.
#[derive(Clone, Debug, PartialEq)]
pub enum DropdownReport {
    /// Close the list the window has open.
    Dismiss,
    /// Open `field`'s list at `selected`, showing `options`.
    Open(DropdownField, Vec<SharedString>, usize),
    /// Entry `index` of `field`'s list was picked: 0 follows Herdr.
    Pick(DropdownField, usize),
}

/// What an override dropdown reports, as the page's controls share it.
type OnReport = dyn Fn(DropdownReport, &mut Window, &mut App);

/// The dropdown that opens `over`'s list. Spaceport's own overrides stay
/// editable whenever the window is open; the save path is what refuses while
/// the window is quitting or closing.
pub fn override_dropdown(
    look: SettingsLook<'_>,
    over: &Override,
    open: Option<&Dropdown>,
    on_report: impl Fn(DropdownReport, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let field = over.field;
    let options = over.options();
    let selected = over.selected();
    let closed = open.filter(|open| open.field == field);
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let (opener, picker, dismisser) = (on_report.clone(), on_report.clone(), on_report);
    dropdown(
        look,
        field.selector(),
        over.label(),
        true,
        true,
        closed,
        move |window, cx| {
            opener(
                DropdownReport::Open(field, options.clone(), selected),
                window,
                cx,
            )
        },
        move |index, window, cx| picker(DropdownReport::Pick(field, index), window, cx),
        move |window, cx| dismisser(DropdownReport::Dismiss, window, cx),
    )
}

/// The names of `positions`, in order, for an override dropdown.
fn position_names<T>(positions: &[(T, &'static str)]) -> Vec<String> {
    positions.iter().map(|(_, id)| message(id, &[])).collect()
}

/// The name of `position` among `positions`, or nothing when it is missing.
fn position_name<T: PartialEq>(positions: &[(T, &'static str)], position: &T) -> String {
    position_message(positions, position).map_or_else(String::new, |id| message(id, &[]))
}

/// Where `position` sits among `positions`.
fn position_index<T: PartialEq>(positions: &[(T, &'static str)], position: T) -> Option<usize> {
    positions.iter().position(|(choice, _)| *choice == position)
}

/// The floating list; also usable on its own where the view wants it elsewhere.
pub fn popover_list(
    look: SettingsLook<'_>,
    open: &Dropdown,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let id = open.field.selector();
    let on_pick = Rc::new(on_pick);
    div()
        .id(SharedString::from(format!("{id}-list")))
        .debug_selector(move || format!("{id}-list"))
        .absolute()
        .top_full()
        .inset_s(px(0.))
        .mt(px(4.))
        .min_w(px(180.))
        .max_h(px(260.))
        .overflow_y_scroll()
        .track_scroll(&open.scroll)
        .p(px(4.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(look.active))
        .bg(rgb(look.surface))
        .shadow_md()
        .occlude()
        .track_focus(&open.focus)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(|_, _, cx| cx.stop_propagation())
        .on_mouse_down_out(move |_, window, cx| on_dismiss(window, cx))
        .children(open.options.iter().enumerate().map(|(index, option)| {
            let on_pick = on_pick.clone();
            div()
                .id((id, index))
                .debug_selector(move || format!("{id}-option-{index}"))
                .px(px(8.))
                .py(px(4.))
                .rounded(px(corners::SMALL))
                .whitespace_nowrap()
                .cursor_pointer()
                .text_color(rgb(look.foreground))
                .when(index == open.selected, |item| item.bg(rgb(look.active)))
                .on_click(move |_, window, cx| on_pick(index, window, cx))
                .child(option.clone())
        }))
}

/// Where Herdr's value sits in a label that follows Herdr, so the button can
/// mute the words around it.
pub fn follow_herdr_value(label: &str) -> Option<Range<usize>> {
    let template = fl!("settings-use-herdr", value = VALUE_MARK);
    let (before, after) = template.split_once(VALUE_MARK)?;
    label.strip_prefix(before)?.strip_suffix(after)?;
    Some(before.len()..label.len() - after.len())
}

#[cfg(test)]
mod tests;
