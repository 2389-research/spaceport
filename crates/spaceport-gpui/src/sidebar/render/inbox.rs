// ABOUTME: Show the Rex attention inbox in the Agents view with its unread count.
// ABOUTME: Acknowledge or snooze an event from its row, never touching the agent.
//! The inbox #1145 keeps on disk, as the Agents view shows it: a count beside
//! the heading and one row per unread event above the agent sections, so a
//! finished, failed or blocked agent is found the way a row is, not by a
//! command. Settling a row changes only what this app keeps: nothing is sent to
//! the device, and the pane the event names is left as it is.

use super::header::header;
use super::measure::SidebarMeasure;
use crate::{
    SpaceportWindow,
    direction::Logical,
    i18n::fl,
    notice::Cause,
    rex::attention::{Attention, Document, Filter, Gap, Item, when},
    sidebar::{label_text, line_height, scaled},
};
use gpui::{prelude::*, *};
use spaceport_rex_client::State;

/// How long a row's snooze holds its event out of the inbox, which the row's
/// own name says.
const SNOOZE_SECONDS: u64 = 60 * 60;

impl SpaceportWindow {
    /// The inbox this frame shows: the events nobody acknowledged and no
    /// snooze is holding back, most recently seen first.
    pub(super) fn inbox_listing(cx: &App) -> Document {
        Attention::listing(
            cx,
            &Filter {
                unread: true,
                ..Filter::default()
            },
        )
    }

    /// The heading's unread count, or none at zero so a quiet inbox leaves the
    /// heading as it was.
    pub(super) fn inbox_badge(&self, unread: usize) -> Option<Stateful<Div>> {
        if unread == 0 {
            return None;
        }
        let font = &self.config.sidebar;
        let (foreground, surface) = (self.theme.foreground, self.theme.active);
        Some(
            div()
                .id("agents-unread")
                .debug_selector(|| "agents-unread".into())
                .role(Role::Label)
                .aria_label(fl!("sidebar-inbox-unread", count = unread.to_string()))
                .flex_none()
                .h(px(line_height(font) - 4.))
                .min_w(px(scaled(font, 14.)))
                .px(px(scaled(font, 4.)))
                .row()
                .items_center()
                .justify_center()
                .rounded(px(scaled(font, 3.)))
                .bg(rgb(surface))
                .text_color(rgb(foreground))
                .text_size(px(scaled(font, 10.)))
                .child(label_text(&unread.to_string())),
        )
    }

    /// Appends the inbox to the agents list: one line per unreadable stretch,
    /// then its heading with the count, then a row per unread event. Returns
    /// the rows it appended, which every later agent row's position is counted
    /// from.
    pub(super) fn append_inbox(
        &self,
        mut list: Stateful<Div>,
        document: &Document,
        m: &SidebarMeasure<'_>,
        cx: &mut Context<Self>,
    ) -> (Stateful<Div>, usize) {
        // Gaps lead the section: they sit above the inbox rows, and above the
        // agent sections when nothing is unread. A gap is never a row with an
        // action, so it is drawn as a plain line of its own.
        let mut rows = 0;
        let now = chrono::Local::now();
        for (index, gap) in document.gaps.iter().enumerate() {
            list = list.child(self.inbox_gap(index, gap, &now, m));
            rows += 1;
        }
        if document.items.is_empty() {
            return (list, rows);
        }
        let heading = header(
            "inbox",
            &fl!("sidebar-header-inbox"),
            &self.config.sidebar,
            &self.theme,
            m.look,
        )
        .justify_between()
        .child(label_text(&fl!(
            "sidebar-inbox-unread",
            count = document.unread.to_string()
        )));
        list = list.child(heading);
        rows += 1;
        for (index, item) in document.items.iter().enumerate() {
            list = list.child(self.inbox_row(index, item, m, cx));
            rows += 1;
        }
        (list, rows)
    }

    /// One unreadable stretch of a verified device's activity: one line, with
    /// no action and nothing to select.
    fn inbox_gap(
        &self,
        index: usize,
        gap: &Gap,
        now: &chrono::DateTime<chrono::Local>,
        m: &SidebarMeasure<'_>,
    ) -> Stateful<Div> {
        let font = &self.config.sidebar;
        let text = gap_text(gap, now);
        div()
            .id(SharedString::from(format!("inbox-gap-{index}")))
            .debug_selector(move || format!("inbox-gap-{index}"))
            .role(Role::Label)
            .aria_label(text.clone())
            .px(px(m.content_x))
            .py(px(scaled(font, 4.)))
            .text_size(px(scaled(font, 11.)))
            .text_color(rgb(self.theme.ink(self.theme.palette[3])))
            .child(label_text(&text))
    }

    /// One unread event: what reported it, where, and the two actions that
    /// settle it.
    fn inbox_row(
        &self,
        index: usize,
        item: &Item,
        m: &SidebarMeasure<'_>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let font = &self.config.sidebar;
        let theme = &self.theme;
        let name = item.title.as_deref().unwrap_or(&item.report_id);
        let target = if item.target.is_empty() {
            "-"
        } else {
            item.target.as_str()
        };
        let detail = format!(
            "{} · {target} · {}/{}",
            state_word(item.state),
            item.session_id,
            item.block_id
        );
        let gap = m.look.density.gap();
        let dot = scaled(font, 6.);
        let hover = theme.active;
        let target = (!item.target.is_empty()).then(|| item.target.clone());
        let key: crate::rex::Key = (item.session_id.clone().into(), item.block_id.clone().into());
        // Two lines: what happened beside the actions that settle it, and
        // where it happened indented under it. A narrow panel has no room for
        // all three on one line without one of them crowding the buttons.
        // Clicking the row selects the exact terminal the event names; when
        // that pane is gone, the status bar says why and the event stays
        // unsettled. The two actions stop propagation so they settle the
        // event alone.
        div()
            .id(SharedString::from(format!("inbox-{index}")))
            .debug_selector(move || format!("inbox-{index}"))
            .role(Role::ListItem)
            .aria_label(format!("{name} · {detail}"))
            .cursor_pointer()
            .hover(move |style| style.bg(rgb(hover)))
            .on_click(cx.listener(move |host, _, window, cx| {
                cx.stop_propagation();
                if !host.select_rex_device_pane(target.as_deref(), &key, window, cx) {
                    let refusal = OpenRefusal::of(target.as_deref(), &key, cx);
                    host.notices
                        .show(Cause::Input, refusal.message(target.as_deref()));
                    cx.notify();
                }
            }))
            .px(px(m.content_x))
            .flex_col()
            .text_size(px(font.size))
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(px(gap))
                    .child(
                        div()
                            .flex_none()
                            .size(px(dot))
                            .rounded_full()
                            .bg(rgb(state_color(item.state, theme))),
                    )
                    .child(div().flex_1().min_w_0().truncate().child(label_text(name)))
                    .child(self.inbox_actions(index, item, cx)),
            )
            .child(
                div()
                    .ps(px(dot + gap))
                    .truncate()
                    .text_size(px(scaled(font, 11.)))
                    .text_color(rgb(theme.muted))
                    .child(label_text(&detail)),
            )
    }

    /// A row's two actions. Neither one reaches the device: acknowledging keeps
    /// the event as history, and a snooze holds it out of the inbox until its
    /// deadline.
    fn inbox_actions(&self, index: usize, item: &Item, cx: &mut Context<Self>) -> Div {
        let font = &self.config.sidebar;
        let (foreground, surface) = (self.theme.foreground, self.theme.active);
        let muted = self.theme.muted;
        let size = scaled(font, 11.);
        let padding = scaled(font, 4.);
        let event = item.title.clone().unwrap_or_else(|| item.report_id.clone());
        let acknowledge = {
            let id = item.id.clone();
            div()
                .id(SharedString::from(format!("inbox-ack-{index}")))
                .debug_selector(move || format!("inbox-ack-{index}"))
                .map(|button| {
                    self.sidebar_button(
                        button,
                        fl!("sidebar-inbox-acknowledge-label", event = event.as_str()),
                    )
                })
                .cursor_pointer()
                .px(px(padding))
                .rounded(px(scaled(font, 2.)))
                .text_size(px(size))
                .text_color(rgb(muted))
                .hover(move |style| style.bg(rgb(surface)).text_color(rgb(foreground)))
                .child(label_text(&fl!("sidebar-inbox-acknowledge")))
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.stop_propagation();
                    Attention::acknowledge(cx, &id);
                    cx.notify();
                }))
        };
        let snooze = {
            let id = item.id.clone();
            div()
                .id(SharedString::from(format!("inbox-snooze-{index}")))
                .debug_selector(move || format!("inbox-snooze-{index}"))
                .map(|button| {
                    self.sidebar_button(
                        button,
                        fl!("sidebar-inbox-snooze-label", event = event.as_str()),
                    )
                })
                .cursor_pointer()
                .px(px(padding))
                .rounded(px(scaled(font, 2.)))
                .text_size(px(size))
                .text_color(rgb(muted))
                .hover(move |style| style.bg(rgb(surface)).text_color(rgb(foreground)))
                .child(label_text(&fl!("sidebar-inbox-snooze")))
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.stop_propagation();
                    Attention::snooze(cx, &id, SNOOZE_SECONDS);
                    cx.notify();
                }))
        };
        div()
            .flex_none()
            .row()
            .items_center()
            .gap(px(scaled(font, 2.)))
            .child(acknowledge)
            .child(snooze)
    }
}

/// Why a click on an inbox row opened no terminal: the event is a record of
/// what the app last read, so the device or pane it names may be gone now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OpenRefusal {
    /// No device this window holds matches the event's saved target.
    DeviceMissing,
    /// The device is held, but its reading no longer lists the event's pane.
    PaneMissing,
    /// The window holds the pane but could not open it now.
    Refused,
}

impl OpenRefusal {
    fn of(target: Option<&str>, key: &crate::rex::Key, cx: &App) -> Self {
        match crate::rex::Monitor::find(target, cx) {
            None => Self::DeviceMissing,
            Some(monitor) if !monitor.contains(key) => Self::PaneMissing,
            Some(_) => Self::Refused,
        }
    }

    /// The sentence the status bar shows for this refusal. A pane that is
    /// gone names the device it was on when the event names one.
    fn message(self, target: Option<&str>) -> String {
        match self {
            Self::DeviceMissing => fl!("sidebar-inbox-open-device"),
            Self::PaneMissing => match target.filter(|target| !target.is_empty()) {
                Some(target) => fl!("sidebar-inbox-open-pane", device = target),
                None => fl!("sidebar-inbox-open-pane-local"),
            },
            Self::Refused => fl!("sidebar-inbox-open-refused"),
        }
    }
}

/// One gap's line: the span in the reader's own time, and the device whose
/// activity it covers when the gap has one.
fn gap_text(gap: &Gap, now: &chrono::DateTime<chrono::Local>) -> String {
    let from = gap_end(gap.from, now);
    let to = gap_end(gap.to, now);
    if gap.target.is_empty() {
        fl!("sidebar-inbox-gap", from = from, to = to)
    } else {
        fl!(
            "sidebar-inbox-gap-device",
            from = from,
            to = to,
            device = gap.target.as_str()
        )
    }
}

/// One end of a gap: its clock, with the weekday when it is not today.
fn gap_end(at: u64, now: &chrono::DateTime<chrono::Local>) -> String {
    let end = when::at(at, now);
    match end.day {
        Some(day) => fl!(
            "sidebar-inbox-gap-day",
            day = when::key(day),
            time = end.clock
        ),
        None => end.clock,
    }
}

/// The word an event's row shows for its state, in the app's language.
fn state_word(state: State) -> String {
    match state {
        State::Blocked => fl!("sidebar-rex-blocked"),
        State::Error => fl!("sidebar-rex-error"),
        State::Working => fl!("sidebar-rex-working"),
        State::Done => fl!("sidebar-rex-done"),
        State::Idle => fl!("sidebar-rex-idle"),
        State::Unknown => fl!("sidebar-rex-unknown"),
    }
}

/// The hue of an event's mark: the terminal palette's red for a failure, its
/// yellow for a decision, and its green for a finish. The row also says the
/// state in words, so the colour is never the only thing carrying it.
fn state_color(state: State, theme: &crate::config::Theme) -> u32 {
    match state {
        State::Blocked => theme.ink(theme.palette[3]),
        State::Error => theme.ink(theme.palette[1]),
        State::Done => theme.ink(theme.palette[2]),
        State::Working | State::Idle | State::Unknown => theme.muted,
    }
}
