//! The app icon picker: one card per embedded icon, the chosen one ringed.
//!
//! Each card shows the artwork itself, so a choice is made by sight rather
//! than by name. The page draws the cards and reports the one clicked; the
//! window owns the save, and macOS redraws its Dock icon from it.

use gpui::{prelude::*, *};
use spaceport_i18n::message;
use spaceport_settings::{AppIcon, Theme, corners};
use spaceport_widgets::accessibility;
use spaceport_widgets::direction::Logical;
use std::rc::Rc;

/// How wide one card is: room for the art and a name beside it.
const CARD_WIDTH: f32 = 168.;
/// The art's size, near what the Dock draws it at.
const ART: f32 = 48.;

/// What a card reports, as the page's cards share it.
type OnPick = dyn Fn(AppIcon, &mut Window, &mut App);

/// What the window does with a key pressed on the picker.
type OnKeyDown = dyn Fn(&KeyDownEvent, &mut Window, &mut App);

/// Where the picker's arrow keys come from: the focus they reach it through,
/// and the window's answer to them, which saves the icon it lands on.
pub struct Keys {
    pub focus: FocusHandle,
    pub on_key_down: Box<OnKeyDown>,
}

/// The icons as cards, the chosen one ringed while `enabled` says the window
/// can save a choice. `keys` makes the row one stop of the window's keyboard,
/// which moves the choice a card at a time.
pub(super) fn picker(
    theme: &Theme,
    chosen: AppIcon,
    enabled: bool,
    keys: Keys,
    on_pick: impl Fn(AppIcon, &mut Window, &mut App) + 'static,
) -> Div {
    let on_pick: Rc<OnPick> = Rc::new(on_pick);
    let on_key_down = keys.on_key_down;
    div()
        .row()
        .flex_wrap()
        .gap(px(10.))
        .pt(px(8.))
        .track_focus(&keys.focus)
        .tab_stop(true)
        .on_key_down(move |event, window, cx| on_key_down(event, window, cx))
        .children(
            AppIcon::ALL
                .iter()
                .map(|&icon| card(theme, chosen == icon, icon, enabled, &on_pick)),
        )
}

/// One icon as a card: its artwork, its name, and a line on what it draws.
/// Clicking picks it.
fn card(
    theme: &Theme,
    on: bool,
    icon: AppIcon,
    enabled: bool,
    on_pick: &Rc<OnPick>,
) -> Stateful<Div> {
    let picked = on_pick.clone();
    let name = message(icon.message(), &[]);
    let card = div()
        .id(("app-icon", icon as usize))
        .debug_selector(move || format!("app-icon-{}", icon.name()))
        .role(Role::RadioButton)
        .aria_label(name.clone())
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .w(px(CARD_WIDTH))
        .flex()
        .flex_col()
        .gap(px(6.))
        .p(px(10.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(if on { theme.primary() } else { theme.active }))
        .bg(rgb(theme.surface))
        .when(!enabled, |card| card.opacity(0.5))
        .when(enabled && !on, move |card| {
            card.cursor_pointer()
                .hover(|card| card.border_color(rgb(theme.muted)))
                .on_click(move |_, window, cx| picked(icon, window, cx))
        })
        .child(spaceport_icons::icon(
            spaceport_icons::app_icon(icon),
            ART,
            theme.foreground,
        ))
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme.foreground))
                .child(name),
        )
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(15.))
                .text_color(rgb(theme.subtext()))
                .child(message(icon.description(), &[])),
        );
    accessibility::disabled(card, !enabled)
}

#[cfg(test)]
mod tests;
