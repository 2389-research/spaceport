// ABOUTME: Shows a card of a tab's panes when the pointer rests on it, or from the keyboard.
// ABOUTME: Reads only state the window holds, and opens the exact pane a row names.
//! The card over a tab that lists its panes: what runs in each, how it
//! stands, what it says and where. Resting on a tab opens it and leaves the
//! keyboard with the terminal; `Show Tab Panes` opens the same rows as a menu
//! that takes the keys. Opening a card sends nothing: only choosing a row does.

mod rest;
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(crate) mod rex;
mod rows;
mod view;

use super::{Flash, SpaceportWindow};
use crate::{
    browser::{GroupId, Location, Pick, TabId},
    config::TabLayoutMode,
    herdr_settings::TabBarPosition,
    i18n::fl,
    menu::Page,
    navigation::NavigationTarget,
};
use gpui::{prelude::*, *};
use rest::{Act, Reading, Rest};
use rows::{PaneRow, PaneTarget};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Instant,
};

/// The tab a card is about, by the identity its own runtime gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CardTab {
    Herdr(String),
    Page(TabId),
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    Rex(rex::RexTab),
}

impl From<&Pick> for CardTab {
    fn from(pick: &Pick) -> Self {
        match pick {
            Pick::Herdr(id) => Self::Herdr(id.clone()),
            Pick::Page(id) => Self::Page(*id),
        }
    }
}

/// Where the strips drew one tab, in the part of it that shows.
#[derive(Clone, Debug)]
struct Spot {
    bounds: Bounds<Pixels>,
    group: GroupId,
    tab: CardTab,
}

/// Where the last frame drew every tab, and the close buttons on them. The
/// pointer is read against these, so a tab needs no listener of its own.
#[derive(Clone, Debug, Default)]
pub(crate) struct Spots {
    closes: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    tabs: Rc<RefCell<Vec<Spot>>>,
}

impl Spots {
    /// Forgets the last frame's tabs, before this frame draws its own.
    pub(super) fn clear(&self) {
        self.closes.borrow_mut().clear();
        self.tabs.borrow_mut().clear();
    }

    /// Marks `element` as `tab`'s, in `group`'s strip.
    pub(super) fn tab<E: ParentElement>(&self, element: E, tab: CardTab, group: GroupId) -> E {
        let tabs = self.tabs.clone();
        element.child(probe(move |bounds| {
            tabs.borrow_mut().push(Spot { bounds, group, tab });
        }))
    }

    /// Marks `element` as a close button, which opens no card.
    pub(crate) fn close<E: ParentElement>(&self, element: E) -> E {
        let closes = self.closes.clone();
        element.child(probe(move |bounds| closes.borrow_mut().push(bounds)))
    }

    fn at(&self, position: Point<Pixels>) -> Option<Spot> {
        if self
            .closes
            .borrow()
            .iter()
            .any(|close| close.contains(&position))
        {
            return None;
        }
        self.tabs
            .borrow()
            .iter()
            .find(|spot| spot.bounds.contains(&position))
            .cloned()
    }

    /// Where the native check rests its pointer on `tab`.
    #[cfg(feature = "integration-test")]
    pub(crate) fn center_of(&self, tab: &CardTab) -> Option<Point<Pixels>> {
        self.of(tab).map(|spot| spot.bounds.center())
    }

    fn of(&self, tab: &CardTab) -> Option<Spot> {
        self.tabs
            .borrow()
            .iter()
            .find(|spot| spot.tab == *tab)
            .cloned()
    }
}

/// Reports what shows of the element it fills as it is laid out.
fn probe(report: impl FnOnce(Bounds<Pixels>) + 'static) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            let shown = bounds.intersect(&window.content_mask().bounds);
            if !shown.is_empty() {
                report(shown);
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// What the window knows of a tab's panes.
struct Contents {
    /// Whether this is the last known state of a lost connection.
    lost: bool,
    rows: Vec<PaneRow>,
    title: String,
}

/// The card on screen, and what it was opened over.
pub(crate) struct OpenCard {
    /// The connection it was opened over: another one reuses these IDs.
    endpoint: (u64, u64),
    group: GroupId,
    contents: Contents,
    /// The row the keyboard is on, in the menu.
    selected: usize,
    spot: Bounds<Pixels>,
    tab: CardTab,
}

/// The window's tab cards.
#[derive(Default)]
pub(crate) struct TabCards {
    /// Where the open card was drawn.
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// A button pressed off the card is still down, whatever took the press.
    held: bool,
    open: Option<OpenCard>,
    rest: Rest,
    /// The rows of the open card, which scroll under its title.
    scroll: ScrollHandle,
    pub(crate) spots: Spots,
}

impl TabCards {
    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Drops the card a menu showed or opened over.
    pub(crate) fn close(&mut self) {
        self.open = None;
        self.rest.silence();
    }
}

impl SpaceportWindow {
    /// Whether resting on `tab` names it, so a layout that draws only its
    /// icon needs no tooltip as well.
    pub(crate) fn replaces_tooltip(&self, tab: &CardTab, cx: &App) -> bool {
        self.config.tab_layout == TabLayoutMode::Compact && self.hover_contents(tab, cx).is_some()
    }

    /// Reads the pointer against the tabs, from the window's own tick.
    pub(crate) fn poll_tab_card(
        &mut self,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.refresh_tab_card(window, cx);
        if self.menu.page.is_some() {
            self.tab_cards.rest.silence();
            return;
        }
        // A drag that began elsewhere, such as a selection, only passes over.
        let at = window.mouse_position();
        let dragging = self.tab_cards.held
            || self.tab_drag.is_some()
            || self.terminal_mouse.is_some()
            || self.scrollbar_drag.is_some()
            || self.split_drag.is_some()
            || cx.has_active_drag();
        if !self.active || dragging {
            self.tab_cards.rest.pass(at);
            self.dismiss_tab_card(cx);
            return;
        }
        let over = self.tab_cards.spots.at(at);
        let inside = self.tab_card_holds(at);
        let act = self.tab_cards.rest.step(Reading {
            at,
            inside,
            now,
            over: over.as_ref().filter(|_| !inside).map(|spot| &spot.tab),
            rises: self.tab_card_rises(),
        });
        match act {
            Some(Act::Open(_)) => {
                let card = over.and_then(|spot| self.card_for(spot, cx));
                if card.is_none() {
                    self.tab_cards.rest.silence();
                }
                self.tab_cards.bounds.set(None);
                self.tab_cards.open = card;
                cx.notify();
            }
            Some(Act::Close) => {
                self.tab_cards.open = None;
                cx.notify();
            }
            None => {}
        }
    }

    /// Closes a hovering card and keeps its tab quiet until the pointer
    /// leaves it. The menu is dismissed as every menu is.
    pub(crate) fn dismiss_tab_card(&mut self, cx: &mut Context<Self>) {
        self.tab_cards.rest.silence();
        if self.menu.page != Some(Page::TabPanes) && self.tab_cards.open.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn tab_card_press(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.tab_cards.held = !self.tab_card_holds(at);
        self.tab_card_pointer(at, cx);
    }

    pub(super) fn tab_card_release(&mut self) {
        self.tab_cards.held = false;
    }

    /// A press or a scroll outside the card ends it; one inside is the card's.
    pub(super) fn tab_card_pointer(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if !self.tab_card_holds(at) {
            self.dismiss_tab_card(cx);
        }
    }

    fn tab_card_holds(&self, at: Point<Pixels>) -> bool {
        self.tab_cards.open.is_some()
            && self
                .tab_cards
                .bounds
                .get()
                .is_some_and(|bounds| bounds.contains(&at))
    }

    /// Whether cards open above their tabs, over a strip at the window's foot.
    fn tab_card_rises(&self) -> bool {
        self.tab_bar_position() == TabBarPosition::Bottom
    }

    fn card_endpoint(&self) -> (u64, u64) {
        (
            self.selection_epoch,
            self.endpoints[self.selected_endpoint].generation,
        )
    }

    /// The card for a tab, unless the tab already says all it would.
    fn card_for(&self, spot: Spot, cx: &App) -> Option<OpenCard> {
        let contents = self.hover_contents(&spot.tab, cx)?;
        Some(self.card_over(spot, contents))
    }

    fn hover_contents(&self, tab: &CardTab, cx: &App) -> Option<Contents> {
        self.tab_panes(tab, cx)
            .filter(|contents| rows::worth_showing(&contents.rows, &contents.title))
    }

    fn card_over(&self, spot: Spot, contents: Contents) -> OpenCard {
        self.tab_cards.scroll.set_offset(Point::default());
        OpenCard {
            contents,
            endpoint: self.card_endpoint(),
            group: spot.group,
            selected: 0,
            spot: spot.bounds,
            tab: spot.tab,
        }
    }

    /// A tab's title and a row for each of its panes.
    fn tab_panes(&self, tab: &CardTab, cx: &App) -> Option<Contents> {
        match tab {
            CardTab::Herdr(id) => {
                let snapshot = self.live.snapshot.as_deref()?;
                let tab = snapshot.tabs.iter().find(|tab| tab.tab_id == *id)?;
                Some(Contents {
                    lost: !self.live.status.is_connected(),
                    rows: rows::herdr_rows(snapshot, id),
                    title: self.strip_label(snapshot, tab).to_string(),
                })
            }
            CardTab::Page(id) => {
                let tab = cx.try_global::<crate::browser::Store>()?.get(*id)?;
                let Some(Location::CoreTerminal { panes, .. }) = &tab.location else {
                    return None;
                };
                let rows = panes
                    .terminals()
                    .into_iter()
                    .map(|terminal| {
                        let (info, title, status) = self.core_pane_facts(*id, terminal, cx);
                        rows::core_row(*id, terminal, info, &title, status)
                    })
                    .collect();
                Some(Contents {
                    lost: crate::core_terminals::machine_catalog_stale(cx),
                    rows: rows::ordered(rows),
                    title: crate::browser::drawn_label(tab),
                })
            }
            #[cfg(any(target_os = "macos", target_os = "linux", test))]
            CardTab::Rex(tab) => tab.contents(cx),
        }
    }

    /// Brings the open card up to date in place, and closes it once its tab
    /// or the connection it was opened over is gone.
    fn refresh_tab_card(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &self.tab_cards.open else {
            return;
        };
        let now = (open.endpoint == self.card_endpoint())
            .then(|| self.tab_panes(&open.tab, cx))
            .flatten();
        let Some(now) = now else {
            // The menu goes with its rows, so the terminal has its keys back.
            if self.menu.page == Some(Page::TabPanes) {
                self.dismiss_menu(window, cx);
            }
            self.tab_cards.close();
            cx.notify();
            return;
        };
        if let Some(open) = &mut self.tab_cards.open {
            let shown = &mut open.contents;
            let before = shown.rows.clone();
            rows::update(&mut shown.rows, now.rows);
            if shown.rows != before || shown.lost != now.lost || shown.title != now.title {
                (shown.lost, shown.title) = (now.lost, now.title);
                cx.notify();
            }
        }
    }

    /// Opens the shown tab's panes as a menu, whatever they hold: this was
    /// asked for.
    pub(super) fn show_tab_panes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.shown_card_tab(cx) else {
            return;
        };
        // A strip that steps aside draws no tab: the panes' corner stands in.
        let Some(spot) = self.tab_cards.spots.of(&tab).or_else(|| {
            Some(Spot {
                bounds: Bounds::new(self.bounds.origin, Size::default()),
                // Without a workspace the window still has one slot.
                group: self
                    .active_group()
                    .or_else(|| self.group_slots().first().map(|slot| slot.id))?,
                tab,
            })
        }) else {
            return;
        };
        let contents = self
            .tab_panes(&spot.tab, cx)
            .filter(|contents| !contents.rows.is_empty());
        let Some(contents) = contents else {
            self.show_flash(Flash::warning(fl!("tab-card-none")), cx);
            return;
        };
        if !self.open_menu(window, cx) {
            return;
        }
        self.menu.anchor = match self.tab_card_rises() {
            true => spot.bounds.origin,
            false => spot.bounds.bottom_left(),
        };
        self.menu.page = Some(Page::TabPanes);
        self.tab_cards.open = Some(self.card_over(spot, contents));
        cx.notify();
    }

    /// The tab the group in use shows.
    fn shown_card_tab(&self, cx: &App) -> Option<CardTab> {
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        if self.rex_visible(cx) {
            return self.shown_rex_tab(cx).map(CardTab::Rex);
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
        let _ = cx;
        self.active_group()
            .and_then(|group| self.group_pick(group))
            .as_ref()
            .map(CardTab::from)
            .or_else(|| {
                let snapshot = self.live.snapshot.as_ref()?;
                snapshot.focused_tab_id.clone().map(CardTab::Herdr)
            })
    }

    pub(crate) fn tab_panes_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        window.prevent_default();
        let Some(open) = &mut self.tab_cards.open else {
            self.dismiss_menu(window, cx);
            return;
        };
        let count = open.contents.rows.len();
        match event.keystroke.key.as_str() {
            "escape" => self.dismiss_menu(window, cx),
            "up" => open.selected = (open.selected + count - 1) % count,
            "down" => open.selected = (open.selected + 1) % count,
            "home" => open.selected = 0,
            "end" => open.selected = count - 1,
            "enter" if !event.is_held => {
                let selected = open.selected;
                self.open_card_row(selected, window, cx);
            }
            _ => {}
        }
        if let Some(open) = &self.tab_cards.open {
            self.tab_cards.scroll.scroll_to_item(open.selected);
        }
        cx.notify();
    }

    /// Goes to the pane row `index` names, or says why it cannot.
    fn open_card_row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        // The row may have closed since the last tick drew it.
        self.refresh_tab_card(window, cx);
        let Some(open) = self.tab_cards.open.take() else {
            if self.menu.page == Some(Page::TabPanes) {
                self.dismiss_menu(window, cx);
            }
            self.show_flash(Flash::warning(fl!("tab-card-pane-closed")), cx);
            return;
        };
        self.tab_cards.rest.silence();
        if self.menu.page == Some(Page::TabPanes) {
            self.dismiss_menu(window, cx);
        }
        let Some(row) = open.contents.rows.get(index) else {
            return;
        };
        let refusal = if row.closed {
            Some(fl!("tab-card-pane-closed"))
        } else {
            match &row.target {
                PaneTarget::Herdr(_) if open.contents.lost => Some(fl!("tab-card-pane-lost")),
                PaneTarget::Herdr(pane) => {
                    self.open_herdr_card_pane(&open, pane, window, cx);
                    None
                }
                PaneTarget::Core(tab, terminal) => {
                    self.show_core_pane(*tab, terminal, window, cx);
                    None
                }
                // A device that lost its connection still shows its last
                // panes, so Rex decides, as it does for a sidebar row.
                #[cfg(any(target_os = "macos", target_os = "linux", test))]
                PaneTarget::Rex(device, key) => {
                    let opened = self.select_rex_device_pane(device.as_deref(), key, window, cx);
                    (!opened).then(|| fl!("tab-card-pane-lost"))
                }
            }
        };
        if let Some(refusal) = refusal {
            self.show_flash(Flash::warning(refusal), cx);
        }
        cx.notify();
    }

    fn open_herdr_card_pane(
        &mut self,
        open: &OpenCard,
        pane: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let CardTab::Herdr(tab) = &open.tab {
            self.choose_herdr_tab(open.group, tab, window, cx);
        }
        let focused = self
            .live
            .snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.focused_pane_id.as_deref());
        if focused != Some(pane) {
            let endpoint = self.endpoints[self.selected_endpoint].id.clone();
            self.navigate_endpoint(&endpoint, NavigationTarget::Pane(pane), cx);
        }
    }
}

#[cfg(test)]
mod tests;
