#![allow(clippy::unwrap_used)]

use super::rest::{Act, Reading, Rest};
use super::rex::rex_rows;
use super::rows::*;
use super::*;
use core::prelude::v1::test;

mod rest;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod rex_window;
mod rows;
mod window;

/// What the endpoint tests need of a card, whose window draws no strip.
#[cfg(unix)]
impl SpaceportWindow {
    /// Stands `tab` at the window's corner, as a strip would report it.
    pub(crate) fn place_tab_for_test(&mut self, tab: CardTab) {
        self.ensure_layout();
        let group = self.active_group().unwrap();
        self.tab_cards.spots.tabs.borrow_mut().push(Spot {
            bounds: Bounds::new(Point::default(), size(px(100.), px(30.))),
            group,
            tab,
        });
    }

    pub(crate) fn tab_card_shows(&self, tab: &CardTab) -> bool {
        self.tab_cards
            .open
            .as_ref()
            .is_some_and(|open| open.tab == *tab)
    }

    pub(crate) fn open_card_pane_for_test(
        &mut self,
        pane: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = PaneTarget::Herdr(pane.into());
        let open = self.tab_cards.open.as_ref().unwrap();
        let index = open
            .contents
            .rows
            .iter()
            .position(|row| row.target == target);
        self.open_card_row(index.unwrap(), window, cx);
    }
}
