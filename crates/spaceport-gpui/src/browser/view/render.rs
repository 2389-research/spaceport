// ABOUTME: Builds visible native tab entries and their interaction callbacks.
// ABOUTME: Keeps saved Core tabs hidden while the app session disables Core.
//! Drawing browser tabs: their entries in a group's strip, and the page with
//! its toolbar where the terminal would be.

use super::{store, tab_label};
use crate::window::tab_card::CardTab;
use crate::{
    SpaceportWindow,
    browser::{Location, Pick, Slot, Tab, TabId},
    tab_layout::{Mark, Probe, TabContext, TabFace},
};
use gpui::{prelude::*, *};

/// What a page's tab shows until the page reports an icon of its own.
const GLOBE: &str = "icons/globe.svg";

impl SpaceportWindow {
    /// The workspace's browser tabs, after its Herdr tabs in a group's strip.
    pub(crate) fn browser_tab_entries(
        &self,
        slot: Slot,
        shown: Option<TabId>,
        faces: &TabContext<'_>,
        cx: &mut Context<Self>,
    ) -> Vec<(TabId, Stateful<Div>)> {
        let (Some((scope, workspace)), Some(store)) = (self.active_browser_key(cx), store(cx))
        else {
            return Vec::new();
        };
        let tabs: Vec<Tab> = store
            .in_workspace(&scope, &workspace)
            .filter(|tab| self.core_enabled() || !tab.requires_core())
            .filter(|tab| self.group_lists(slot.id, &Pick::Page(tab.id)))
            .cloned()
            .collect();
        let layout = self.tab_layout();
        tabs.into_iter()
            .map(|tab| {
                let id = tab.id;
                // Device tabs use their own marks rather than a page favicon.
                let icon = match &tab.location {
                    Some(Location::Devices) => "icons/devices.svg",
                    Some(Location::CoreTerminal { .. }) => "icons/terminal.svg",
                    _ => GLOBE,
                };
                let mark = Mark::Icon(icon);
                let base = div()
                    .id(SharedString::from(format!("browser-tab-{id}")))
                    .debug_selector(move || slot.selector(&format!("browser-tab-{id}")));
                let face = TabFace {
                    card: self.replaces_tooltip(&CardTab::Page(id), slot.id, cx),
                    label: tab_label(&super::super::drawn_label(&tab)).into(),
                    mark,
                    zoomed: false,
                    muted: false,
                    probe: Probe::Page(id),
                    // Split, the page closes in its group alone.
                    close: Some(Box::new(cx.listener(move |this, _, window, cx| {
                        this.close_strip_tab(Pick::Page(id), window, cx);
                    }))),
                };
                // A herdr-core tab has the menu a Herdr tab has.
                let core = matches!(tab.location, Some(Location::CoreTerminal { .. }));
                let tab = layout
                    .tab(
                        base,
                        face,
                        self.tab_state(shown == Some(id), slot.id),
                        faces,
                    )
                    .map(|tab| self.grow_tab(tab, slot.id, &Pick::Page(id)))
                    .when(core, |tab| {
                        tab.on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                                cx.stop_propagation();
                                this.open_core_menu(
                                    crate::core_terminals::menu::Target::Tab(id),
                                    event.position,
                                    window,
                                    cx,
                                );
                                this.menu.opening_right_click =
                                    this.menu.page == Some(crate::menu::Page::CoreMenu);
                            }),
                        )
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.show_browser_tab_in(Some(slot.id), id, window, cx);
                    }));
                (id, tab)
            })
            .collect()
    }
}
