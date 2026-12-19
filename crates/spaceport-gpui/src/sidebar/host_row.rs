//! The host header row of the spaces list, and the copy of it pinned over the
//! top of a scrolled list.

use super::{
    HOST_ARROW_WIDTH, STATUS_WIDTH,
    cell::RowState,
    label_text,
    layout::SidebarLook,
    line_height,
    row::removing_dot,
    scaled,
    sticky::{self, HostHeader},
    wash,
};
use crate::direction::Logical;
use crate::endpoint::origin::describe;
use crate::{SpaceportWindow, endpoint::Endpoint};
use gpui::{prelude::*, *};
use spaceport_sidebar::origin::Origin;

/// Where the device runs and how it is reached, named again by its tooltip.
fn origin_mark(
    (origin, tooltip): (Origin, String),
    id: String,
    size: f32,
    color: u32,
    theme: &crate::config::Theme,
) -> Stateful<Div> {
    let text = SharedString::from(tooltip);
    let (foreground, surface) = (theme.foreground, theme.surface);
    div()
        .id(SharedString::from(id.clone()))
        .debug_selector(move || id.clone())
        .size(px(size))
        .flex_none()
        .child(svg().path(origin.icon()).size_full().text_color(rgb(color)))
        .tooltip(move |_, cx| {
            cx.new(|_| crate::hint::Hint {
                text: text.clone(),
                foreground,
                surface,
            })
            .into()
        })
}

fn device_dot(key: String, dot: f32, live: bool, theme: &crate::config::Theme) -> Div {
    div()
        .debug_selector(move || key.clone())
        .size(px(dot))
        .flex_none()
        .rounded_full()
        .bg(rgb(if live {
            crate::menu::online(theme)
        } else {
            theme.muted
        }))
}

impl SpaceportWindow {
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(super) fn rex_device_header(
        &self,
        name: &str,
        monitor: &crate::rex::Monitor,
        look: SidebarLook,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let font = &self.config.sidebar;
        let theme = &self.theme;
        let connected = monitor.session.health() == crate::rex::Health::Live;
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        let (title, origin, detail) = crate::menu::devices::RexDevices::header(name, cx);
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        let (title, origin, detail) = (name.to_owned(), Origin::Ssh, describe(Origin::Ssh));
        let target = name.to_owned();
        let toggle = target.clone();
        let id = SharedString::from(format!("rex-device-header-{target}"));
        let row = div()
            .id(id.clone())
            .debug_selector(move || id.to_string())
            .role(Role::ListItem)
            .aria_label(super::accessibility::device_name(
                &format!("{title} · {detail}"),
                connected,
                None,
                false,
                None,
            ))
            .aria_selected(monitor.shows(self.window_id))
            .h(px(line_height(font)
                + 2. * look.density.host_padding()
                + look.chrome_height()))
            .flex_none()
            .relative()
            .row()
            .items_center()
            .ps(px(look.content_x() + look.group_indent))
            .pe(px(look.content_x()))
            .gap(px(look.density.host_gap()))
            .text_color(rgb(theme.foreground))
            .cursor_pointer()
            .child(
                div()
                    .w(px(scaled(font, HOST_ARROW_WIDTH)))
                    .flex_none()
                    .child(label_text(if monitor.collapsed {
                        crate::direction::glyph("▸")
                    } else {
                        "▾"
                    })),
            )
            .when(
                self.config.show_device_icons && self.config.layout.mode.device_icons(),
                |row| {
                    row.child(origin_mark(
                        (origin, detail),
                        format!("rex-host-origin-{name}"),
                        (font.size * 0.9).round(),
                        theme.subtext(),
                        theme,
                    ))
                },
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(label_text(&title)),
            )
            .child(device_dot(
                format!("rex-host-status-{name}"),
                scaled(font, STATUS_WIDTH),
                connected,
                theme,
            ))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_rex_host(&target, cx)
            }));
        let row = super::accessibility::expandable(
            row,
            !monitor.collapsed,
            cx.entity().downgrade(),
            move |this, _, cx| this.toggle_rex_host(&toggle, cx),
        );
        self.chrome_stop(crate::window::chrome_focus::Region::Sidebar, row)
    }

    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    fn toggle_rex_host(&self, target: &str, cx: &mut Context<Self>) {
        if let Some(m) = crate::rex::Monitor::find_mut(Some(target), cx) {
            m.collapsed = !m.collapsed;
            cx.notify();
        }
    }

    /// A host's header row. `pinned` draws the copy that sits over the list
    /// instead of the one inside it: the same row under `sticky-` ids, so the
    /// two never share element state, with an opaque background for the rows
    /// scrolling beneath it.
    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 223 lines")]
    pub(super) fn host_row(
        &self,
        endpoint: &Endpoint,
        selected: bool,
        look: SidebarLook,
        width: f32,
        pinned: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let font = &self.config.sidebar;
        let theme = &self.theme;
        let layout = look.density;
        let content_x = look.content_x();
        let host_gap = layout.host_gap();
        // The label yields room to the arrow and to the trailing status dot,
        // which grow with the font as the label does.
        let (arrow_width, dot) = (scaled(font, HOST_ARROW_WIDTH), scaled(font, STATUS_WIDTH));
        let host_label_width =
            (look.content_width(width) - look.group_indent - arrow_width - 2. * host_gap - dot)
                .max(0.);
        let prefix = if pinned { "sticky-" } else { "" };
        let endpoint_id = endpoint.id.clone();
        let collapse_id = endpoint_id.clone();
        let name_fold_id = endpoint_id.clone();
        let select_id = endpoint_id.clone();
        let menu_id = endpoint_id.clone();
        let removing = self.device_removing(endpoint);
        let endpoint_collapsed = endpoint.collapsed;
        let endpoint_label = endpoint.label.clone();
        let connected = endpoint.live().status.is_connected();
        // The Devices layout counts the agents listed under the header.
        let working = (!self.config.layout.mode.lists_workspaces())
            .then(|| self.working_summary(endpoint))
            .flatten();
        let working_width = working.as_ref().map_or(0., |text| {
            text.chars().count() as f32 * super::metrics::glyph_width(font) + host_gap
        });
        // The host's load takes its room from the label too, and says nothing
        // while the host has reported nothing.
        let load = self
            .config
            .show_host_load
            .then(|| {
                spaceport_remote::Host::of(&endpoint.connection.target)
                    .and_then(|host| self.host_load.get(&host))
            })
            .flatten()
            .and_then(|load| crate::host_load::summary(load, theme));
        let load_width = load.as_ref().map_or(0., |load| {
            // The row paints this text at 0.85 of the label size, so it is
            // budgeted at that size too; reserving full-width glyphs would
            // truncate labels that still had room.
            load.text.chars().count() as f32 * (super::metrics::glyph_width(font) * 0.85) + host_gap
        });
        // A muted device keeps its mark while offline, when it has no snapshot.
        let muted =
            crate::notification_mutes::Mutes::any(cx).is_some_and(|mutes| mutes.host(&endpoint.id));
        let muted_size = (line_height(font) * 0.75).round();
        // The removal pulse, the count and the mute mark take
        // their room from the label, not from the status.
        let label_width = (host_label_width
            - if removing { dot + host_gap } else { 0. }
            - if muted { muted_size + host_gap } else { 0. }
            - working_width
            - load_width)
            .max(0.);
        // The layout decides whether headers have a mark; the setting turns it off.
        let origin = (self.config.show_device_icons && self.config.layout.mode.device_icons())
            .then(|| Origin::of(&endpoint.connection.target));
        let icon_size = (font.size * 0.9).round();
        let icon_room = origin.map_or(0., |_| icon_size + host_gap);
        let label_width = (label_width - icon_room).max(0.);
        div()
            .id(SharedString::from(format!("{prefix}host-{endpoint_id}")))
            .debug_selector(|| format!("{prefix}host-{endpoint_id}"))
            // The pinned copy repeats the header it covers, which stays listed.
            .when(!pinned, |row| {
                let endpoint = endpoint_id.clone();
                let row = row
                    .role(Role::ListItem)
                    .aria_label(super::accessibility::device_name(
                        &endpoint_label,
                        connected,
                        working.as_deref(),
                        muted,
                        load.as_ref().map(|load| load.text.as_ref()),
                    ))
                    .aria_selected(selected)
                    .map(|control| {
                        self.chrome_stop(crate::window::chrome_focus::Region::Sidebar, control)
                    });
                super::accessibility::expandable(
                    row,
                    !endpoint_collapsed,
                    cx.entity().downgrade(),
                    move |this, _, cx| this.toggle_device(&endpoint, cx),
                )
            })
            .h(px(line_height(font)
                + 2. * layout.host_padding()
                + look.chrome_height()))
            .flex_none()
            .relative()
            .flex()
            .flex_col()
            .justify_center()
            .ps(px(content_x + look.group_indent))
            .pe(px(content_x))
            // Rows scrolling underneath show through anything translucent, so
            // the copy paints the sidebar's own background. It stops hover and
            // clicks reaching those rows but not the wheel, which must keep
            // scrolling the list while the pointer rests on the pinned header.
            .when(pinned, |row| {
                row.bg(rgb(theme.sidebar_background()))
                    .block_mouse_except_scroll()
            })
            // The host's colour wash goes with its highlight, on the pinned
            // copy too, so the header keeps its colour while it scrolls.
            // Hosts mark selection only; they do not join the rows'
            // hover group.
            // A carried header is a card lifted over the headers it passes.
            .map(|row| {
                let mark = wash::HostMark::resolve(
                    &self.config.sidebar_style,
                    &endpoint.label,
                    selected,
                    theme,
                );
                let key = format!("{prefix}host-{endpoint_id}");
                if !pinned
                    && self
                        .device_drag
                        .as_ref()
                        .is_some_and(|drag| drag.carries(&endpoint.id))
                {
                    mark.apply(row, &key, &look).child(look.lifted(
                        &format!("host-{endpoint_id}"),
                        selected,
                        theme,
                    ))
                } else {
                    let layer = look.highlight(
                        &key,
                        RowState {
                            selected,
                            ..RowState::default()
                        },
                        theme,
                    );
                    look.washed(row, &key, mark, layer)
                }
            })
            .text_color(rgb(if endpoint.enabled() {
                theme.foreground
            } else {
                theme.muted
            }))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    this.open_host_menu(&menu_id, event.position, window, cx);
                    this.menu.opening_right_click = this.menu.page == Some(crate::menu::Page::Host);
                }),
            )
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(px(host_gap))
                    .child(
                        div()
                            .id(SharedString::from(format!(
                                "{prefix}collapse-host-{endpoint_id}"
                            )))
                            .when(pinned, |arrow| {
                                arrow.debug_selector(|| {
                                    format!("{prefix}collapse-host-{endpoint_id}")
                                })
                            })
                            .w(px(arrow_width))
                            .flex_none()
                            .map(|arrow| {
                                #[cfg(all(feature = "integration-test", target_os = "macos"))]
                                let arrow = arrow
                                    .relative()
                                    .child(super::native_tests::host_arrow(endpoint_id.clone()));
                                arrow
                            })
                            .child(label_text(if endpoint.collapsed {
                                crate::direction::glyph("\u{25b8}")
                            } else {
                                "\u{25be}"
                            }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.toggle_device(&collapse_id, cx);
                            })),
                    )
                    .when_some(origin, |row, origin| {
                        row.child(origin_mark(
                            (origin, describe(origin)),
                            format!("{prefix}host-origin-{endpoint_id}"),
                            icon_size,
                            if endpoint.enabled() {
                                theme.subtext()
                            } else {
                                theme.muted
                            },
                            theme,
                        ))
                    })
                    .when(removing, |row| {
                        row.child(removing_dot("host-removing", font, theme))
                    })
                    .child(
                        div()
                            .id(SharedString::from(format!(
                                "{prefix}host-label-{endpoint_id}"
                            )))
                            .debug_selector(|| format!("{prefix}host-label-{endpoint_id}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.toggle_device(&name_fold_id, cx);
                            }))
                            // As with workspace labels, avoid zero-basis text measurement.
                            .w(px(label_width))
                            .flex_none()
                            .overflow_hidden()
                            .child(
                                div()
                                    .w(px(label_width))
                                    .truncate()
                                    .child(label_text(&endpoint.label)),
                            ),
                    )
                    .when_some(working, |row, text| {
                        row.child(
                            div()
                                .debug_selector(|| format!("{prefix}host-working-{endpoint_id}"))
                                .flex_none()
                                .text_color(rgb(theme.muted))
                                .child(text),
                        )
                    })
                    .when(muted, |row| {
                        row.child(
                            crate::icons::muted(theme, muted_size)
                                .debug_selector(|| format!("{prefix}host-muted-{endpoint_id}")),
                        )
                    })
                    .when_some(load, |row, load| {
                        let load_id = endpoint_id.clone();
                        row.child(
                            div()
                                .debug_selector(move || format!("{prefix}host-load-{load_id}"))
                                .flex_none()
                                .text_size(px((font.size * 0.85).round()))
                                .text_color(rgb(load.color))
                                .child(load.text),
                        )
                    })
                    .child(device_dot(
                        format!("{prefix}host-status-{endpoint_id}"),
                        dot,
                        endpoint.live().status.is_connected(),
                        theme,
                    )),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                // A refusal shows in the status bar; a click has nothing
                // else to say.
                let _ = this.select_endpoint(&select_id, cx);
                window.focus(&this.focus, cx);
            }))
    }

    /// Folds or unfolds a device's header, from its arrow or a screen reader.
    fn toggle_device(&mut self, endpoint_id: &str, cx: &mut Context<Self>) {
        if let Some(endpoint) = self.endpoints.iter_mut().find(|e| e.id == endpoint_id) {
            endpoint.collapsed = !endpoint.collapsed;
        }
        cx.notify();
    }

    /// Folds or unfolds a repository's linked worktrees on one device.
    pub(super) fn toggle_repository(
        &mut self,
        endpoint_id: &str,
        key: &String,
        cx: &mut Context<Self>,
    ) {
        let Some(endpoint) = self.endpoints.iter_mut().find(|e| e.id == endpoint_id) else {
            return;
        };
        let collapsed = &mut endpoint.collapsed_repos;
        if !collapsed.remove(key) {
            collapsed.insert(key.clone());
        }
        // The chrome file belongs to this window's own host, so only its
        // folds are the ones another run reads back.
        if self.endpoints.first().map(|own| own.id.as_str()) == Some(endpoint_id) {
            self.save_chrome();
        }
        cx.notify();
    }

    /// `2/5`: a connected host's working agents of all its agents.
    fn working_summary(&self, endpoint: &Endpoint) -> Option<String> {
        let index = self.endpoints.iter().position(|e| e.id == endpoint.id)?;
        let live = self.live_of(index);
        let tally =
            crate::devices_overview::online_tally(endpoint, live, &self.devices_overview.core)?;
        Some(format!("{}/{}", tally.working, tally.total()))
    }

    /// Each host header the spaces list last laid out, at its current scroll
    /// offset. `rows` pairs each host's endpoint index with its header's child
    /// position in the list. Positions come from the previous frame's layout,
    /// as the handle reports them, so there are none until a frame has
    /// measured the list.
    pub(super) fn host_headers(&self, rows: &[(usize, usize)]) -> Vec<HostHeader> {
        let scroll = &self.sidebar_scroll[0];
        if scroll.bounds().size.height <= px(0.) {
            return Vec::new();
        }
        let list_top = scroll.bounds().top();
        let offset = scroll.offset().y;
        rows.iter()
            .filter_map(|&(host, child)| {
                let bounds = scroll.bounds_for_item(child)?;
                Some(HostHeader {
                    host,
                    top: f32::from(bounds.top() + offset - list_top),
                    height: f32::from(bounds.size.height),
                })
            })
            .collect()
    }

    /// The copy of `pinned`'s header held over the top of the spaces list.
    pub(super) fn pinned_host_row(
        &self,
        pinned: HostHeader,
        look: SidebarLook,
        width: f32,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let endpoint = self.endpoints.get(pinned.host)?;
        let row = self.host_row(
            endpoint,
            pinned.host == self.selected_endpoint,
            look,
            width,
            true,
            cx,
        );
        Some(
            row.absolute()
                .top(px(pinned.top))
                .inset_s(px(0.))
                .inset_e(px(0.)),
        )
    }

    /// Moves the spaces list down when `row`, revealed last frame, landed
    /// under the pinned header: GPUI reveals a row from above at the list's
    /// top edge, which the pinned header covers. Returns whether it moved.
    pub(super) fn uncover_revealed(&self, row: usize, headers: &[HostHeader]) -> bool {
        let scroll = &self.sidebar_scroll[0];
        let Some(bounds) = scroll.bounds_for_item(row) else {
            return false;
        };
        let offset = scroll.offset();
        let top = f32::from(bounds.top() + offset.y - scroll.bounds().top());
        let down = sticky::cover(headers) - top;
        if down <= 0. {
            return false;
        }
        scroll.set_offset(point(offset.x, (offset.y + px(down)).min(px(0.))));
        true
    }
}

impl SpaceportWindow {
    /// Whether `endpoint` is being removed from the sidebar.
    pub(crate) fn device_removing(&self, endpoint: &Endpoint) -> bool {
        self.menu.removing_devices.contains(&endpoint.id)
    }
}
