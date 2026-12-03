//! The pane menu's process list: every process under the pane with its CPU
//! and memory, refreshed while open, and ending the chosen ones after a
//! confirmation. The worker does the listing and signalling; this side only
//! keeps what it last reported and what the user chose.
//!
//! The page belongs to the pane menu, but two menus open it: the pane menu
//! over a Herdr pane, whose daemon's CLI names the pane's process, and a
//! herdr-core pane's menu over that pane's terminal, whose pid the core
//! reports. [`Owner`] says which pane the list is about, and so how it is
//! fenced once the pane or the connection it belongs to is gone.

mod view;

#[cfg(test)]
mod tests;

use crate::core_terminals::menu::NAME_LABEL;
use crate::i18n::fl;
use crate::{
    SpaceportWindow,
    browser::TabId,
    menu::Page,
    processes::{Identity, Listing, Outcome, Refusal, Source, Update, Watch},
    window::Flash,
};
use gpui::{prelude::*, *};
use spaceport_backend::TerminalId;
use std::collections::BTreeSet;

/// The pane a process list belongs to, and what says it is still the one the
/// page was opened on.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Owner {
    /// The pane menu's Herdr pane, fenced by the connection's snapshot.
    Herdr,
    /// A herdr-core pane's menu, fenced by the tab that still shows its
    /// terminal.
    Core { tab: TabId, terminal: TerminalId },
}

/// The process page's state: what the worker last listed, and what the user
/// chose, over the pane [`Owner`] names.
pub(crate) struct PaneProcesses {
    owner: Owner,
    /// The pane or terminal, as the page's header names it.
    name: String,
    /// None once the list stopped updating.
    watch: Option<Watch>,
    listing: Option<Listing>,
    /// Exactly the processes the user chose, pid and start time.
    chosen: BTreeSet<Identity>,
    /// The keyboard's row, kept in view.
    cursor: Option<usize>,
    scroll: ScrollHandle,
    error: Option<String>,
    /// What the last kill did.
    report: Option<String>,
    /// A kill is with the worker.
    ending: bool,
}

impl PaneProcesses {
    fn new(watch: Watch, owner: Owner, name: String) -> Self {
        Self {
            owner,
            name,
            watch: Some(watch),
            listing: None,
            chosen: BTreeSet::new(),
            cursor: None,
            scroll: ScrollHandle::new(),
            error: None,
            report: None,
            ending: false,
        }
    }

    /// The list under the pane menu's Herdr pane.
    fn herdr(watch: Watch, name: String) -> Self {
        Self::new(watch, Owner::Herdr, name)
    }

    /// The list under a herdr-core pane's menu: the same page, rooted at the
    /// pid its core reported, and fenced by the tab that shows it.
    pub(crate) fn core(watch: Watch, tab: TabId, terminal: TerminalId, name: String) -> Self {
        Self::new(watch, Owner::Core { tab, terminal }, name)
    }

    fn stop(&mut self, error: &crate::Error) {
        self.watch = None;
        self.ending = false;
        self.error = Some(describe(error));
    }

    fn apply(&mut self, update: Update) {
        match update {
            Update::Listing(Ok(listing)) => {
                // A chosen process that exited, or whose pid now names
                // another, is no longer offered for ending.
                self.chosen.retain(|identity| listing.contains(*identity));
                self.cursor = self
                    .cursor
                    .map(|cursor| cursor.min(listing.rows.len().saturating_sub(1)));
                self.listing = Some(listing);
                self.error = None;
            }
            Update::Listing(Err(error)) => self.error = Some(describe(&error)),
            Update::Killed(outcomes) => {
                self.ending = false;
                for (identity, outcome) in &outcomes {
                    if *outcome == Outcome::Signalled {
                        self.chosen.remove(identity);
                    }
                }
                self.report = Some(report(&outcomes));
            }
        }
    }

    /// Whether `identity` can be chosen: listed, and not the pane's own process.
    fn choosable(&self, identity: Identity) -> bool {
        self.listing
            .as_ref()
            .is_some_and(|listing| listing.root() != Some(identity) && listing.contains(identity))
    }

    fn toggle(&mut self, identity: Identity) {
        if !self.chosen.remove(&identity) && self.choosable(identity) {
            self.chosen.insert(identity);
        }
    }

    /// The chosen rows, in the tree's order, for the confirmation.
    fn chosen_rows(&self) -> impl Iterator<Item = &crate::processes::Row> {
        self.listing
            .iter()
            .flat_map(|listing| &listing.rows)
            .filter(|row| self.chosen.contains(&row.entry.identity))
    }
}

/// The display boundary: the message, then each cause.
fn describe(error: &crate::Error) -> String {
    let mut text = error.to_string();
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        text.push(' ');
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

fn report(outcomes: &[(Identity, Outcome)]) -> String {
    let count = |wanted: fn(&Outcome) -> bool| outcomes.iter().filter(|(_, o)| wanted(o)).count();
    let mut parts = Vec::new();
    let signalled = count(|o| *o == Outcome::Signalled);
    if signalled > 0 {
        parts.push(fl!("pane-menu-processes-signalled", count = signalled));
    }
    let exited = count(|o| *o == Outcome::Refused(Refusal::Exited));
    if exited > 0 {
        parts.push(fl!("pane-menu-processes-exited", count = exited));
    }
    let moved = count(|o| {
        matches!(
            o,
            Outcome::Refused(Refusal::Elsewhere | Refusal::Root | Refusal::RootExited)
        )
    });
    if moved > 0 {
        parts.push(fl!("pane-menu-processes-moved", count = moved));
    }
    let failed = count(|o| *o == Outcome::Failed);
    if failed > 0 {
        parts.push(fl!("pane-menu-processes-failed", count = failed));
    }
    parts.join(" ")
}

/// Share of one core: whole percents once they are large.
pub(super) fn cpu_text(cpu: Option<f32>) -> String {
    match cpu {
        None => "–".into(),
        Some(cpu) if cpu < 9.95 => format!("{cpu:.1}%"),
        Some(cpu) => format!("{cpu:.0}%"),
    }
}

pub(super) fn memory_text(bytes: u64) -> String {
    const MIB: f64 = (1u64 << 20) as f64;
    let mib = bytes as f64 / MIB;
    if mib >= 1024. {
        fl!(
            "pane-menu-processes-gigabytes",
            size = format!("{:.1}", mib / 1024.)
        )
    } else if mib >= 10. {
        fl!("pane-menu-processes-megabytes", size = format!("{mib:.0}"))
    } else {
        fl!("pane-menu-processes-megabytes", size = format!("{mib:.1}"))
    }
}

impl SpaceportWindow {
    pub(super) fn open_pane_processes(&mut self, cx: &mut Context<Self>) {
        let Some(pane) = &mut self.menu.pane else {
            return;
        };
        let Some(daemon) = pane.daemon.clone() else {
            return;
        };
        let source = Source::Herdr {
            daemon,
            pane: pane.target.pane.clone(),
        };
        match Watch::start(source) {
            Ok(watch) => self.show_pane_processes(watch, cx),
            Err(error) => {
                pane.error = Some(describe(&error));
                cx.notify();
            }
        }
    }

    pub(super) fn show_pane_processes(&mut self, watch: Watch, cx: &mut Context<Self>) {
        let Some(pane) = &mut self.menu.pane else {
            return;
        };
        let name = pane.target.label.clone();
        pane.error = None;
        self.show_processes(PaneProcesses::herdr(watch, name), cx);
    }

    /// Opens the same page over a herdr-core pane of `tab`: its tree is rooted
    /// at the pid the core reported for the terminal, so nothing is asked of a
    /// CLI, and the foreground job the core named is the marked row.
    pub(crate) fn open_core_pane_processes(
        &mut self,
        tab: TabId,
        terminal: TerminalId,
        cx: &mut Context<Self>,
    ) {
        // Another window may have closed the pane since the menu was asked for.
        if !self.core_pane_shown(tab, &terminal, cx) {
            return;
        }
        let Some(info) = self.core_terminal_info(&terminal) else {
            return;
        };
        let Some(root) = info.pid else {
            return;
        };
        let source = Source::Core {
            root,
            foreground: info.foreground.as_ref().map(|foreground| foreground.pid),
            terminal: terminal.to_string(),
        };
        let name = info.labels.get(NAME_LABEL).cloned().unwrap_or_default();
        match Watch::start(source) {
            Ok(watch) => self.show_processes(PaneProcesses::core(watch, tab, terminal, name), cx),
            Err(error) => self.show_flash(Flash::warning(describe(&error)), cx),
        }
    }

    /// Shows the process page over `processes`, whose worker sends its answers.
    pub(crate) fn show_processes(&mut self, processes: PaneProcesses, cx: &mut Context<Self>) {
        self.menu.processes = Some(processes);
        self.menu.page = Some(Page::PaneProcesses);
        cx.notify();
    }

    /// The process page, drawn for whichever menu opened it.
    pub(crate) fn render_processes(&self, cx: &mut Context<Self>) -> Div {
        let Some(processes) = self.menu.processes.as_ref() else {
            return div();
        };
        match self.menu.page {
            Some(Page::KillProcesses) => self.render_kill_processes(processes, cx),
            _ => self.render_pane_processes(processes, cx),
        }
    }

    /// Takes the worker's answers, and stops it once the pane or the
    /// connection it belongs to is gone.
    pub(crate) fn poll_pane_processes(&mut self, cx: &mut Context<Self>) {
        let Some(owner) = self
            .menu
            .processes
            .as_ref()
            .filter(|processes| processes.watch.is_some())
            .map(|processes| processes.owner.clone())
        else {
            return;
        };
        let current = self.processes_fenced(&owner, cx);
        let Some(processes) = self.menu.processes.as_mut() else {
            return;
        };
        if let Err(error) = current {
            processes.stop(&error);
            self.leave_kill_confirmation();
            cx.notify();
            return;
        }
        let mut changed = false;
        while let Some(watch) = &processes.watch {
            match watch.try_update() {
                Ok(Some(update)) => {
                    let killed = matches!(update, Update::Killed(_));
                    processes.apply(update);
                    changed = true;
                    if killed {
                        self.leave_kill_confirmation();
                        break;
                    }
                }
                Ok(None) => break,
                Err(error) => {
                    processes.stop(&error);
                    changed = true;
                }
            }
        }
        if changed {
            cx.notify();
        }
    }

    /// Whether the pane the page was opened on is still the one it names: the
    /// connection it was opened under, and the pane itself.
    fn processes_fenced(&self, owner: &Owner, cx: &App) -> crate::Result<()> {
        match owner {
            Owner::Herdr => self.validate_pane_target().map(drop),
            Owner::Core { tab, terminal } => match self.core_pane_shown(*tab, terminal, cx) {
                true => Ok(()),
                false => Err(crate::Error::StalePane),
            },
        }
    }

    fn leave_kill_confirmation(&mut self) {
        if self.menu.page == Some(Page::KillProcesses) {
            self.menu.page = Some(Page::PaneProcesses);
        }
    }

    fn toggle_pane_process(&mut self, identity: Identity, cx: &mut Context<Self>) {
        if let Some(processes) = &mut self.menu.processes {
            processes.toggle(identity);
            cx.notify();
        }
    }

    fn confirm_pane_processes(&mut self, cx: &mut Context<Self>) {
        if self
            .menu
            .processes
            .as_ref()
            .is_some_and(|processes| !processes.chosen.is_empty() && !processes.ending)
        {
            self.menu.page = Some(Page::KillProcesses);
            cx.notify();
        }
    }

    fn end_pane_processes(&mut self, cx: &mut Context<Self>) {
        let Some(owner) = self
            .menu
            .processes
            .as_ref()
            .map(|processes| processes.owner.clone())
        else {
            return;
        };
        let current = self.processes_fenced(&owner, cx);
        let Some(processes) = self.menu.processes.as_mut() else {
            return;
        };
        if processes.ending || processes.chosen.is_empty() {
            return;
        }
        let sent = current.and_then(|()| {
            processes
                .watch
                .as_ref()
                .ok_or(crate::processes::Error::Stopped)?
                .kill(processes.chosen.iter().copied().collect())
        });
        match sent {
            Ok(()) => {
                processes.ending = true;
                processes.report = None;
            }
            Err(error) => processes.error = Some(describe(&error)),
        }
        self.leave_kill_confirmation();
        cx.notify();
    }

    /// Keys on the process pages: Escape closes the list or leaves the
    /// confirmation, Enter confirms the chosen rows and then ends them.
    pub(crate) fn processes_page_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        if key == "escape" && self.menu.page == Some(Page::PaneProcesses) {
            self.dismiss_menu(window, cx);
        } else if !self.pane_processes_key(key, cx) {
            return;
        }
        cx.stop_propagation();
        window.prevent_default();
    }

    /// Keys on the process pages; false for keys they leave alone.
    fn pane_processes_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let confirming = self.menu.page == Some(Page::KillProcesses);
        let Some(processes) = &mut self.menu.processes else {
            return false;
        };
        match key {
            "escape" if confirming => self.leave_kill_confirmation(),
            "enter" if confirming => self.end_pane_processes(cx),
            "enter" => self.confirm_pane_processes(cx),
            "up" | "down" if !confirming => {
                let count = processes.listing.as_ref().map_or(0, |l| l.rows.len());
                if count == 0 {
                    return true;
                }
                processes.cursor = Some(match (processes.cursor, key) {
                    (None, "up") => count - 1,
                    (None, _) => 0,
                    (Some(i), "up") => (i + count - 1) % count,
                    (Some(i), _) => (i + 1) % count,
                });
                if let Some(cursor) = processes.cursor {
                    processes.scroll.scroll_to_item(cursor);
                }
            }
            "space" if !confirming => {
                if let Some(identity) = processes.cursor.and_then(|cursor| {
                    processes
                        .listing
                        .as_ref()?
                        .rows
                        .get(cursor)
                        .map(|row| row.entry.identity)
                }) {
                    processes.toggle(identity);
                }
            }
            _ => return false,
        }
        cx.notify();
        true
    }
}
