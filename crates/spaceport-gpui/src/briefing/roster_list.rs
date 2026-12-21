// ABOUTME: Draws one prepared Briefing list as rows a person can act on.
// ABOUTME: Keys each row by its session and hands its exact selection back.
//! The rows one endpoint's Briefing list draws: what the source last said about
//! each session, how long ago it said it, and the session itself when a person
//! picks the row.
//!
//! The list is prepared state ([`List`]), so drawing it reads no daemon, opens
//! no record, focuses or attaches to no terminal, sends nothing and marks
//! nothing reviewed. A row is keyed by the session it names ([`Key`]), never by
//! the place it was drawn at, so the session a person acts on is the one the
//! reading names there and no other.
//!
//! # One row, one session, one action
//!
//! Each row is a list item the keyboard reaches: Tab lands on it, and Enter or
//! Space uses it, as the chrome uses any focused control. Either one hands
//! [`Selection::new`] of that row's session to the caller's own action, and a
//! plain click hands back the same selection, so the three cannot disagree about
//! which session was picked. The open-terminal chord
//! ([`super::keys::OPEN_TERMINAL`]) hands the same selection to the caller's
//! terminal action instead, without choosing the row. Nothing is opened, focused
//! or sent here: what a chosen session becomes is the caller's decision, and this
//! component only says which session it was.
//!
//! Only a click with nothing held is the row's own act. A click carrying a chord
//! belongs to the command that chord names, as a modified key does, so the row
//! neither uses the session nor keeps that command from seeing the click.
//!
//! The rows are kept stable while the reading names them. The element ordinal
//! each row carries is looked up by the session's key and kept from the frame
//! that first drew it, so a roster replaced whole draws this session's row as the
//! same row wherever the daemon lists it next, and whichever session lands in a
//! row's old place is its own row with its own action. Two sessions that reuse a
//! pane id — another daemon boot, another host — are two keys, so their rows and
//! actions never merge.
//!
//! Only a session an entry of the reading names keeps its identity. A listing the
//! reading could not attribute gets no entry, so a reading that listed only such
//! listings draws no row and prunes every ordinal it had; those sessions come
//! back as fresh rows under fresh ids when a later reading names them. The map of
//! ordinals therefore grows with the sessions a reading draws and never with what
//! it could not place, and no id outlives the reading that stopped naming it.
//!
//! # What a row says, and what it never says
//!
//! A row shows the caller's own name for the session, what the source last said
//! it asks of the person, and how long ago that report was made. The key is an
//! address rather than a name: the host, the daemon boot and the pane id never
//! reach what the row shows or announces. When the caller has no name for a
//! session the row says so instead of falling back to an id.
//!
//! # The states a list keeps apart
//!
//! The list states each case it was prepared as instead of drawing it as an
//! ordinary row: no reading yet, a device that listed no agent, listings the
//! reading could not attribute, a selection no row of this reading can be, and a
//! link that stopped refreshing. A reading whose link stopped is stated as
//! retained, so its rows are what the daemon last reported rather than what it
//! says now.

use super::{
    list::{Chosen, Entry, Link, List},
    selection::{Key, Refusal, Selection},
};
use crate::{
    ago,
    config::{FontConfig, Theme, corners},
    fonts::StyledFont,
    i18n::fl,
};
use gpui::{prelude::*, *};
use spaceport_client::{ConnectTarget, briefing_attention::Attention, briefing_status::Age};
use spaceport_sidebar::origin::host_name;
use std::{cell::RefCell, rc::Rc};

/// What every part of the list draws with: the app's theme and its UI face.
pub(crate) struct RosterLook<'a> {
    pub(crate) theme: &'a Theme,
    pub(crate) ui: &'a FontConfig,
}

/// The row state kept for one session, so its element stays put while the
/// reading still names it.
struct RowState {
    key: Key,
    ordinal: usize,
}

/// Every row the last frame laid out: its session's key and its bounds in the
/// window's pixels, in the order the list drew them.
type Drawn = Rc<RefCell<Vec<(Key, Bounds<Pixels>)>>>;

/// The rows one prepared list draws, and the identity each session keeps
/// between readings.
#[derive(Default)]
pub(crate) struct RosterList {
    /// Every row the last frame laid out, for a return to find the row its
    /// person was reading at.
    drawn: Drawn,
    /// The ordinal a session this list has not drawn yet takes.
    next: usize,
    /// Every drawn session's ordinal, by the session's key.
    rows: Vec<RowState>,
}

impl RosterList {
    /// Draws `list` for `on_select`, which receives the exact session of the row
    /// a person clicked with nothing held, or pressed Enter or Space on, and
    /// `on_terminal`, which receives it for the one chord that opens its
    /// terminal ([`super::keys::OPEN_TERMINAL`]).
    ///
    /// `name` is the caller's own word for a session, from facts this component
    /// does not hold: a title, a display name or a fallback the caller words.
    pub(crate) fn render<H: 'static>(
        &mut self,
        list: &List,
        look: &RosterLook<'_>,
        name: impl Fn(&Key) -> String,
        on_select: impl Fn(&mut H, Selection, &mut Window, &mut Context<H>) + Clone + 'static,
        on_terminal: impl Fn(&mut H, Selection, &mut Window, &mut Context<H>) + Clone + 'static,
        cx: &mut Context<H>,
    ) -> Stateful<Div> {
        // The rows of the last frame are gone with this one unless its own
        // layout puts them back, so a return never reads a stale frame.
        self.drawn.borrow_mut().clear();
        let mut section = div()
            .id("briefing-roster")
            .debug_selector(|| "briefing-roster".into())
            .flex()
            .flex_col()
            .gap(px(2.))
            .text_font(look.ui)
            .text_size(px(look.ui.size))
            .text_color(rgb(look.theme.foreground));
        let List::Read {
            ambiguous,
            chosen,
            entries,
            host,
            link,
            unidentified,
        } = list
        else {
            // Nothing has arrived for this connection, so no selection is
            // refused for being gone and no row is claimed for any session.
            return section.child(statement(
                look,
                "briefing-roster-unread",
                fl!("briefing-list-unread"),
            ));
        };
        if *link == Link::Retained {
            section = section.child(statement(
                look,
                "briefing-roster-retained",
                fl!("briefing-retained"),
            ));
        }
        if let Chosen::Refused(why) = chosen {
            section = section.child(statement(
                look,
                "briefing-roster-refused",
                refusal_text(*why),
            ));
        }
        // The rows of sessions this reading no longer names go with it, so a
        // session that returns is a fresh row rather than one wearing an old
        // id. A listing the reading could not attribute holds no entry, so a
        // reading that listed only those prunes every row it had: keeping the
        // sessions a reading could not place would grow this map with identities
        // no row draws and no reading can settle.
        self.rows
            .retain(|row| entries.iter().any(|entry| entry.key() == &row.key));
        let drawn = Rc::clone(&self.drawn);
        let keys: Vec<Key> = entries.iter().map(|entry| entry.key().clone()).collect();
        let mut rows = div()
            .on_children_prepainted(move |bounds, _, _| {
                *drawn.borrow_mut() = keys.iter().cloned().zip(bounds).collect();
            })
            .id("briefing-roster-list")
            .debug_selector(|| "briefing-roster-list".into())
            .role(Role::List)
            .aria_label(fl!("briefing-list-label"))
            .flex()
            .flex_col()
            .gap(px(2.));
        for entry in entries {
            rows = rows.child(self.row(
                entry,
                look,
                &name,
                on_select.clone(),
                on_terminal.clone(),
                cx,
            ));
        }
        if entries.is_empty() {
            // An empty reading is stated only when nothing it listed was left
            // unattributed: a reading that counted a listing it could not place
            // did not say that no agent is running.
            if *ambiguous == 0 && *unidentified == 0 {
                section = section.child(statement(look, "briefing-roster-empty", empty_text(host)));
            }
        } else {
            section = section.child(rows);
        }
        if *unidentified > 0 {
            section = section.child(statement(
                look,
                "briefing-roster-unidentified",
                fl!("briefing-list-unidentified", count = *unidentified),
            ));
        }
        if *ambiguous > 0 {
            section = section.child(statement(
                look,
                "briefing-roster-ambiguous",
                fl!("briefing-list-ambiguous", count = *ambiguous),
            ));
        }
        section
    }

    /// One row: the session `entry` names, drawn for the person to act on.
    fn row<H: 'static>(
        &mut self,
        entry: &Entry,
        look: &RosterLook<'_>,
        name: &impl Fn(&Key) -> String,
        on_select: impl Fn(&mut H, Selection, &mut Window, &mut Context<H>) + Clone + 'static,
        on_terminal: impl Fn(&mut H, Selection, &mut Window, &mut Context<H>) + Clone + 'static,
        cx: &mut Context<H>,
    ) -> Stateful<Div> {
        let ordinal = self.ordinal_of(entry.key());
        let chosen = entry.chosen();
        let named = name(entry.key());
        let named = if named.is_empty() {
            fl!("briefing-row-unnamed")
        } else {
            named
        };
        let status = attention_text(entry.label());
        let age = age_text(entry.age());
        let spoken = fl!(
            "briefing-row-spoken",
            name = named.clone(),
            status = status.clone(),
            age = age.clone()
        );
        let selection = Selection::new(entry.key().clone());
        let clicked = on_select.clone();
        let clicked_selection = selection.clone();
        let ring = spaceport_widgets::focus::ring(look.theme);
        let theme = look.theme;
        div()
            .id(("briefing-roster-row", ordinal))
            .debug_selector(move || format!("briefing-roster-row-{ordinal}"))
            .role(Role::ListItem)
            .aria_label(spoken)
            .aria_selected(chosen)
            .aria_keyshortcuts(super::keys::OPEN_TERMINAL)
            .tab_index(0)
            .focus_visible(move |style| style.shadow(ring))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .py(px(6.))
            .rounded(px(corners::CONTROL))
            .cursor_pointer()
            .when(chosen, |row| row.bg(rgb(theme.primary_wash())))
            .hover(move |row| row.bg(rgb(hover_fill(theme, chosen))))
            .on_key_down(cx.listener(move |host, event: &KeyDownEvent, window, cx| {
                let opens = super::keys::opens_terminal(&event.keystroke);
                let chooses = event.keystroke.modifiers == Modifiers::default()
                    && matches!(event.keystroke.key.as_str(), "enter" | "space");
                if opens || chooses {
                    cx.stop_propagation();
                    window.prevent_default();
                    if !event.is_held {
                        if opens {
                            on_terminal(host, selection.clone(), window, cx);
                        } else {
                            on_select(host, selection.clone(), window, cx);
                        }
                    }
                }
            }))
            .on_click(cx.listener(move |host, event: &ClickEvent, window, cx| {
                // A click carrying a chord is the chord's own click, as a
                // modified key is the chord's own key: the row uses no session
                // for it, and keeps no command from seeing it.
                if event.modifiers() == Modifiers::default() {
                    clicked(host, clicked_selection.clone(), window, cx);
                }
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(named),
            )
            .child(
                div()
                    .flex_none()
                    .text_color(rgb(theme.subtext()))
                    .child(status),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(px(look.ui.size - 1.))
                    .text_color(rgb(theme.muted))
                    .child(age),
            )
    }

    /// Every row the last frame laid out: its session's key and its bounds in
    /// the window's pixels, in the order the list drew them. Empty before the
    /// first frame and while the list draws no row.
    pub(crate) fn drawn(&self) -> Vec<(Key, Bounds<Pixels>)> {
        self.drawn.borrow().clone()
    }

    /// The element ordinal of the row naming `key`, kept from the frame that
    /// first drew it while the reading still names it.
    fn ordinal_of(&mut self, key: &Key) -> usize {
        if let Some(row) = self.rows.iter().find(|row| &row.key == key) {
            return row.ordinal;
        }
        let ordinal = self.next;
        self.next += 1;
        self.rows.push(RowState {
            key: key.clone(),
            ordinal,
        });
        ordinal
    }
}

/// The fill a row draws under the pointer: a chosen row keeps the wash that
/// marks it selected, so resting the pointer where a person is looking cannot
/// take the indicator away, and every other row takes the plain hover fill.
pub(crate) fn hover_fill(theme: &Theme, chosen: bool) -> u32 {
    if chosen {
        theme.primary_wash()
    } else {
        theme.active
    }
}

/// A sentence the list states in place of, or beside, its rows.
fn statement(look: &RosterLook<'_>, id: &'static str, text: String) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .role(Role::Label)
        .aria_label(text.clone())
        .px(px(8.))
        .py(px(6.))
        .text_size(px(look.ui.size - 1.))
        .text_color(rgb(look.theme.subtext()))
        .child(text)
}

/// What the list states instead of its rows when the reading listed no agent at
/// all: which machine that reading came from, and the one next step there.
///
/// A reading from this machine names no host, so the person's own computer is
/// never given another device's name. A reading from an SSH device names the
/// host its target holds, so the person is told about the computer they
/// selected rather than the one this window runs on. The step is something the
/// person does in a terminal of that machine: nothing here installs, starts or
/// types anything, and an agent appears only once its daemon reports one.
fn empty_text(host: &ConnectTarget) -> String {
    match host {
        ConnectTarget::Ssh { target, .. } => {
            fl!("briefing-list-empty-other", host = host_name(target))
        }
        // A session socket and a WSL distribution are daemons on this machine,
        // so no other machine is named for them.
        ConnectTarget::Local
        | ConnectTarget::Session { .. }
        | ConnectTarget::Socket(_)
        | ConnectTarget::Wsl { .. } => fl!("briefing-list-empty-this-machine"),
    }
}

/// What a row says the session asks of the person, in the words the client's
/// own catch-up examples pin. The detail says the label the same way, so one
/// session's row and its detail never disagree.
pub(crate) fn attention_text(label: Attention) -> String {
    match label {
        Attention::Working => fl!("briefing-attention-working"),
        Attention::Waiting => fl!("briefing-attention-waiting"),
        Attention::Finished => fl!("briefing-attention-finished"),
        Attention::Idle => fl!("briefing-attention-idle"),
        Attention::Failed => fl!("briefing-attention-failed"),
        Attention::Unknown => fl!("briefing-attention-unknown"),
        Attention::Offline => fl!("briefing-attention-offline"),
        Attention::Absent => fl!("briefing-attention-absent"),
    }
}

/// How long before the caller's clock the report behind a row was made. The
/// detail ages its own report with these words too.
pub(crate) fn age_text(age: Age) -> String {
    match age {
        Age::Elapsed { ms } => fl!("briefing-row-age", age = ago::text(ms / 1_000)),
        Age::Unstated => fl!("briefing-row-age-unstated"),
    }
}

/// Why no row of this reading is the session the person chose. The selection is
/// stated, never moved to a substitute row.
pub(crate) fn refusal_text(why: Refusal) -> String {
    match why {
        Refusal::Duplicate => fl!("briefing-chosen-duplicate"),
        Refusal::Empty => fl!("briefing-chosen-empty"),
        Refusal::Missing => fl!("briefing-chosen-missing"),
        Refusal::Unavailable => fl!("briefing-chosen-unavailable"),
        Refusal::Unidentified => fl!("briefing-chosen-unidentified"),
        Refusal::WrongHost => fl!("briefing-chosen-wrong-host"),
    }
}
