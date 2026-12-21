// ABOUTME: Draws the open Briefing roster across the GPUI window's body.
// ABOUTME: Opens it for a chosen agent's stable key and leaves only for its pane.
//! The Briefing surface one window shows while a person reads the roster:
//! one endpoint's reading drawn as the rows they choose a session from, with
//! each row's observation age, and the one explicit step from the chosen row to
//! its existing terminal.
//!
//! It is opened from an agent row of the sidebar when the saved entry choice
//! asks for Briefing, and only while this build draws it
//! ([`BRIEFING_DRAWN`](crate::agent_entry::BRIEFING_DRAWN)). Opening it keeps
//! the session the person picked by its stable key
//! ([`Selection::of_pane`](crate::briefing::selection::Selection::of_pane)),
//! replaces no view and asks no daemon: the sidebar stays the agent list, so
//! the roster is not repeated as a second permanent list and the window gains
//! no second home. Escape or the close control returns to the terminal the
//! surface covered, with no focus request.
//!
//! Picking a roster row selects that session by its stable key and nothing
//! else; it never opens its terminal, so a keyboard user can move among rows
//! without leaving Briefing. The Terminal control is the one separate target:
//! it resolves the selected key against the reading in hand
//! ([`Endpoint::briefing_open_selection`](crate::endpoint::Endpoint::briefing_open_selection)),
//! refuses a key the reading no longer names exactly once, and dispatches the
//! verified pane through the window's existing navigation
//! ([`SpaceportWindow::navigate_endpoint`](crate::SpaceportWindow::navigate_endpoint)).
//! Nothing here focuses a pane without that explicit act, writes terminal input,
//! replays a command, spawns a process or marks anything reviewed; the detail of
//! a chosen row belongs to the visit slice (#758).

use super::{
    list::{Chosen, List},
    open::Refusal as OpenRefusal,
    roster_list::{RosterList, RosterLook},
    selection::Selection,
};
use crate::{
    NavigationTarget, SpaceportWindow,
    config::{FontConfig, Theme, corners},
    fonts::StyledFont,
    i18n::fl,
};
use gpui::{prelude::*, *};

/// The Briefing surface one window has open: the endpoint whose roster it
/// draws, the one row it holds selected, and the list identity its rows keep.
pub(crate) struct BriefingSurface {
    /// The catalog ID of the endpoint whose reading this surface draws.
    endpoint: String,
    /// The session the person selected, kept by its stable key; `None` until a
    /// row of this reading is chosen.
    selection: Option<Selection>,
    /// The row identity the roster list keeps between frames.
    roster_list: RosterList,
    /// What holds the keyboard while Briefing covers the terminal, so the
    /// window's own keys reach this surface and not the hidden pane.
    focus: FocusHandle,
    /// Why the last Terminal action opened no pane, stated beside the rows.
    notice: Option<Notice>,
    /// The clock a test draws ages at, so no row reads the wall clock.
    #[cfg(test)]
    clock_ms: Option<u64>,
}

/// Why the open surface states that the chosen row opened no terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Notice {
    /// The verified open refused the selected row for the reason it gives.
    Refused(OpenRefusal),
    /// The window could not ask its host to focus the pane now, as while a
    /// dialog owns the window or the host could not be selected.
    Blocked,
}

impl BriefingSurface {
    /// The surface for `endpoint`, holding no selection until one is chosen.
    fn new(endpoint: String, focus: FocusHandle) -> Self {
        Self {
            endpoint,
            selection: None,
            roster_list: RosterList::default(),
            focus,
            notice: None,
            #[cfg(test)]
            clock_ms: None,
        }
    }

    /// The time this surface words its rows' ages at.
    fn now_ms(&self) -> u64 {
        #[cfg(test)]
        if let Some(ms) = self.clock_ms {
            return ms;
        }
        spaceport_client::agent_idle::now_ms()
    }
}

impl SpaceportWindow {
    /// Opens the Briefing surface for the agent Herdr pane `pane` of `endpoint`,
    /// selecting that session by its stable key when this endpoint's reading
    /// names it.
    ///
    /// Opening is a read: the endpoint is neither focused nor reconnected, no
    /// snapshot is taken, no terminal input is written and no navigation is
    /// queued. A pane the reading does not name exactly once leaves the
    /// surface with no selection, so the roster states what the reading holds
    /// instead of choosing a substitute row.
    pub(crate) fn open_briefing(
        &mut self,
        endpoint: &str,
        pane: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A dialog owns the window's attention, so no surface opens under it.
        if self.menu.page.is_some() {
            return;
        }
        let focus = self.prepare_briefing(endpoint, pane, cx);
        // The surface takes the keyboard from every chrome region, so its own
        // keys move among its rows and close it instead of the sidebar's.
        self.chrome_region = None;
        if let Some(focus) = focus {
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    /// Opens the Briefing surface for the agent Herdr pane `pane` of `endpoint`
    /// without moving the keyboard, and answers the focus handle it draws with.
    fn prepare_briefing(
        &mut self,
        endpoint: &str,
        pane: &str,
        cx: &mut Context<Self>,
    ) -> Option<FocusHandle> {
        let index = self.endpoints.iter().position(|each| each.id == endpoint)?;
        let selection = self.endpoints[index].briefing_selection(pane).ok();
        let reuse = self
            .briefing_surface
            .as_ref()
            .is_some_and(|surface| surface.endpoint == endpoint);
        if !reuse {
            self.briefing_surface =
                Some(BriefingSurface::new(endpoint.to_owned(), cx.focus_handle()));
        }
        self.briefing_surface.as_mut().map(|surface| {
            surface.selection = selection;
            surface.notice = None;
            surface.focus.clone()
        })
    }

    /// Opens the Briefing surface for a native capture fixture, without moving
    /// the window's keyboard.
    #[cfg(all(feature = "integration-test", target_os = "macos"))]
    pub(crate) fn open_briefing_for_capture(
        &mut self,
        endpoint: &str,
        pane: &str,
        cx: &mut Context<Self>,
    ) {
        let _ = self.prepare_briefing(endpoint, pane, cx);
        self.chrome_region = None;
        cx.notify();
    }

    /// Keeps `selection` as the one row of the open Briefing surface.
    fn select_briefing_row(&mut self, selection: Selection) {
        if let Some(surface) = &mut self.briefing_surface {
            surface.selection = Some(selection);
            surface.notice = None;
        }
    }

    /// Closes the Briefing surface and returns the keyboard to the terminal it
    /// covered, without focusing or touching any pane.
    pub(crate) fn close_briefing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.briefing_surface.take().is_none() {
            return;
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// Opens the exact terminal of the row the open Briefing surface holds
    /// selected, through the window's existing navigation.
    ///
    /// A key this endpoint's reading no longer names exactly once, a link that
    /// kept no snapshot to verify the place against, and any other refusal of
    /// the verified open leave the surface open with the refusal stated and
    /// queue no focus request.
    pub(crate) fn open_briefing_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu.page.is_some() {
            if let Some(surface) = &mut self.briefing_surface {
                surface.notice = Some(Notice::Blocked);
            }
            cx.notify();
            return;
        }
        let Some(mut surface) = self.briefing_surface.take() else {
            return;
        };
        let Some(index) = self
            .endpoints
            .iter()
            .position(|each| each.id == surface.endpoint)
        else {
            // The endpoint that read the rows left the catalog, so the surface
            // cannot stand; redraw so no stale frame outlives it.
            cx.notify();
            return;
        };
        let Some(selection) = surface.selection.as_ref() else {
            self.briefing_surface = Some(surface);
            return;
        };
        match self.endpoints[index].briefing_open_selection(selection) {
            Ok(pane) => {
                let endpoint = surface.endpoint.clone();
                if self.navigate_endpoint(&endpoint, NavigationTarget::Pane(&pane), cx) {
                    window.focus(&self.focus, cx);
                    cx.notify();
                } else {
                    surface.notice = Some(Notice::Blocked);
                    self.briefing_surface = Some(surface);
                    cx.notify();
                }
            }
            Err(why) => {
                surface.notice = Some(Notice::Refused(why));
                self.briefing_surface = Some(surface);
                cx.notify();
            }
        }
    }

    /// The keys the open Briefing surface answers: Escape closes it and Tab
    /// moves between its controls. Every other key is left to the window's own
    /// handlers, and the terminal it covers is not drawn to read them.
    fn briefing_surface_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let modifiers = event.keystroke.modifiers;
        match (modifiers, event.keystroke.key.as_str()) {
            (plain, "escape") if plain == Modifiers::default() => {
                self.close_briefing(window, cx);
            }
            (plain, "tab") if plain == Modifiers::default() => {
                window.focus_next(cx);
            }
            (shift, "tab") if shift == Modifiers::shift() => {
                window.focus_prev(cx);
            }
            _ => return,
        }
        cx.stop_propagation();
        window.prevent_default();
    }

    /// Draws the open Briefing surface's ages at `now_ms` in tests, so no row
    /// reads the wall clock.
    #[cfg(test)]
    pub(crate) fn set_briefing_clock_for_test(&mut self, now_ms: u64) {
        if let Some(surface) = &mut self.briefing_surface {
            surface.clock_ms = Some(now_ms);
        }
    }

    /// Draws the open Briefing surface across the window's body, or `None` when
    /// no surface is open or its endpoint left the catalog.
    pub(crate) fn render_briefing_surface(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.briefing_surface.as_ref().is_some_and(|surface| {
            !self
                .endpoints
                .iter()
                .any(|each| each.id == surface.endpoint)
        }) {
            self.briefing_surface = None;
        }
        let Self {
            briefing_surface,
            endpoints,
            theme,
            config,
            ..
        } = self;
        let surface = briefing_surface.as_mut()?;
        let endpoint = endpoints.iter().find(|each| each.id == surface.endpoint)?;
        let now_ms = surface.now_ms();
        let list = endpoint.briefing_list(surface.selection.as_ref(), now_ms);
        let host = endpoint.label.clone();
        let look = RosterLook {
            theme: &*theme,
            ui: &config.ui,
        };
        let roster = surface.roster_list.render(
            &list,
            &look,
            |key| endpoint.briefing_name(key),
            |host: &mut SpaceportWindow, selection, _window, cx| {
                host.select_briefing_row(selection);
                cx.notify();
            },
            cx,
        );
        let chosen = chosen_name(&list, endpoint);
        let notice = surface.notice;
        let focus = surface.focus.clone();
        let controls = briefing_controls(theme, &host, chosen, cx);
        let mut body = div()
            .id("briefing-surface")
            .debug_selector(|| "briefing-surface".into())
            .track_focus(&focus)
            .role(Role::Group)
            .aria_label(fl!("briefing-surface-label", host = host.clone()))
            .on_key_down(cx.listener(Self::briefing_surface_key))
            .flex()
            .flex_col()
            .size_full()
            .min_w_0()
            .min_h_0()
            .bg(rgb(theme.background))
            .text_color(rgb(theme.foreground))
            .text_font(&config.ui)
            .text_size(px(config.ui.size))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(16.))
                    .py(px(10.))
                    .border_b_1()
                    .border_color(rgb(theme.active))
                    .child(
                        div()
                            .text_size(px(config.ui.size + 3.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(fl!("briefing-surface-title")),
                    )
                    .child(div().text_color(rgb(theme.muted)).child(host))
                    .child(div().flex_1())
                    .child(controls),
            );
        if let Some(why) = notice {
            body = body.child(statement(theme, &config.ui, why));
        }
        Some(
            body.child(
                div()
                    .id("briefing-roster-scroll")
                    .debug_selector(|| "briefing-roster-scroll".into())
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(8.))
                    .py(px(6.))
                    .child(roster),
            )
            .into_any_element(),
        )
    }
}

/// The surface's explicit controls: Terminal for a chosen row and the close
/// control that returns to the terminal.
fn briefing_controls(
    theme: &Theme,
    host: &str,
    chosen: Option<String>,
    cx: &mut Context<SpaceportWindow>,
) -> Div {
    let mut controls = div().flex().items_center().gap(px(8.));
    if let Some(name) = chosen {
        let named = if name.is_empty() {
            fl!("briefing-row-unnamed")
        } else {
            name
        };
        let ring = spaceport_widgets::focus::ring(theme);
        controls = controls.child(
            div()
                .id("briefing-terminal")
                .debug_selector(|| "briefing-terminal".into())
                .role(Role::Button)
                .aria_label(fl!("briefing-terminal-label", name = named, host = host))
                .tab_index(0)
                .focus_visible(move |style| style.shadow(ring.clone()))
                .flex()
                .items_center()
                .px(px(10.))
                .py(px(5.))
                .rounded(px(corners::CONTROL))
                .bg(rgb(theme.primary_wash()))
                .cursor_pointer()
                .hover(|button| button.bg(rgb(theme.active)))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_briefing_terminal(window, cx);
                }))
                .child(fl!("briefing-terminal")),
        );
    }
    let ring = spaceport_widgets::focus::ring(theme);
    controls.child(
        div()
            .id("briefing-close")
            .debug_selector(|| "briefing-close".into())
            .role(Role::Button)
            .aria_label(fl!("briefing-surface-close"))
            .tab_index(0)
            .focus_visible(move |style| style.shadow(ring.clone()))
            .flex()
            .items_center()
            .px(px(10.))
            .py(px(5.))
            .rounded(px(corners::CONTROL))
            .bg(rgb(theme.active))
            .cursor_pointer()
            .hover(|button| button.bg(rgb(theme.muted)))
            .on_click(cx.listener(|this, _, window, cx| this.close_briefing(window, cx)))
            .child(fl!("briefing-surface-close")),
    )
}

/// The row name of the one chosen entry of `list`, or `None` while no row is
/// the person's.
fn chosen_name(list: &List, endpoint: &crate::endpoint::Endpoint) -> Option<String> {
    let List::Read {
        chosen: Chosen::Row,
        entries,
        ..
    } = list
    else {
        return None;
    };
    entries
        .iter()
        .find(|entry| entry.chosen())
        .map(|entry| endpoint.briefing_name(entry.key()))
}

/// Why the selected row opened no terminal, in the list's own words for each
/// case.
fn open_refusal_text(why: Notice) -> String {
    match why {
        Notice::Blocked => fl!("briefing-open-blocked"),
        Notice::Refused(OpenRefusal::Unread) => fl!("briefing-open-unread"),
        Notice::Refused(OpenRefusal::Unlisted) => fl!("briefing-open-unlisted"),
        Notice::Refused(OpenRefusal::Ambiguous) => fl!("briefing-open-ambiguous"),
        Notice::Refused(OpenRefusal::Unverified) => fl!("briefing-open-unverified"),
        Notice::Refused(OpenRefusal::Elsewhere) => fl!("briefing-open-elsewhere"),
        Notice::Refused(OpenRefusal::Missing(_)) => fl!("briefing-open-missing"),
        Notice::Refused(OpenRefusal::Context) => fl!("briefing-open-context"),
    }
}

/// A sentence the surface states beside its rows.
fn statement(theme: &Theme, ui: &FontConfig, why: Notice) -> Stateful<Div> {
    let text = open_refusal_text(why);
    div()
        .id("briefing-surface-notice")
        .debug_selector(|| "briefing-surface-notice".into())
        .role(Role::Label)
        .aria_label(text.clone())
        .px(px(16.))
        .py(px(6.))
        .text_size(px(ui.size - 1.))
        .text_color(rgb(theme.subtext()))
        .child(text)
}
