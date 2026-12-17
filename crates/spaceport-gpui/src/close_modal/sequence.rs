//! Closing several tabs one after another, as Close Others does. Each tab
//! closes as its own close button would: a page at once, and a Herdr tab or a
//! herdr-core tab through its confirmation. The next tab waits for the one
//! before it to be gone and the connection's surface barrier to settle, so two
//! dialogs never overlap, and a close the user declines ends the run
//! with the tabs that are left still open.

use crate::{
    SpaceportWindow,
    browser::{CloseRun, Pick, Store},
    menu::Page,
};
use gpui::{App, Context, Window};
use std::time::{Duration, Instant};

/// How long a close the daemon was sent may go unanswered before the run
/// gives up rather than wait on a tab that is not going away.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(5);

impl SpaceportWindow {
    /// Closes `tabs` of the focused workspace in order.
    pub(crate) fn close_tabs(
        &mut self,
        tabs: Vec<Pick>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(workspace) = self.active_browser_key(cx) else {
            return;
        };
        self.browser.closing = Some(CloseRun {
            workspace,
            rest: tabs.into(),
            current: None,
            sent: None,
        });
        self.advance_close_run(window, cx);
    }

    /// Records that the close of Herdr tab `tab` went to the daemon, so a run
    /// waiting on it knows the dialog was accepted rather than declined.
    pub(crate) fn close_sent(&mut self, tab: &str) {
        if let Some(run) = &mut self.browser.closing
            && run.current.as_ref() == Some(&Pick::Herdr(tab.to_owned()))
        {
            run.sent = Some(Instant::now());
        }
    }

    /// Whether the close confirmation is open for `pick`.
    fn confirming(&self, pick: &Pick) -> bool {
        self.menu.page == Some(Page::ConfirmClose)
            && self
                .menu
                .close
                .as_ref()
                .is_some_and(|close| close.targets(pick))
    }

    /// Whether `pick` is still a tab this window could close: a Herdr tab its
    /// connection reports, or an app tab its store holds.
    fn tab_open(&self, pick: &Pick, cx: &App) -> bool {
        match pick {
            Pick::Herdr(tab) => self
                .live
                .snapshot
                .as_ref()
                .is_some_and(|snapshot| snapshot.tabs.iter().any(|open| open.tab_id == *tab)),
            Pick::Page(id) => cx
                .try_global::<Store>()
                .is_some_and(|store| store.get(*id).is_some()),
        }
    }

    /// Takes the run as far as it can go without the user or the daemon: on
    /// every tick, and when it starts.
    pub(crate) fn advance_close_run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut run) = self.browser.closing.take() else {
            return;
        };
        // Leaving the workspace ends the run.
        if self.active_browser_key(cx).as_ref() != Some(&run.workspace) {
            return;
        }
        loop {
            if let Some(pick) = run.current.clone() {
                if !self.tab_open(&pick, cx) {
                    run.current = None;
                    run.sent = None;
                    continue;
                }
                let answering = run.sent.is_some_and(|sent| sent.elapsed() < ANSWER_TIMEOUT);
                if self.confirming(&pick) || answering {
                    break;
                }
                // Declined, or never answered: the rest stay open.
                return;
            }
            // Removing a tab from the snapshot does not acknowledge its
            // close's surface barrier. An immediate close would fail its
            // readiness check and leave an error dialog instead of waiting.
            if matches!(run.rest.front(), Some(Pick::Herdr(_))) && !self.input_ready() {
                break;
            }
            match run.rest.pop_front() {
                None => return,
                Some(pick) => {
                    run.current = Some(pick.clone());
                    run.sent = None;
                    // In place while the close is presented, which may send
                    // it at once.
                    self.browser.closing = Some(run);
                    match &pick {
                        Pick::Herdr(tab) => self.open_tab_close(tab, window, cx),
                        Pick::Page(id) => self.close_tab(*id, window, cx),
                    }
                    let Some(presented) = self.browser.closing.take() else {
                        return;
                    };
                    run = presented;
                }
            }
        }
        self.browser.closing = Some(run);
    }
}
