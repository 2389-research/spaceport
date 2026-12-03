//! The process pages' paint: the list of a pane's processes with its totals,
//! and the confirmation that ends the chosen ones. Both menus' panes draw the
//! same page, so it reads the list's own state and never the menu it came
//! from.

use super::{PaneProcesses, cpu_text, memory_text};
use crate::SpaceportWindow;
use crate::direction::Logical;
use crate::i18n::fl;
use gpui::{prelude::*, *};

impl SpaceportWindow {
    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 187 lines")]
    pub(super) fn render_pane_processes(
        &self,
        processes: &PaneProcesses,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = &self.theme;
        let muted = rgb(theme.muted);
        let title = if processes.name.is_empty() {
            fl!("pane-menu-processes-title")
        } else {
            fl!("pane-menu-processes-in", pane = processes.name.as_str())
        };
        let mut body = div().p(px(8.)).flex().flex_col().gap(px(8.)).child(
            div()
                .row()
                .items_baseline()
                .gap(px(8.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .when_some(processes.listing.as_ref(), |header, listing| {
                    header.child(
                        div()
                            .debug_selector(|| "pane-processes-total".into())
                            .flex_none()
                            .text_color(muted)
                            .child(fl!(
                                "pane-menu-processes-total",
                                cpu = cpu_text(Some(listing.cpu)),
                                memory = memory_text(listing.memory),
                            )),
                    )
                }),
        );
        let mut list = div()
            .id("pane-processes-list")
            .flex()
            .flex_col()
            .max_h(px(360.))
            .overflow_y_scroll()
            .track_scroll(&processes.scroll);
        match &processes.listing {
            None if processes.error.is_none() => {
                list = list.child(
                    div()
                        .text_color(muted)
                        .child(fl!("pane-menu-processes-listing")),
                );
            }
            None => {}
            Some(listing) => {
                let root = listing.root();
                for (index, row) in listing.rows.iter().enumerate() {
                    let identity = row.entry.identity;
                    let chosen = processes.chosen.contains(&identity);
                    let choosable = Some(identity) != root;
                    list = list.child(
                        div()
                            .id(("pane-process", index))
                            .debug_selector(move || format!("pane-process-{index}"))
                            .min_h(px(self.config.ui.line_height() + 8.))
                            .px(px(6.))
                            .row()
                            .items_center()
                            .gap(px(8.))
                            .rounded(px(crate::config::corners::CONTROL))
                            .when(processes.cursor == Some(index), |row| {
                                row.bg(rgb(theme.active))
                            })
                            .when(choosable, |row| {
                                row.cursor_pointer()
                                    .hover(|row| row.bg(rgb(theme.active)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.toggle_pane_process(identity, cx)
                                    }))
                            })
                            .child(
                                // The pane's own process ends with the pane.
                                div()
                                    .size(px(12.))
                                    .flex_none()
                                    .rounded(px(3.))
                                    .when(choosable, |mark| {
                                        mark.border_1().border_color(if chosen {
                                            crate::menu::danger(theme)
                                        } else {
                                            muted
                                        })
                                    })
                                    .when(chosen, |mark| mark.bg(crate::menu::danger(theme))),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .ps(px(12. * row.depth.min(8) as f32))
                                    .row()
                                    .gap(px(6.))
                                    .overflow_hidden()
                                    .child(div().flex_none().child(row.entry.name.clone()))
                                    .when(row.foreground, |line| {
                                        line.child(
                                            div()
                                                .flex_none()
                                                .text_color(crate::menu::accent(theme))
                                                .child(fl!("pane-menu-processes-foreground")),
                                        )
                                    })
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .text_color(muted)
                                            .child(row.entry.command.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .w(px(44.))
                                    .flex_none()
                                    .text_end()
                                    .text_color(muted)
                                    .child(identity.pid.to_string()),
                            )
                            .child(
                                div()
                                    .w(px(48.))
                                    .flex_none()
                                    .text_end()
                                    .child(cpu_text(row.entry.cpu)),
                            )
                            .child(
                                div()
                                    .w(px(64.))
                                    .flex_none()
                                    .text_end()
                                    .child(memory_text(row.entry.memory)),
                            ),
                    );
                }
                if listing.hidden > 0 {
                    list = list.child(
                        div()
                            .px(px(6.))
                            .text_color(muted)
                            .child(fl!("pane-menu-processes-hidden", count = listing.hidden)),
                    );
                }
            }
        }
        body = body.child(list);
        let status = processes
            .error
            .clone()
            .or_else(|| processes.ending.then(|| fl!("pane-menu-processes-ending")))
            .or_else(|| processes.report.clone());
        let count = processes.chosen.len();
        body.when_some(status, |body, status| {
            body.child(
                div()
                    .debug_selector(|| "pane-processes-status".into())
                    .text_color(muted)
                    .child(status),
            )
        })
        .child(
            div().row().justify_end().child(
                div()
                    .id("pane-processes-end")
                    .debug_selector(|| "pane-processes-end".into())
                    .px(px(12.))
                    .py(px(6.))
                    .rounded(px(crate::config::corners::CONTROL))
                    .when(count > 0 && !processes.ending, |button| {
                        button
                            .bg(rgb(theme.active))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.confirm_pane_processes(cx)))
                    })
                    .when(count == 0 || processes.ending, |button| {
                        button.text_color(muted)
                    })
                    .child(fl!("pane-menu-processes-end", count = count)),
            ),
        )
    }

    pub(super) fn render_kill_processes(
        &self,
        processes: &PaneProcesses,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = &self.theme;
        let count = processes.chosen.len();
        div()
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .text_size(px(self.config.ui.size * 1.35))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(fl!("pane-menu-processes-confirm-title", count = count)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .children(processes.chosen_rows().map(|row| {
                        div()
                            .row()
                            .gap(px(8.))
                            .child(div().flex_none().child(row.entry.name.clone()))
                            .child(div().flex_none().text_color(rgb(theme.muted)).child(fl!(
                                "pane-menu-processes-pid",
                                pid = row.entry.identity.pid
                            )))
                    })),
            )
            .child(
                div()
                    .text_color(rgb(theme.subtext()))
                    .child(fl!("pane-menu-processes-confirm-note")),
            )
            .child(
                div()
                    .row()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        div()
                            .id("pane-processes-cancel")
                            .debug_selector(|| "pane-processes-cancel".into())
                            .px(px(12.))
                            .py(px(6.))
                            .rounded(px(crate::config::corners::CONTROL))
                            .border_1()
                            .border_color(rgb(theme.active))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(theme.active)))
                            .child(fl!("pane-menu-processes-cancel"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.leave_kill_confirmation();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("pane-processes-confirm")
                            .debug_selector(|| "pane-processes-confirm".into())
                            .px(px(12.))
                            .py(px(6.))
                            .rounded(px(crate::config::corners::CONTROL))
                            .bg(rgb(theme.active))
                            .text_color(crate::menu::danger(theme))
                            .cursor_pointer()
                            .child(fl!("pane-menu-processes-confirm", count = count))
                            .on_click(cx.listener(|this, _, _, cx| this.end_pane_processes(cx))),
                    ),
            )
    }
}
