// ABOUTME: Draws a tab's card and its rows, in a hovering card or the keyboard's menu.
// ABOUTME: Names each row for a screen reader with everything it shows.
use super::{OpenCard, PaneRow};
use crate::{
    SpaceportWindow,
    config::{Theme, corners, mix},
    direction::Logical,
    fonts::StyledFont,
    i18n::fl,
    sidebar::Indicators,
};
use gpui::{prelude::*, *};
use spaceport_client::protocol::AgentStatus;

/// The card's width where the window has the room.
const WIDTH: f32 = 340.;
/// The space it keeps from the window's edges.
const MARGIN: f32 = 8.;
/// The gap between a tab and its card.
const GAP: f32 = 4.;
/// The most of the window's height the rows take before they scroll.
const MAX_HEIGHT: f32 = 0.7;
const ICON: f32 = 13.;

impl SpaceportWindow {
    /// The hovering card, over everything but the menus.
    pub(in crate::window) fn render_tab_card(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let open = self
            .tab_cards
            .open
            .as_ref()
            .filter(|_| self.menu.page.is_none())?;
        let viewport = window.viewport_size();
        let (position, corner) = match self.tab_card_rises() {
            true => (
                open.spot.origin - point(px(0.), px(GAP)),
                Anchor::BottomLeft,
            ),
            false => (
                open.spot.bottom_left() + point(px(0.), px(GAP)),
                Anchor::TopLeft,
            ),
        };
        let drawn = self.tab_cards.bounds.clone();
        let card = div()
            .id("tab-card")
            .debug_selector(|| "tab-card".into())
            .role(Role::Group)
            .aria_label(fl!("tab-card-label", tab = open.contents.title.as_str()))
            .occlude()
            .w(px(WIDTH).min((viewport.width - px(2. * MARGIN)).max(px(0.))))
            .rounded(px(corners::PANEL))
            .border_1()
            .border_color(rgb(mix(self.theme.surface, self.theme.foreground, 14)))
            .shadow_lg()
            .bg(rgb(self.theme.surface))
            .text_color(rgb(self.theme.foreground))
            .text_font(&self.config.ui)
            .text_size(px(self.config.ui.size))
            .line_height(px(self.config.ui.line_height()))
            .p(px(5.))
            .child(self.tab_card_rows(open, false, window, cx))
            .child(
                canvas(move |bounds, _, _| drawn.set(Some(bounds)), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            );
        Some(
            deferred(
                anchored()
                    .position(position)
                    .anchor(corner)
                    .snap_to_window_with_margin(px(MARGIN))
                    // One ID for every tab's card, so moving along the strip
                    // does not fade each in anew.
                    .child(crate::motion::pop_in(card, "tab-card-in")),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }

    /// The rows as the keyboard's menu lists them.
    pub(crate) fn render_tab_panes(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        match &self.tab_cards.open {
            Some(open) => self.tab_card_rows(open, true, window, cx),
            None => div(),
        }
    }

    fn tab_card_rows(
        &self,
        open: &OpenCard,
        menu: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let light = matches!(
            window.appearance(),
            WindowAppearance::Light | WindowAppearance::VibrantLight
        );
        let indicators = Indicators::new(
            self.settings.shared.as_ref(),
            self.config.status_icons,
            self.config.edge_rail,
            light,
            &self.theme,
        );
        div()
            .flex()
            .flex_col()
            // The title is on the tab, but a narrow or icon-only tab cuts it.
            .child(
                div()
                    .debug_selector(|| "tab-card-title".into())
                    .px(px(8.))
                    .py(px(4.))
                    .truncate()
                    .text_color(rgb(self.theme.muted))
                    .child(open.contents.title.clone()),
            )
            .when(open.contents.lost, |card| {
                card.child(
                    div()
                        .debug_selector(|| "tab-card-lost".into())
                        .px(px(8.))
                        .pb(px(4.))
                        .text_color(rgb(self.theme.ink(self.theme.palette[3])))
                        .child(fl!("tab-card-lost")),
                )
            })
            // Only the rows scroll, so the card's own frame stays put for the
            // pointer to be read against.
            .child(
                div()
                    .id("tab-card-rows")
                    .debug_selector(|| "tab-card-rows".into())
                    .flex()
                    .flex_col()
                    .max_h(window.viewport_size().height * MAX_HEIGHT)
                    .overflow_y_scroll()
                    .track_scroll(&self.tab_cards.scroll)
                    .children(open.contents.rows.iter().enumerate().map(|(index, row)| {
                        let selected = menu && open.selected == index;
                        self.tab_card_row(index, row, indicators, selected)
                            .when(menu, |row| row.role(Role::MenuItem))
                            .when(!menu, |row| row.role(Role::Button))
                            .when(menu, |row| {
                                row.on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                    if *hovered && let Some(open) = &mut this.tab_cards.open {
                                        open.selected = index;
                                        cx.notify();
                                    }
                                }))
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.open_card_row(index, window, cx);
                            }))
                    })),
            )
    }

    fn tab_card_row(
        &self,
        index: usize,
        row: &PaneRow,
        indicators: Indicators,
        selected: bool,
    ) -> Stateful<Div> {
        let theme = &self.theme;
        let wash = theme.active;
        let word = match row.closed {
            true => Some(fl!("tab-card-closed")),
            false => row.word.clone(),
        };
        let color = match row.closed || row.status == AgentStatus::Unknown {
            true => theme.muted,
            false => indicators.color(row.status),
        };
        div()
            .id(("tab-card-row", index))
            .debug_selector(move || format!("tab-card-row-{index}"))
            .aria_label(spoken(row, word.as_deref()))
            .flex_none()
            .px(px(8.))
            .py(px(5.))
            .rounded(px(corners::CONTROL))
            .cursor_pointer()
            .when(selected, |row| row.bg(rgb(wash)).aria_selected(true))
            .hover(move |style| style.bg(rgb(wash)))
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(px(7.))
                    .child(program_icon(row, theme))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::BOLD)
                            .child(row.program.clone()),
                    )
                    .children(word.map(|word| {
                        div()
                            .flex_none()
                            .max_w(relative(0.5))
                            .truncate()
                            .text_color(rgb(color))
                            .child(word)
                    })),
            )
            .children(row.message.clone().map(|message| {
                div()
                    .debug_selector(move || format!("tab-card-message-{index}"))
                    .pl(px(ICON + 7.))
                    // What a blocked pane asks is the reason to go there.
                    .map(|line| match row.urgent {
                        true => line.line_clamp(2),
                        false => line.truncate(),
                    })
                    .child(message)
            }))
            .children(row.folder.clone().map(|folder| {
                div()
                    .debug_selector(move || format!("tab-card-folder-{index}"))
                    .pl(px(ICON + 7.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis_start()
                    .text_color(rgb(theme.muted))
                    .child(folder)
            }))
    }
}

fn program_icon(row: &PaneRow, theme: &Theme) -> AnyElement {
    crate::icons::icon(row.icon, ICON, theme.foreground)
}

/// Everything a row shows, for a screen reader.
fn spoken(row: &PaneRow, word: Option<&str>) -> String {
    [
        Some(row.program.as_str()),
        word,
        row.message.as_deref(),
        row.folder.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(&fl!("sidebar-spoken-separator"))
}
