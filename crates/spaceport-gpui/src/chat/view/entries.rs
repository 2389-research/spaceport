// ABOUTME: Renders chat cards and derives their visible tool state.
// ABOUTME: Uses transcript liveness across cards, rows, and nested steps.
//! What one transcript entry shows: a message, a thought, a tool call, a
//! picture, a notice, or how a turn ended. The chat's layout decides the
//! row it sits in.

use super::{
    super::{
        chats::ChatPane,
        prepared::{
            Body, Part, ToolSummary, folded_thought, notice_label, shown_text, tool_header,
        },
        rich::{Block, Inline},
        selection::{Cell, Region},
        visual::Visuals,
    },
    Hues,
    copy::CopyPlacement,
    disclosure::{HeaderText, chevron},
    layout::{Row, ToolFold, layout_for, side},
    visuals::Frame,
};
use crate::{
    SpaceportWindow, config::corners, fonts::StyledFont, i18n::fl, notifications::safe_text,
};
use gpui::{prelude::*, *};
use spaceport_chat_protocol::{
    ActivityState, Entry, EntryKind, NoticeLevel, Tool, ToolKind, ToolStatus, Transcript,
};

mod questions;
mod steps;
use steps::steps_label;

/// Locations listed under a folded tool call.
const LOCATIONS: usize = 3;
fn tool_kind(kind: ToolKind) -> String {
    match kind {
        ToolKind::Read => fl!("chat-tool-read"),
        ToolKind::Edit => fl!("chat-tool-edit"),
        ToolKind::Delete => fl!("chat-tool-delete"),
        ToolKind::Move => fl!("chat-tool-move"),
        ToolKind::Search => fl!("chat-tool-search"),
        ToolKind::Execute => fl!("chat-tool-run"),
        ToolKind::Think => fl!("chat-tool-think"),
        ToolKind::Subagent => fl!("chat-tool-subagent"),
        ToolKind::Fetch => fl!("chat-tool-fetch"),
        ToolKind::SwitchMode => fl!("chat-tool-mode"),
        ToolKind::Other => fl!("chat-tool-other"),
    }
}

/// Which of a call's structured payloads a row of its opened card draws.
#[derive(Clone, Copy)]
enum ChatPayload {
    Input,
    Output,
}

impl ChatPayload {
    fn name(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Output => "output",
        }
    }

    fn label(self) -> String {
        match self {
            Self::Input => fl!("chat-tool-input"),
            Self::Output => fl!("chat-tool-output"),
        }
    }

    fn region(self) -> Region {
        match self {
            Self::Input => Region::ToolInput,
            Self::Output => Region::ToolOutput,
        }
    }
}

/// Where a tool call's card says it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ToolState {
    Done,
    Failed,
    Pending,
    Running,
    Stopped,
}

impl ToolState {
    pub(in crate::chat::view) fn color(self, theme: &crate::config::Theme) -> u32 {
        let hues = Hues::of(theme);
        match self {
            Self::Running => hues.yellow,
            Self::Done => hues.green,
            Self::Failed => hues.red,
            Self::Pending | Self::Stopped => theme.muted,
        }
    }

    /// The word the card shows.
    fn label(self) -> String {
        match self {
            Self::Done => fl!("chat-tool-state-done"),
            Self::Failed => fl!("chat-tool-state-failed"),
            Self::Pending => fl!("chat-tool-state-pending"),
            Self::Running => fl!("chat-tool-state-running"),
            Self::Stopped => fl!("chat-tool-state-stopped"),
        }
    }
}

/// Where a tool call's card says it stands: what it started when it
/// started something, which can outlive the call, else the call.
fn tool_state(transcript: &Transcript, tool: &Tool) -> ToolState {
    let live = transcript.tool_live(tool);
    match (
        transcript
            .activity(&tool.call_id)
            .map(|activity| activity.state),
        tool.status,
    ) {
        (Some(ActivityState::Running), _) if !live => ToolState::Stopped,
        (None, ToolStatus::Pending | ToolStatus::InProgress) if !live => ToolState::Stopped,
        (Some(ActivityState::Running), _) | (None, ToolStatus::InProgress) => ToolState::Running,
        (Some(ActivityState::Finished), _) | (None, ToolStatus::Completed) => ToolState::Done,
        (Some(ActivityState::Failed), _) | (None, ToolStatus::Failed) => ToolState::Failed,
        (Some(ActivityState::Killed), _) => ToolState::Stopped,
        (None, ToolStatus::Pending) => ToolState::Pending,
    }
}

/// An overlay copy control may cover the last block or an inline control.
/// Plain prose keeps the layout's compact, floating copy treatment.
fn copy_placement(body: Option<&Body>) -> CopyPlacement {
    let Some(Body::Message(parts)) = body else {
        return CopyPlacement::Floating;
    };
    let covers = parts.iter().any(|part| match part {
        Part::Text(_) => false,
        Part::Rich(blocks) => blocks.iter().any(|block| match block {
            Block::Paragraph { content, .. } => content.iter().any(|inline| match inline {
                Inline::Math { .. } => true,
                Inline::Text(_, style) => style.code || style.link.is_some(),
                Inline::Break => false,
            }),
            _ => true,
        }),
        _ => true,
    });
    if covers {
        CopyPlacement::Footer
    } else {
        CopyPlacement::Floating
    }
}

impl SpaceportWindow {
    pub(super) fn render_chat_entry(
        &self,
        pane_id: &str,
        index: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(chat) = self.chats.pane(pane_id) else {
            return div().into_any_element();
        };
        let entries = &chat.session.transcript().entries;
        let Some(entry) = entries.get(index) else {
            return div().into_any_element();
        };
        // A sub-agent's own steps are listed in its call's card.
        if let EntryKind::Tool(tool) = &entry.kind
            && tool.parent.is_some()
        {
            return div().into_any_element();
        }
        let body = chat.prepared.body(entry.id);
        let content = match &entry.kind {
            EntryKind::User { text, .. } | EntryKind::Agent { text } => {
                // A layout may set the user's prompts in a quieter voice.
                let size = match &entry.kind {
                    EntryKind::User { .. } => {
                        layout_for(self.config.chat.layout).prompt_text(&self.chat_look())
                    }
                    _ => self.chat_text_size(),
                };
                let message = match body.as_deref() {
                    Some(Body::Message(parts)) => self.render_chat_message(
                        pane_id,
                        entry.id,
                        parts,
                        &chat.prepared.visuals,
                        size,
                        cx,
                    ),
                    Some(Body::Summary(summary)) => {
                        // Copy takes the whole summary, as its cut note says.
                        let card = div()
                            .group("chat-agent-message")
                            .child(self.render_chat_summary(
                                pane_id,
                                entry,
                                summary,
                                chat.expanded.contains(&entry.id),
                                cx,
                            ))
                            .child(self.render_chat_copy(
                                entry.id.0,
                                text,
                                CopyPlacement::Footer,
                                cx,
                            ));
                        return self.render_chat_entry_row(chat, index, card);
                    }
                    _ => self.render_chat_text(
                        pane_id,
                        entry.id,
                        Region::Body(0),
                        Cell::default(),
                        || shown_text(text).to_owned(),
                        cx,
                    ),
                };
                div()
                    .group("chat-agent-message")
                    .child(message)
                    .child(self.render_chat_copy(
                        entry.id.0,
                        text,
                        copy_placement(body.as_deref()),
                        cx,
                    ))
            }
            EntryKind::Turn(summary) => {
                let text = self.render_chat_text(
                    pane_id,
                    entry.id,
                    Region::Body(0),
                    Cell::default(),
                    || spaceport_chat_core::text::turn(summary),
                    cx,
                );
                layout_for(self.config.chat.layout).turn(text.into_any_element(), &self.chat_look())
            }
            EntryKind::Thought { text } => self.render_chat_thought(
                pane_id,
                entry,
                text,
                chat.expanded.contains(&entry.id),
                cx,
            ),
            EntryKind::Image { author, .. } => match body.as_deref() {
                Some(Body::Image(id)) => {
                    self.render_chat_image(pane_id, *author, *id, &chat.prepared.visuals, cx)
                }
                _ => div(),
            },
            EntryKind::Tool(tool) => {
                self.render_chat_tool(pane_id, entry.id, tool, body.as_deref(), chat, cx)
            }
            EntryKind::Notice { .. } => self.render_chat_notice(pane_id, entry, cx),
        };
        self.render_chat_entry_row(chat, index, content)
    }

    /// An entry's row in the list, as the chat's layout draws it.
    fn render_chat_entry_row(&self, chat: &ChatPane, index: usize, content: Div) -> AnyElement {
        let entries = &chat.session.transcript().entries;
        let Some(entry) = entries.get(index) else {
            return div().into_any_element();
        };
        let near = |index: Option<usize>| {
            index
                .and_then(|index| entries.get(index))
                .and_then(|entry| side(&entry.kind))
        };
        let transcript = chat.session.transcript();
        // The current turn starts at the user's latest prompt.
        let current = entries
            .iter()
            .rposition(|entry| matches!(entry.kind, EntryKind::User { .. }))
            .is_none_or(|start| index >= start);
        let row = Row {
            entry,
            previous: near(index.checked_sub(1)),
            next: near(index.checked_add(1)),
            agent: chat.session.agent(),
            live: index + 1 == entries.len()
                && transcript.status == spaceport_chat_protocol::Status::Working,
            current,
            expanded: chat.expanded.contains(&entry.id),
            tool: match &entry.kind {
                EntryKind::Tool(tool) => Some(tool_state(transcript, tool)),
                _ => None,
            },
            content,
        };
        let row = layout_for(self.config.chat.layout).row(row, &self.chat_look());
        // The entry the search is showing carries a wash, so the person sees
        // which row the count and excerpt belong to. Plain text only: the
        // search never rewrites an entry's wording.
        let row = if chat.search.shown_entry() == Some(entry.id) {
            div()
                .debug_selector(|| "chat-search-hit".into())
                .bg(rgb(self.theme.primary_wash()))
                .child(row)
                .into_any_element()
        } else {
            row
        };
        // The oldest entry kept, when the program dropped earlier ones, is
        // drawn under the boundary that says so: it scrolls with the
        // conversation, where the history it ends began.
        if index != 0 {
            return row;
        }
        match self.render_chat_history(chat) {
            Some(history) => div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(history)
                .child(row)
                .into_any_element(),
            None => row,
        }
    }

    fn render_chat_thought(
        &self,
        pane_id: &str,
        entry: &Entry,
        text: &str,
        expanded: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = &self.theme;
        let id = entry.id;
        let header = div()
            .id(("chat-thought", id.0))
            .debug_selector(move || format!("chat-thought-{}", id.0))
            .flex()
            .gap(px(6.))
            .text_color(rgb(theme.dimmed(theme.foreground)))
            .italic()
            .child(chevron(expanded, theme).mt(px(3.)))
            .child(
                div()
                    .id(("chat-thought-text", id.0))
                    .min_w_0()
                    .when(!expanded, |row| row.truncate())
                    .when(expanded, |row| row.overflow_x_scroll())
                    .child(self.render_chat_text(
                        pane_id,
                        id,
                        Region::Body(0),
                        Cell::default(),
                        || {
                            if expanded {
                                shown_text(text).to_owned()
                            } else {
                                folded_thought(text)
                            }
                        },
                        cx,
                    )),
            );
        div().child(self.chat_disclosure(header, pane_id, id, expanded, HeaderText::Body, cx))
    }

    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 162 lines")]
    fn render_chat_tool(
        &self,
        pane_id: &str,
        entry: spaceport_chat_protocol::EntryId,
        tool: &Tool,
        body: Option<&Body>,
        chat: &ChatPane,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = &self.theme;
        let hues = Hues::of(theme);
        let visuals = &chat.prepared.visuals;
        // What a call started outlives it: a background shell runs on after
        // its call is done, and its card says so until it ends.
        let status = tool_state(chat.session.transcript(), tool);
        let color = status.color(theme);
        let steps = chat.prepared.steps(&tool.call_id);
        // An open call lists the locations and output the selection document
        // holds, each by its own cell, rather than deriving them again.
        let cells = |region| {
            chat.prepared
                .text()
                .cells(entry, region)
                .collect::<Vec<_>>()
        };
        let small = self.chat_small_text();
        let summary = match body {
            Some(Body::Tool(summary)) => Some(summary),
            _ => None,
        };
        let expanded = chat.expanded.contains(&entry);
        let fold = layout_for(self.config.chat.layout).tool_fold(status);
        // On one line, the files' changes join the title as totals.
        let totals = summary
            .filter(|summary| fold == ToolFold::Line && !expanded && !summary.diffs.is_empty())
            .map(|summary| {
                let (added, removed) =
                    summary.diffs.iter().fold((0, 0), |(added, removed), diff| {
                        (added + diff.added, removed + diff.removed)
                    });
                div()
                    .debug_selector(move || format!("chat-tool-totals-{}", entry.0))
                    .flex_none()
                    .flex()
                    .gap(px(6.))
                    .text_size(small)
                    .child(div().text_color(rgb(hues.green)).child(format!("+{added}")))
                    .child(
                        div()
                            .text_color(rgb(hues.red))
                            .child(format!("\u{2212}{removed}")),
                    )
            });
        // The gutter's dot carries the state's color; the row stays plain.
        let header = div()
            .id(("chat-tool", entry.0))
            .debug_selector(move || format!("chat-tool-{}", entry.0))
            .flex()
            .items_center()
            .gap(px(6.))
            .child(chevron(expanded, theme))
            .child(
                div()
                    .flex_none()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(hues.blue))
                    .child(tool_kind(tool.kind)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_font(&self.config.terminal)
                    .text_size(self.chat_tool_text())
                    .text_color(rgb(theme.muted))
                    .child(self.render_chat_text(
                        pane_id,
                        entry,
                        Region::Label,
                        Cell::default(),
                        || tool_header(&tool.title),
                        cx,
                    )),
            )
            .children(totals)
            .when(!steps.is_empty(), |header| {
                header.child(
                    div()
                        .flex_none()
                        .text_size(small)
                        .text_color(rgb(theme.muted))
                        .child(steps_label(steps.len())),
                )
            })
            .child(
                div()
                    .flex_none()
                    .text_size(small)
                    .text_color(rgb(color))
                    .child(status.label()),
            );
        // A layout may nest a call from the column edge; its body sits
        // past the header so the two read as one level.
        let indent = layout_for(self.config.chat.layout).tool_indent();
        let mut body = div().flex().flex_col().gap(px(2.));
        if let Some(indent) = indent {
            body = body.pl(px(indent.body));
        }
        body = body
            .when(expanded && !steps.is_empty(), |card| {
                card.child(self.render_chat_steps(chat, entry, steps))
            })
            .children(
                page_written(tool).map(|path| self.render_chat_file_page(pane_id, entry, path, cx)),
            )
            .children(self.render_chat_tool_glance(
                pane_id, entry, tool, summary, expanded, fold, visuals, cx,
            ))
            .when(expanded, |card| {
                card.child(
                    div()
                        .id(("chat-tool-details", entry.0))
                        .debug_selector(move || format!("chat-tool-details-{}", entry.0))
                        .min_w_0()
                        .w_full()
                        .overflow_x_scroll()
                        .text_size(self.chat_tool_text())
                        .text_font(&self.config.terminal)
                        .text_color(rgb(theme.muted))
                        .child(self.render_chat_text(
                            pane_id,
                            entry,
                            Region::ToolTitle,
                            Cell::default(),
                            || tool.title.clone(),
                            cx,
                        ))
                        .children(cells(Region::ToolLocations).into_iter().filter_map(|cell| {
                            self.render_chat_segment(
                                pane_id,
                                entry,
                                Region::ToolLocations,
                                cell,
                                cx,
                            )
                        }))
                        .children(cells(Region::ToolContent).into_iter().filter_map(|cell| {
                            // A cell's block is the index of its content item.
                            let index = cell.block;
                            let text = self.render_chat_segment(
                                pane_id,
                                entry,
                                Region::ToolContent,
                                cell,
                                cx,
                            )?;
                            // Keep the full retained output; long unbroken lines
                            // scroll horizontally instead of disappearing.
                            Some(
                                div()
                                    .id(SharedString::from(format!(
                                        "chat-tool-content-{}-{index}",
                                        entry.0
                                    )))
                                    .debug_selector(move || {
                                        format!("chat-tool-content-{}-{index}", entry.0)
                                    })
                                    .w_full()
                                    .overflow_x_scroll()
                                    .py(px(3.))
                                    .child(text),
                            )
                        }))
                        .children(
                            self.render_chat_payload(
                                pane_id,
                                entry,
                                tool.detail
                                    .as_ref()
                                    .and_then(|detail| detail.input.as_ref()),
                                ChatPayload::Input,
                                cx,
                            ),
                        )
                        .children(
                            self.render_chat_payload(
                                pane_id,
                                entry,
                                tool.detail
                                    .as_ref()
                                    .and_then(|detail| detail.output.as_ref()),
                                ChatPayload::Output,
                                cx,
                            ),
                        ),
                )
            });
        let mut row = div().flex().flex_col().gap(px(2.));
        if let Some(indent) = indent {
            row = row.pl(px(indent.header));
        }
        row.child(self.chat_disclosure(header, pane_id, entry, expanded, HeaderText::Label, cx))
            .child(body)
    }

    /// A call's structured input or output, labeled, under its opened
    /// details; nothing for a call whose agent sent none.
    fn render_chat_payload(
        &self,
        pane_id: &str,
        entry: spaceport_chat_protocol::EntryId,
        payload: Option<&spaceport_chat_protocol::ToolPayload>,
        which: ChatPayload,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let payload = payload?;
        let theme = &self.theme;
        let name = which.name();
        Some(
            div()
                .id(SharedString::from(format!("chat-tool-{name}-{}", entry.0)))
                .debug_selector(move || format!("chat-tool-{name}-{}", entry.0))
                .flex()
                .flex_col()
                .gap(px(2.))
                .py(px(3.))
                .child(
                    div()
                        .text_size(self.chat_small_text())
                        .text_color(rgb(theme.muted))
                        .child(which.label()),
                )
                .child(
                    div()
                        .id(SharedString::from(format!(
                            "chat-tool-{name}-text-{}",
                            entry.0
                        )))
                        .w_full()
                        .overflow_x_scroll()
                        .child(self.render_chat_text(
                            pane_id,
                            entry,
                            which.region(),
                            Cell::default(),
                            || payload.text.clone(),
                            cx,
                        )),
                )
                .into_any_element(),
        )
    }

    /// What a tool call shows without being opened: each file's changed line
    /// counts and its pictures always, and while folded, its first locations
    /// and output lines. Opening it shows the full text in their place.
    #[allow(clippy::too_many_arguments)]
    fn render_chat_tool_glance(
        &self,
        pane_id: &str,
        entry: spaceport_chat_protocol::EntryId,
        tool: &Tool,
        summary: Option<&ToolSummary>,
        expanded: bool,
        fold: ToolFold,
        visuals: &Visuals,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = &self.theme;
        let hues = Hues::of(theme);
        let small = self.chat_tool_text();
        let note = |text: String| {
            div()
                .text_size(small)
                .text_color(rgb(theme.muted))
                .child(text)
                .into_any_element()
        };
        let mut glance = Vec::new();
        let Some(summary) = summary else {
            return glance;
        };
        // A call on one line totals these beside its title.
        let diffs = if fold == ToolFold::Line && !expanded {
            &[][..]
        } else {
            &summary.diffs[..]
        };
        glance.extend(diffs.iter().enumerate().map(|(index, diff)| {
            div()
                .debug_selector(move || format!("chat-tool-diff-{}-{index}", entry.0))
                .flex()
                .gap(px(6.))
                .text_size(small)
                .text_color(rgb(theme.muted))
                .child(div().min_w_0().truncate().child(safe_text(&diff.path, 300)))
                .child(
                    div()
                        .flex_none()
                        .text_color(rgb(hues.green))
                        .child(format!("+{}", diff.added)),
                )
                .child(
                    div()
                        .flex_none()
                        .text_color(rgb(hues.red))
                        .child(format!("\u{2212}{}", diff.removed)),
                )
                .into_any_element()
        }));
        if !summary.images.is_empty() {
            glance.push(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .py(px(2.))
                    .children(summary.images.iter().map(|id| {
                        self.render_chat_visual(pane_id, *id, visuals, Frame::ToolImage, cx)
                    }))
                    .into_any_element(),
            );
        }
        // Opened, the details show it all; some layouts keep a folded call
        // to its one line.
        if expanded || fold != ToolFold::Preview {
            return glance;
        }
        glance.extend(tool.locations.iter().take(LOCATIONS).map(|location| {
            div()
                .text_size(small)
                .text_color(rgb(theme.muted))
                .truncate()
                .child(safe_text(location, 300))
                .into_any_element()
        }));
        let more_locations = tool.locations.len().saturating_sub(LOCATIONS);
        if more_locations > 0 {
            glance.push(note(fl!("chat-more", count = more_locations)));
        }
        glance.extend(summary.lines.iter().map(|line| {
            div()
                .debug_selector(move || format!("chat-tool-preview-{}", entry.0))
                .text_size(small)
                .text_font(&self.config.terminal)
                .text_color(rgb(theme.muted))
                .whitespace_nowrap()
                .overflow_hidden()
                .child(line.clone())
                .into_any_element()
        }));
        if summary.more > 0 {
            glance.push(note(fl!("chat-tool-more-lines", count = summary.more)));
        }
        if summary.terminals > 0 {
            glance.push(note(fl!("chat-tool-terminal-elsewhere")));
        }
        glance
    }

    fn render_chat_notice(&self, pane_id: &str, entry: &Entry, cx: &mut Context<Self>) -> Div {
        let EntryKind::Notice {
            answers,
            details,
            level,
            text,
        } = &entry.kind
        else {
            return div();
        };
        if !answers.is_empty() {
            return self.render_chat_answers(pane_id, entry, cx);
        }
        let id = entry.id;
        let Some(details) = details else {
            return div()
                .text_color(rgb(self.notice_color(*level)))
                .child(self.render_chat_text(
                    pane_id,
                    id,
                    Region::Body(0),
                    Cell::default(),
                    || shown_text(text).to_owned(),
                    cx,
                ));
        };
        let label = self.render_chat_text(
            pane_id,
            id,
            Region::Body(0),
            Cell::default(),
            || notice_label(text),
            cx,
        );
        self.render_chat_notice_record(pane_id, id, *level, label, details, cx)
    }

    fn notice_color(&self, level: NoticeLevel) -> u32 {
        let theme = &self.theme;
        let hues = Hues::of(theme);
        match level {
            NoticeLevel::Info => theme.subtext(),
            NoticeLevel::Warning => hues.yellow,
            NoticeLevel::Error => hues.red,
        }
    }

    /// A notice's original record, folded under `label`. The caller draws
    /// the label: a notice's own text is a segment of the document, and the
    /// label above answered questions is not.
    fn render_chat_notice_record(
        &self,
        pane_id: &str,
        id: spaceport_chat_protocol::EntryId,
        level: NoticeLevel,
        label: Div,
        details: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = &self.theme;
        let color = self.notice_color(level);
        let expanded = self
            .chats
            .pane(pane_id)
            .is_some_and(|chat| chat.expanded.contains(&id));
        let header = div()
            .id(("chat-notice", id.0))
            .debug_selector(move || format!("chat-notice-{}", id.0))
            .flex()
            .items_center()
            .min_w_0()
            .gap(px(6.))
            .child(chevron(expanded, theme))
            .child(div().min_w_0().truncate().child(label));
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(4.))
            .text_color(rgb(color))
            .when_some(
                layout_for(self.config.chat.layout).backdrop(&self.chat_look()),
                |card, fill| card.bg(rgb(fill)).rounded(px(corners::SMALL)).p(px(4.)),
            )
            .child(self.chat_disclosure(header, pane_id, id, expanded, HeaderText::Label, cx))
            .when(expanded, |card| {
                card.child(
                    div()
                        .id(("chat-notice-details", id.0))
                        .debug_selector(move || format!("chat-notice-details-{}", id.0))
                        .group("chat-agent-message")
                        .relative()
                        .min_w_0()
                        .w_full()
                        .child(
                            div()
                                .id(("chat-notice-source", id.0))
                                .debug_selector(move || format!("chat-notice-source-{}", id.0))
                                .w_full()
                                .overflow_x_scroll()
                                .text_font(&self.config.terminal)
                                .text_size(self.chat_small_text())
                                // Imported content is inert source text, including
                                // XML, commands, URLs, and output-file paths.
                                .child(self.render_chat_text(
                                    pane_id,
                                    id,
                                    Region::Details,
                                    Cell::default(),
                                    || shown_text(details).to_owned(),
                                    cx,
                                )),
                        )
                        .child(self.render_chat_copy(id.0, details, CopyPlacement::Footer, cx)),
                )
            })
    }
}

#[cfg(test)]
mod tests;

/// The HTML page a finished tool call wrote, by an absolute path, which
/// the user may preview.
fn page_written(tool: &Tool) -> Option<std::path::PathBuf> {
    if tool.status != ToolStatus::Completed || tool.kind != ToolKind::Edit {
        return None;
    }
    tool.locations.iter().find_map(|location| {
        // A location may end with the line the call touched.
        let path = match location.rsplit_once(':') {
            Some((path, line)) if line.bytes().all(|byte| byte.is_ascii_digit()) => path,
            _ => location.as_str(),
        };
        let path = std::path::Path::new(path);
        let html = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("html") || extension.eq_ignore_ascii_case("htm")
            });
        (html && path.is_absolute() && !crate::window::file_links::remote(path))
            .then(|| path.to_owned())
    })
}
