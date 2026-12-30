// ABOUTME: List what Rex expects to resume for each terminal of one workspace.
// ABOUTME: Word the one report rex doctor reads, and keep the saved command out.
use crate::SpaceportWindow;
use crate::i18n::fl;
use crate::rex::Monitor;
use gpui::{prelude::*, *};
use spaceport_backend::resume::{Report, Resume};
use spaceport_menu::rows::{Detail, Row, list};
use std::sync::Arc;

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
mod tests;

/// The pane details page: the workspace whose terminals it lists, and the row
/// the keys are on. Its rows come from the report the window holds, so the
/// page and `spaceport rex doctor` word one read and cannot disagree.
pub(crate) struct PaneDetails {
    /// The workspace the page was opened on. The report it shows must answer
    /// for this one: a read that named another workspace is never shown here.
    pub(super) session: Arc<str>,
    /// The workspace's label, which its header names.
    pub(super) label: String,
    /// The terminal row the keys walk, whose sentences show under the list.
    pub(super) selected: Option<usize>,
}

impl PaneDetails {
    pub(crate) fn new(session: Arc<str>, label: String) -> Self {
        Self {
            session,
            label,
            selected: Some(0),
        }
    }
}

/// One terminal row: what the row names it by, and the state it is in.
struct Line {
    name: String,
    state: String,
}

impl SpaceportWindow {
    /// The report this page words: the window's read of the workspace the
    /// page was opened on, and nothing while that read is still out.
    fn pane_details_report(&self, cx: &App) -> Option<Report> {
        let details = self.menu.pane_details.as_ref()?;
        let report = Monitor::try_current(cx)?.resume.clone()?;
        (report.session_id == details.session.as_ref()).then_some(report)
    }

    /// The rows the page lists, and the report they came from.
    fn pane_details_room(&self, cx: &App) -> Option<(Report, Vec<Line>)> {
        let report = self.pane_details_report(cx)?;
        let lines = report
            .terminals
            .iter()
            .map(|terminal| Line {
                name: terminal
                    .label
                    .clone()
                    .unwrap_or_else(|| terminal.block_id.clone()),
                state: crate::rex::resume::state(&terminal.resume),
            })
            .collect();
        Some((report, lines))
    }

    /// Escape closes the page, the arrows walk its rows and nothing else is
    /// spent here: the page reads, it never sends Rex anything.
    pub(crate) fn pane_details_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        if !matches!(key, "escape" | "up" | "down") {
            return;
        }
        cx.stop_propagation();
        window.prevent_default();
        if key == "escape" {
            self.dismiss_menu(window, cx);
            return;
        }
        let count = self
            .pane_details_report(cx)
            .map_or(0, |report| report.terminals.len());
        if count == 0 {
            return;
        }
        if let Some(details) = &mut self.menu.pane_details {
            details.selected = Some(match (details.selected, key) {
                (None, "up") => count - 1,
                (None, _) => 0,
                (Some(index), "up") => (index + count - 1) % count,
                (Some(index), _) => (index + 1) % count,
            });
        }
        cx.notify();
    }

    /// The page: the workspace's terminals and their states, then what the
    /// chosen terminal's state means, then what of the reply was dropped.
    pub(crate) fn render_pane_details(&self, cx: &mut Context<Self>) -> Div {
        let Some(details) = &self.menu.pane_details else {
            return div();
        };
        let room = self.pane_details_room(cx);
        let mut body = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .debug_selector(|| "pane-details-heading".into())
                    .px(px(8.))
                    .py(px(4.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(fl!("resume-details-title")),
            )
            .child(
                div()
                    .debug_selector(|| "pane-details-subtitle".into())
                    .px(px(8.))
                    .text_color(rgb(self.theme.muted))
                    .child(match &room {
                        Some((report, _)) => fl!(
                            "resume-details-subtitle",
                            count = report.terminals.len(),
                            workspace = details.label.clone()
                        ),
                        None => fl!("resume-reading"),
                    }),
            );
        let Some((report, lines)) = room else {
            return body.child(self.pane_details_note(fl!("resume-details-privacy")));
        };
        body = body.child(self.pane_details_rows(details.selected, &lines, cx));
        let chosen = details
            .selected
            .and_then(|index| report.terminals.get(index))
            .or_else(|| report.terminals.first());
        if let Some(terminal) = chosen {
            body = body.child(self.pane_details_detail(&terminal.resume));
        }
        body.child(self.pane_details_note(fl!("resume-details-privacy")))
    }

    /// The workspace's terminals, each row naming it and its state.
    fn pane_details_rows(
        &self,
        selected: Option<usize>,
        lines: &[Line],
        cx: &mut Context<Self>,
    ) -> Div {
        let rows: Vec<Row> = lines
            .iter()
            .enumerate()
            .map(|(index, line)| Row {
                label: line.name.clone(),
                selector: format!("pane-details-{index}"),
                label_selector: Some(format!("pane-details-label-{index}")),
                detail: Some(Detail {
                    selector: format!("pane-details-state-{index}"),
                    text: line.state.clone(),
                    max_width: None,
                }),
                mark: None,
                ..Row::default()
            })
            .collect();
        div().flex().flex_col().children(list(
            &crate::menu::chrome::text(&self.config.ui),
            &self.theme,
            &rows,
            selected,
            |index, row| {
                row.on_hover(cx.listener(move |this, hovered, _, cx| {
                    if *hovered
                        && let Some(details) = &mut this.menu.pane_details
                        && details.selected != Some(index)
                    {
                        details.selected = Some(index);
                        cx.notify();
                    }
                }))
            },
        ))
    }

    /// One terminal's state and the sentences under it.
    fn pane_details_detail(&self, resume: &Resume) -> Div {
        div()
            .debug_selector(|| "pane-details-detail".into())
            .flex()
            .flex_col()
            .gap(px(4.))
            .border_t_1()
            .border_color(rgb(self.theme.active))
            .p(px(8.))
            .child(
                div()
                    .debug_selector(|| "pane-details-state".into())
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(crate::rex::resume::state(resume)),
            )
            .children(
                crate::rex::resume::lines(resume)
                    .into_iter()
                    .enumerate()
                    .map(|(index, line)| {
                        let selector = format!("pane-details-line-{index}");
                        div()
                            .debug_selector(move || selector)
                            .text_color(rgb(self.theme.muted))
                            .child(line)
                    }),
            )
    }

    /// What Spaceport dropped of Rex's reply, said on its own line so a reader
    /// knows the record behind a state is not a command.
    fn pane_details_note(&self, note: String) -> Div {
        div()
            .debug_selector(|| "pane-details-privacy".into())
            .border_t_1()
            .border_color(rgb(self.theme.active))
            .p(px(8.))
            .text_color(rgb(self.theme.muted))
            .child(note)
    }
}
