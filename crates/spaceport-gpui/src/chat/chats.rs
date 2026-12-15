// ABOUTME: Owns chat pane connections, presentation state, and pending file work.
// ABOUTME: Reconciles daemon targets and applies bounded conversation updates.
//! The chats a window attaches to: one per chat pane of its daemon, each
//! with its connection, retries, and the view state drawn from it.

use super::{
    Error, MAX_FAILURES, Result, Route, Source, Target,
    link::{Dial, Link},
    list::{self, Splice},
    prepared::Prepared,
    session::Session,
};
use crate::multiline_input::MultilineInput;
use crate::search_input::SearchInput;
use gpui::{App, Entity, FocusHandle, ListAlignment, ListState, Window, px};
use spaceport_chat_protocol::{Change, ClientMessage, Command, Cursor, EntryId, ServerMessage};
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

/// Messages applied per pane per poll, so a burst cannot stall a frame.
const POLL_BUDGET: usize = 512;
/// How far past the viewport the entry list lays rows out.
const OVERDRAW: f32 = 400.;
const FIRST_RETRY: Duration = Duration::from_millis(250);
const LAST_RETRY: Duration = Duration::from_secs(5);
/// Chats whose left-behind drafts and payloads a window keeps. No window shows
/// more panes than [`super::MAX_CHATS`] at once, so a shelf this deep only
/// overflows after chats left the window one after another.
pub(crate) const MAX_RETAINED: usize = super::MAX_CHATS;

/// Starts a connection to `target`'s program; tests connect elsewhere.
pub(crate) type Connect<'a> = dyn FnMut(&Target, Option<Cursor>) -> Result<Link> + 'a;

/// The connector the app uses: the program's endpoint by the id its pane
/// reported, a socket in this user's private directory or a named pipe, or
/// for a chat on an SSH host, `herdr-acp connect` run there over `ssh`. An
/// existing agent on this machine is observed by `program`, the same
/// `herdr-acp` new chats start with.
pub(crate) fn connect(
    target: &Target,
    program: &super::Program,
    since: Option<Cursor>,
) -> Result<Link> {
    Ok(Link::start(dial(target, program)?, since)?)
}

/// How [`connect`] reaches `target`, before anything is started.
pub(super) fn dial(target: &Target, program: &super::Program) -> Result<Dial> {
    let remote = |host: &str, args: &str| {
        let script = super::remote_program_script(args);
        spaceport_client::script_command(host, &script).map_err(spaceport_chat_core::Error::Remote)
    };
    Ok(match (&target.source, &target.route) {
        (Source::Program(endpoint), Route::Local) => Dial::Socket(
            spaceport_chat_protocol::endpoint_address(endpoint)
                .ok_or(spaceport_chat_core::Error::NoEndpointDir)?,
        ),
        (Source::Program(endpoint), Route::Ssh(host)) => {
            Dial::Process(remote(host, &format!("connect {endpoint}"))?)
        }
        (Source::Observed(binding), Route::Local) => {
            // Unlike a missing socket directory, this is not permanent:
            // the lookup started this tick may still be running.
            let mut command = spaceport_client::new_command(program.found()?);
            command.args(observe_args(binding, &target.pane_id));
            Dial::Process(command)
        }
        (Source::Observed(binding), Route::Ssh(host)) => {
            let args = observe_args(binding, &target.pane_id)
                .iter()
                .map(|arg| spaceport_client::shell_quote(arg))
                .collect::<Vec<_>>()
                .join(" ");
            Dial::Process(remote(host, &args)?)
        }
    })
}

/// The arguments `sheprd-acp` observes `binding`'s session with, reporting
/// to the pane `pane_id`.
fn observe_args(binding: &super::existing::Binding, pane_id: &str) -> [String; 7] {
    [
        "observe".to_owned(),
        binding.agent.name().to_owned(),
        binding.session_id.clone(),
        binding.pid.to_string(),
        binding.started_ticks.to_string(),
        "--pane".to_owned(),
        pane_id.to_owned(),
    ]
}

/// The menu open over a chat's header.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Menu {
    /// The agent's older list of session modes.
    Modes,
    /// The choices of one setting, by id.
    Setting(String),
    /// Every setting the header has no button for.
    Settings,
}

/// A menu while it is open, with the search field a long one carries, so
/// closing the menu drops the field as well.
struct OpenMenu {
    kind: Menu,
    /// The search field, with the subscription that redraws the menu as it
    /// changes.
    search: Option<(Entity<SearchInput>, gpui::Subscription)>,
}

/// Where a chat's connection to its program stands.
enum Phase {
    /// A failed attempt; connect again at this time.
    Backoff(Instant),
    /// Never connected; connect on the next reconcile.
    Due,
    /// Trying again cannot help, or the observed agent exited: no more
    /// attempts.
    Ended,
    /// Connected. Replacing the link drops it, which closes it.
    Linked(Link),
    /// A native fixture: no connection, and none is ever started.
    #[cfg(feature = "integration-test")]
    Preview,
}

/// What takes the user's typing in a chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChatInput {
    /// The chat's own composer, which sends prompts.
    Composer,
    /// Nothing: the transcript takes no prompts, and an inert focus keeps
    /// keys from reaching the terminal beneath the chat.
    ReadOnly,
    /// An observed live agent's own editor, in its terminal below the
    /// conversation. Its mirrored transcript is read-only as well.
    Terminal,
}

/// What the composer's round buttons do: Stop while the agent works, and
/// Send beside it once something is written, so neither hides the other.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ComposerButtons {
    /// Whether the send button sends: a prompt is written and the agent
    /// takes prompts.
    pub(crate) can_send: bool,
    /// Whether the send button shows. It shows while something is written,
    /// and whenever the agent is not working.
    pub(crate) show_send: bool,
    /// Whether the stop button shows, which stops the running turn and
    /// keeps both the draft and the queue.
    pub(crate) show_stop: bool,
}

pub(crate) struct ChatPane {
    /// Files the next prompt carries, in the order they were added.
    pub(crate) attachments: Vec<std::path::PathBuf>,
    /// What a first click on Clear Queue armed, so a second one drops the
    /// prompts it named and no others.
    pub(crate) clearing: super::clearing::Arming,
    /// What the composer's round buttons do; the poll keeps them current as
    /// the composer changes, since typing does not redraw the window.
    pub(crate) buttons: ComposerButtons,
    /// Which slash-command completion is selected.
    pub(crate) completion: usize,
    pub(crate) composer: Option<Entity<MultilineInput>>,
    /// The last command this window could not send.
    pub(crate) error: Option<String>,
    /// Thoughts shown in full.
    pub(crate) expanded: HashSet<EntryId>,
    failures: u32,
    pub(super) file_work: super::files::FileWork,
    /// Prompts sent from this window, for Up and Down to recall.
    pub(crate) history: spaceport_chat_protocol::assist::History,
    /// Bumped for each connection attempt, so a resize drag begun on an
    /// earlier connection is let go.
    generation: u64,
    /// How the list follows a streaming reply.
    pub(crate) glide: super::glide::Glide,
    pub(crate) list: ListState,
    list_keys: Vec<(EntryId, u64)>,
    list_snapshots: u64,
    menu: Option<OpenMenu>,
    /// The prompts this chat submitted and still owes an answer for, with the
    /// exact payload each carried.
    pub(crate) outbox: super::outgoing::Outbox,
    phase: Phase,
    pub(crate) prepared: Prepared,
    /// Drafts of the structured questions the agent is waiting on.
    pub(crate) questions: super::question_form::Forms,
    /// Whether the plan and changed files show beside the entries.
    pub(crate) rail: bool,
    /// A read-only overlay owns the keyboard without installing an input handler.
    pub(crate) read_only_focus: Option<FocusHandle>,
    /// Whether the table of running sub-agents and shells is open.
    pub(crate) running: crate::motion::Toggle,
    pub(crate) selection: super::selection::Selection,
    pub(crate) session: Session,
    /// Whether the steps running now show in full under the working row.
    pub(crate) steps: crate::motion::Toggle,
    pub(crate) target: Target,
    /// Expose more of an existing agent's original editor and dialogs inline.
    pub(crate) terminal_size: super::terminal::InputSize,
    pub(crate) text_drag: super::reader::Drag,
    pub(crate) text_focus: Option<FocusHandle>,
    pub(crate) text_geometry: super::view::selection::Geometry,
    /// The picture shown large over the chat, while one is.
    pub(crate) viewer: Option<super::view::viewer::Viewer>,
    /// Interactive message state, scoped to this pane and transcript revision.
    pub(crate) widgets: super::widgets::State,
}

impl ChatPane {
    /// What the composer's round buttons do with `text` in the field: Send
    /// once something is written, and Stop for as long as the agent works,
    /// whatever the field holds.
    pub(crate) fn buttons(&self, text: &str) -> ComposerButtons {
        let drafted =
            !text.trim().is_empty() || !self.attachments.is_empty() || self.uploading() > 0;
        let status = &self.session.transcript().status;
        let working = *status == spaceport_chat_protocol::Status::Working;
        ComposerButtons {
            can_send: drafted && status.accepts_prompts(),
            show_send: drafted || !working,
            show_stop: working,
        }
    }

    /// Whether a callback made for `target` at `cursor` still applies: the
    /// same binding and the same transcript epoch, not a replacement session.
    pub(crate) fn is_current(&self, target: &Target, cursor: Option<Cursor>) -> bool {
        super::files::is_current(&self.target, self.session.since(), target, cursor)
    }

    /// The handle that takes the chat's typing; its original terminal takes
    /// it instead for an observed agent.
    pub(crate) fn input_focus(&self, cx: &App) -> Option<FocusHandle> {
        match self.input() {
            ChatInput::Composer => self
                .composer
                .as_ref()
                .map(|input| input.read(cx).focus.clone()),
            ChatInput::ReadOnly => self.read_only_focus.clone(),
            ChatInput::Terminal => None,
        }
    }

    /// The menu open over the header.
    pub(crate) fn menu(&self) -> Option<&Menu> {
        self.menu.as_ref().map(|open| &open.kind)
    }

    /// The open menu's search field, when it is a long one.
    pub(crate) fn menu_search(&self) -> Option<&Entity<SearchInput>> {
        let (search, _) = self.menu.as_ref()?.search.as_ref()?;
        Some(search)
    }

    /// Whether the open menu's search field holds the keyboard.
    pub(crate) fn menu_search_focused(&self, window: &Window, cx: &App) -> bool {
        self.menu_search()
            .is_some_and(|search| search.read(cx).focus.is_focused(window))
    }

    /// Opens `kind` in place of any open menu, with the search field and
    /// redraw subscription of a long one.
    pub(crate) fn open_menu(
        &mut self,
        kind: Menu,
        search: Option<(Entity<SearchInput>, gpui::Subscription)>,
    ) {
        self.menu = Some(OpenMenu { kind, search });
    }

    /// Closes the open menu and its search field, returning whether one
    /// was open. Moving the keyboard is the caller's.
    pub(crate) fn close_menu(&mut self) -> bool {
        self.menu.take().is_some()
    }

    /// Every handle through which the chat holds the keyboard: its composer,
    /// its inert mirror focus, its selectable text, and a picture shown large.
    pub(crate) fn focus_handles<'a>(
        &'a self,
        cx: &'a App,
    ) -> impl Iterator<Item = FocusHandle> + 'a {
        self.composer
            .iter()
            .map(|input| input.read(cx).focus.clone())
            .chain(self.read_only_focus.iter().cloned())
            .chain(self.text_focus.iter().cloned())
            .chain(self.viewer.iter().map(|viewer| viewer.focus().clone()))
    }

    /// Whether a control of the pane's question form holds the keyboard.
    pub(crate) fn questions_focused(&self, window: &Window, cx: &App) -> bool {
        self.questions
            .cards()
            .iter()
            .any(|card| card.focused(cx, window))
    }

    /// Whether the user is reading, with the keyboard on the chat's text.
    pub(crate) fn reading(&self, window: &Window) -> bool {
        self.text_focus
            .as_ref()
            .is_some_and(|focus| focus.is_focused(window))
    }

    fn new(target: Target) -> Self {
        // `glide` follows the end rather than the list's own tail mode,
        // which jumps there with each chunk.
        let list = ListState::new(0, ListAlignment::Top, px(OVERDRAW));
        let glide = super::glide::Glide::new(&list);
        let mut prepared = Prepared::default();
        prepared.set_remote_links(!target.is_local());
        Self {
            attachments: Vec::new(),
            clearing: Default::default(),
            completion: 0,
            composer: None,
            error: None,
            expanded: HashSet::new(),
            failures: 0,
            file_work: Default::default(),
            generation: 0,
            glide,
            history: Default::default(),
            list,
            list_keys: Vec::new(),
            list_snapshots: 0,
            menu: None,
            outbox: Default::default(),
            phase: Phase::Due,
            prepared,
            questions: Default::default(),
            rail: true,
            read_only_focus: None,
            running: Default::default(),
            selection: Default::default(),
            buttons: ComposerButtons::default(),
            session: Session::default(),
            steps: Default::default(),
            target,
            terminal_size: Default::default(),
            text_drag: Default::default(),
            text_focus: None,
            text_geometry: Default::default(),
            viewer: None,
            widgets: Default::default(),
        }
    }

    /// Whether the view can stand in for the pane's terminal: it has a
    /// transcript, and its program is reachable or only briefly away.
    pub(crate) fn available(&self) -> bool {
        self.session.synced() && !matches!(self.phase, Phase::Ended) && self.failures < MAX_FAILURES
    }

    pub(crate) fn attached(&self) -> bool {
        match self.phase {
            Phase::Linked(_) => self.session.live(),
            #[cfg(feature = "integration-test")]
            Phase::Preview => self.session.live(),
            Phase::Backoff(_) | Phase::Due | Phase::Ended => false,
        }
    }

    #[cfg(test)]
    pub(crate) fn has_link(&self) -> bool {
        matches!(self.phase, Phase::Linked(_))
    }

    /// Whether to start a connection at `now`.
    fn due(&self, now: Instant) -> bool {
        match self.phase {
            Phase::Backoff(at) => at <= now,
            Phase::Due => true,
            Phase::Ended | Phase::Linked(_) => false,
            #[cfg(feature = "integration-test")]
            Phase::Preview => false,
        }
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// Takes back what this exact target left when its chat left the window:
    /// the draft its composer held, the files beside it, and the prompts it
    /// still owed an answer for. Nothing here moves to another target.
    fn adopt(&mut self, retained: Retained) {
        self.attachments = retained.attachments;
        self.composer = retained.composer;
        self.history = retained.history;
        self.outbox = retained.outbox;
    }

    /// Queues `command` for the program. It waits for its acknowledgement
    /// either way, so a command sent while reconnecting goes out with the
    /// next connection.
    pub(crate) fn send(&mut self, command: Command) -> Result<()> {
        // A command from this window settles whatever Clear Queue waited for.
        self.clearing.disarm();
        let message = self.session.submit(command)?;
        // Only a prompt carries words and files, so only a prompt keeps a
        // record; every other command is answered by the transcript itself.
        if let ClientMessage::Command { command, id } = &message
            && let Command::Prompt { text, attachments } = command
        {
            let epoch = self.session.since().map(|cursor| cursor.epoch);
            self.outbox
                .hold(&self.target, epoch, *id, text.clone(), attachments.clone());
        }
        self.dispatch();
        self.outbox.apply(self.session.take_concluded());
        Ok(())
    }

    /// Queue success only transfers ownership to the writer. Its receipt
    /// distinguishes an unsent command from an uncertain delivery.
    fn dispatch(&mut self) {
        let Phase::Linked(link) = &self.phase else {
            return;
        };
        if link.stopped() {
            return;
        }
        for message in self.session.resend() {
            if let Err(error) = link.send(message) {
                link.stop(error);
                break;
            }
        }
    }

    fn start(&mut self, now: Instant, connect: &mut Connect<'_>) {
        self.generation += 1;
        self.session.begin();
        match connect(&self.target, self.session.since()) {
            Ok(link) => self.phase = Phase::Linked(link),
            Err(error) => self.fail(&error, now),
        }
    }

    fn fail(&mut self, error: &Error, now: Instant) {
        tracing::debug!(%error, pane = %self.target.pane_id, "Chat connection ended");
        // Ended unless a retry is set below; this drops and closes the link.
        self.phase = Phase::Ended;
        // Only a failure to attach can have ended the connection's transcript.
        if let Error::Attach(error) = error {
            self.session.lost(error);
        }
        // A write the connection lost settles here, as one a person may still
        // take back.
        self.outbox.apply(self.session.take_concluded());
        // An answer waiting on this connection was never acknowledged, so the
        // form is editable again rather than wedged on a pending submission.
        self.questions.stop_sending();
        // No window here: `poll_chats_with` gives the keyboard back to the
        // composer when the closed menu's search field held it.
        self.close_menu();
        if error.permanent()
            || (matches!(self.target.source, Source::Observed(_))
                && matches!(
                    error,
                    Error::Attach(spaceport_chat_core::Error::Bye(
                        spaceport_chat_protocol::ByeReason::Exiting
                    ))
                ))
        {
            return;
        }
        // A stream that stopped fitting is fetched again at once, as a
        // snapshot; anything else backs off.
        let delay = if error.desynced() {
            Duration::ZERO
        } else {
            self.failures = self.failures.saturating_add(1);
            FIRST_RETRY
                .saturating_mul(1 << self.failures.min(5))
                .min(LAST_RETRY)
        };
        self.phase = Phase::Backoff(now + delay);
    }

    /// Applies what the link read, returning whether anything shown changed.
    fn poll(&mut self, now: Instant) -> bool {
        let Phase::Linked(link) = &self.phase else {
            return false;
        };
        let polled = link.poll(POLL_BUDGET);
        let mut changed = false;
        let mut end = None;
        // As of the last message that applied: one that does not fit makes
        // the session forget its position, which must not hide that the
        // connection was live until then.
        let mut live = self.session.live();
        for message in polled.messages {
            let resolved = match &message {
                ServerMessage::Change {
                    change: Change::QuestionResolved { id },
                    ..
                } => Some(*id),
                _ => None,
            };
            let refused = matches!(
                &message,
                ServerMessage::Ack {
                    rejected: Some(_),
                    ..
                }
            );
            let received = self.session.receive(message);
            self.file_work
                .synchronize(&self.target, self.session.since());
            match received {
                Ok(shown) => {
                    changed |= shown;
                    if let Some(id) = resolved {
                        changed |= self.questions.resolve(id);
                    }
                    if refused {
                        changed |= self.questions.stop_sending();
                    }
                    live = self.session.live();
                }
                Err(error) => {
                    // Do not reconnect until the old writer reports its
                    // final outcome. Stopping never waits on the UI thread.
                    if polled.end.is_some() {
                        end = Some(error);
                    } else {
                        link.stop(error);
                    }
                    break;
                }
            }
        }
        for outcome in polled.writes {
            changed |= self.session.delivered(outcome);
        }
        // What the program answered leaves the payload's record, or marks it
        // as one a person may still take back.
        self.outbox.apply(self.session.take_concluded());
        if live {
            self.failures = 0;
        }
        if let Some(error) = end.or(polled.end) {
            self.fail(&Error::Attach(error), now);
            changed = true;
        }
        self.dispatch();
        if changed {
            self.sync_view();
        }
        changed
    }

    /// Brings the list and the prepared bodies up to the transcript.
    fn sync_view(&mut self) {
        let keys = self.session.keys();
        if self.list_snapshots != self.session.snapshots() {
            self.list_snapshots = self.session.snapshots();
            self.prepared.clear();
            self.selection.clear();
            self.text_geometry.clear();
            self.text_drag = Default::default();
            self.widgets.clear();
            self.restart_list(&keys);
        } else {
            match list::splices(&self.list_keys, &keys) {
                Some(splices) => {
                    if self.list_keys.last() != keys.last() {
                        self.glide.note_output();
                    }
                    let dropped_front = splices
                        .iter()
                        .any(|Splice { range, count }| *count == 0 && range.start == 0);
                    for Splice { range, count } in splices {
                        super::glide::splice_in_place(&self.list, range, count);
                    }
                    if dropped_front {
                        // The oldest entries left, so the boundary above the
                        // first row kept is drawn there now: measure that row
                        // again rather than trust the height it had without it.
                        self.list.remeasure_items(0..1);
                    }
                }
                None => self.restart_list(&keys),
            }
        }
        self.list_keys = keys;
        self.refresh_text();
        self.widgets.retain(&self.prepared);
    }

    /// Starts the list over for `keys`: at its end, unless the user left it
    /// above the end and the entry they were reading is still there, as it
    /// is when a reconnect sends the same transcript again.
    fn restart_list(&mut self, keys: &[(EntryId, u64)]) {
        let tail_changed = self.session.take_tail_changed();
        let top = self.list.logical_scroll_top();
        let place = self
            .glide
            .stopped()
            .then(|| self.list_keys.get(top.item_ix))
            .flatten()
            .and_then(|(reading, _)| keys.iter().position(|(id, _)| id == reading));
        self.list.reset(keys.len());
        match place {
            Some(item_ix) => {
                self.list.scroll_to(gpui::ListOffset { item_ix, ..top });
                if tail_changed
                    || self.list_keys.last().map(|key| key.0) != keys.last().map(|key| key.0)
                {
                    self.glide.note_output();
                }
            }
            None => self.glide.reset(&self.list),
        }
    }

    /// Redraws one entry, such as a thought folding open.
    pub(crate) fn remeasure(&self, id: EntryId) {
        if let Some(index) = self.list_keys.iter().position(|(entry, _)| *entry == id) {
            super::glide::splice_in_place(&self.list, index..index + 1, 1);
        }
    }

    /// Who this chat talks to and what owns its input, as the header states
    /// it.
    pub(crate) fn identity(&self) -> super::identity::Identity {
        super::identity::Identity::of(&self.target, self.session.transcript(), self.input())
    }

    /// What takes the user's typing for this chat. Everything that asks,
    /// `chat status` included, asks here.
    pub(crate) fn input(&self) -> ChatInput {
        match &self.target.source {
            Source::Observed(_) => ChatInput::Terminal,
            Source::Program(_) if self.session.transcript().read_only => ChatInput::ReadOnly,
            Source::Program(_) => ChatInput::Composer,
        }
    }

    /// Opens a folded card or folds an open one, then redraws it.
    pub(crate) fn toggle_expanded(&mut self, id: EntryId) {
        if !self.expanded.remove(&id) {
            self.expanded.insert(id);
        }
        self.refresh_text();
        self.remeasure(id);
    }

    /// Reprojects the selectable text after the transcript changes, or after
    /// folding a card changes what can be selected without changing it. Only
    /// entries whose visible content changed are reprojected.
    pub(crate) fn refresh_text(&mut self) {
        self.prepared.set_expanded(&self.expanded);
        self.prepared
            .update(self.session.transcript(), &self.list_keys);
        self.selection.validate(self.prepared.text());
    }
}

/// A tab strip's deck of agents under "+": how far it is dealt, and where
/// the pointer is. Over "+" or over the cards, it stays dealt.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LauncherDeck {
    pub(crate) group: crate::browser::GroupId,
    pub(crate) over_cards: bool,
    pub(crate) over_plus: bool,
    pub(crate) toggle: crate::motion::Toggle,
    /// The side it deals toward, chosen as it starts to deal.
    pub(crate) toward: Toward,
}

/// The side of "+" a deck deals its agents out to: the right while the
/// window has room there for all of them, else the left, over the tabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Toward {
    Left,
    #[default]
    Right,
}

/// What a chat leaves behind when its pane leaves the window: the draft its
/// person had not sent, the files beside it, and the prompts it still owes an
/// answer for. It is held for the exact target it was made for, so none of it
/// is ever handed to a replacement pane, program, host, or conversation.
struct Retained {
    attachments: Vec<std::path::PathBuf>,
    /// The composer, with the text it held.
    composer: Option<Entity<MultilineInput>>,
    /// Prompts sent from this pane, for Up and Down to recall.
    history: spaceport_chat_protocol::assist::History,
    outbox: super::outgoing::Outbox,
    target: Target,
}

impl Retained {
    /// What `pane` holds for its person, as the chat leaves the window.
    fn take(pane: &mut ChatPane) -> Self {
        // This window can no longer see an answer for a prompt still waiting.
        pane.outbox.abandon();
        Self {
            attachments: std::mem::take(&mut pane.attachments),
            composer: pane.composer.take(),
            history: std::mem::take(&mut pane.history),
            outbox: std::mem::take(&mut pane.outbox),
            target: pane.target.clone(),
        }
    }

    /// Whether it holds nothing a person could lose: no composer, no files
    /// beside it, and no prompt waiting for an answer. A composer's text
    /// cannot be read here, so an entry holding one is never taken as empty.
    fn empty(&self) -> bool {
        self.composer.is_none() && self.attachments.is_empty() && self.outbox.submissions.is_empty()
    }
}

/// Keeps what a chat left behind, bounded. A chat that left with nothing to
/// lose is not kept at all: a place on the shelf belongs to a chat that holds
/// something a person can still use. Past the bound, the oldest entry goes.
fn shelve(shelf: &mut Vec<Retained>, leaving: Retained) {
    if leaving.empty() {
        return;
    }
    if shelf.len() >= MAX_RETAINED {
        shelf.remove(0);
    }
    shelf.push(leaving);
}

/// Every chat pane of the window's daemon, in its snapshot's order.
#[derive(Default)]
pub(crate) struct Chats {
    /// The agents installed on each host new chats may start on.
    pub(crate) agents: super::harnesses::Harnesses,
    /// Exact CLI sessions already running in this connected daemon's panes.
    pub(crate) existing: super::existing::Existing,
    /// The agent a chat was last started with, which the strips' one-button
    /// launcher offers first.
    pub(crate) last_started: Option<spaceport_chat_protocol::Agent>,
    /// The strip whose launcher shows its hidden agents under the pointer.
    pub(crate) launcher_open: Option<crate::browser::GroupId>,
    /// The strip whose "+" deals its agents out, and how far it has.
    pub(crate) launcher_deck: Option<LauncherDeck>,
    /// The layout the lists' rows were last measured in.
    measured: crate::config::ChatLayoutMode,
    /// The locale the panes' prepared text was last drawn in.
    measured_locale: Option<spaceport_i18n::Locale>,
    measured_width: u16,
    panes: Vec<ChatPane>,
    /// The `herdr-acp` new chats run.
    pub(crate) program: super::Program,
    /// Exact pane/process/host targets the user turned back to their terminal.
    /// Two panes may legitimately observe the same session.
    raw: HashSet<Target>,
    /// Textures of panes no longer attached, for the window to drop.
    released: Vec<std::sync::Arc<gpui::RenderImage>>,
    /// What chats that left the window kept: a draft, its files, and the
    /// prompts they still owe an answer for, each for its exact target.
    retained: Vec<Retained>,
    /// The second a running turn's timer last redrew at.
    pub(crate) ticked: u64,
    /// A new chat whose tab is being made.
    pub(crate) starting: Option<super::start::Starting>,
}

impl Chats {
    /// A native fixture with the normal reducer, prepared bodies, and list;
    /// no connection, daemon, agent process, or personal settings.
    #[cfg(feature = "integration-test")]
    pub(super) fn preview(
        &mut self,
        target: Target,
        transcript: spaceport_chat_protocol::Transcript,
    ) -> Result<()> {
        let mut pane = ChatPane::new(target);
        pane.phase = Phase::Preview;
        pane.session.begin();
        pane.session.receive(ServerMessage::Welcome {
            agent: transcript.agent.clone(),
            pane: Some(pane.target.pane_id.clone()),
            questions: None,
            version: spaceport_chat_protocol::VERSION,
        })?;
        pane.session.receive(ServerMessage::Snapshot {
            cursor: Cursor::new_epoch(),
            transcript: Box::new(transcript),
        })?;
        pane.sync_view();
        pane.list.set_follow_mode(gpui::FollowMode::Normal);
        pane.list.scroll_to(gpui::ListOffset {
            item_ix: 0,
            offset_in_item: px(0.),
        });
        pane.rail = false;
        self.panes = vec![pane];
        Ok(())
    }

    /// Measures every list's rows again once the layout they are drawn in
    /// changed, since each layout gives a row its own height. Says whether
    /// it did.
    pub(crate) fn relayout(&mut self, layout: crate::config::ChatLayoutMode) -> bool {
        if self.measured == layout {
            return false;
        }
        self.measured = layout;
        for pane in &self.panes {
            pane.list.remeasure();
        }
        true
    }

    /// Prepares every pane's text again once the shown language changed:
    /// labels such as a question's heading or a cut answer's note are
    /// written into the prepared bodies and their selectable text. Says
    /// whether it did.
    pub(crate) fn relocale(&mut self, locale: Option<spaceport_i18n::Locale>) -> bool {
        if self.measured_locale == locale {
            return false;
        }
        // The first locale seen prepared nothing yet in another language.
        let first = self.measured_locale.is_none();
        self.measured_locale = locale;
        if first {
            return false;
        }
        for pane in &mut self.panes {
            pane.prepared.forget_text();
            pane.refresh_text();
            pane.list.remeasure();
        }
        true
    }

    pub(crate) fn rewidth(&mut self, width: u16) -> bool {
        if self.measured_width == width {
            return false;
        }
        self.measured_width = width;
        for pane in &self.panes {
            pane.list.remeasure();
        }
        true
    }

    /// Moves each list a frame's step toward its end while it follows a
    /// reply, or with `smooth` off all the way there, and says whether to
    /// draw another frame.
    pub(crate) fn glide(&mut self, now: Instant, smooth: bool) -> bool {
        let mut more = false;
        for pane in &mut self.panes {
            if pane.selection.is_selecting() {
                more |= pane.tick_text_drag(now);
            } else if pane.selection.is_empty() {
                more |= pane.glide.tick(&pane.list, now, smooth);
            }
        }
        more
    }

    /// Attaches to `targets` and detaches from every other pane, then
    /// starts the connections that are due.
    pub(crate) fn reconcile(
        &mut self,
        targets: Vec<Target>,
        now: Instant,
        connect: &mut Connect<'_>,
    ) -> bool {
        let before = self.panes.len();
        let released = &mut self.released;
        let retained = &mut self.retained;
        self.panes.retain_mut(|pane| {
            let keep = targets.contains(&pane.target);
            if !keep {
                pane.prepared.visuals.clear();
                released.extend(pane.prepared.visuals.take_released());
                // A chat that leaves the window keeps what its person had
                // not sent, and the prompts it still owes an answer for.
                shelve(retained, Retained::take(pane));
            }
            keep
        });
        let mut changed = self.panes.len() != before;
        let mut panes = Vec::with_capacity(targets.len());
        for target in targets {
            let index = self.panes.iter().position(|pane| pane.target == target);
            panes.push(match index {
                Some(index) => self.panes.swap_remove(index),
                None => {
                    changed = true;
                    let mut pane = ChatPane::new(target.clone());
                    // Only the same exact target takes back what a chat left,
                    // never a replacement in the same pane.
                    if let Some(index) = self
                        .retained
                        .iter()
                        .position(|retained| retained.target == target)
                    {
                        pane.adopt(self.retained.remove(index));
                    }
                    pane
                }
            });
        }
        self.panes = panes;
        let targets: HashSet<&Target> = self.panes.iter().map(|pane| &pane.target).collect();
        self.raw.retain(|target| targets.contains(target));
        for pane in &mut self.panes {
            if pane.due(now) {
                pane.start(now, connect);
            }
        }
        changed
    }

    /// Applies what every link read; whether anything shown changed.
    pub(crate) fn poll(&mut self, now: Instant) -> bool {
        self.panes
            .iter_mut()
            .fold(false, |changed, pane| pane.poll(now) | changed)
    }

    pub(crate) fn take_released(&mut self) -> Vec<std::sync::Arc<gpui::RenderImage>> {
        std::mem::take(&mut self.released)
    }

    pub(crate) fn panes(&self) -> impl Iterator<Item = &ChatPane> {
        self.panes.iter()
    }

    pub(crate) fn panes_mut(&mut self) -> impl Iterator<Item = &mut ChatPane> {
        self.panes.iter_mut()
    }

    pub(crate) fn pane(&self, pane_id: &str) -> Option<&ChatPane> {
        self.panes
            .iter()
            .find(|pane| pane.target.pane_id == pane_id)
    }

    pub(crate) fn pane_mut(&mut self, pane_id: &str) -> Option<&mut ChatPane> {
        self.panes
            .iter_mut()
            .find(|pane| pane.target.pane_id == pane_id)
    }

    /// Whether `pane_id` shows the chat view rather than its terminal.
    pub(crate) fn shown(&self, pane_id: &str) -> bool {
        self.pane(pane_id)
            .is_some_and(|pane| pane.available() && !self.raw.contains(&pane.target))
    }

    /// Whether the user turned `pane_id` back to its terminal.
    pub(crate) fn raw(&self, pane_id: &str) -> bool {
        self.pane(pane_id)
            .is_some_and(|pane| self.raw.contains(&pane.target))
    }

    /// Shows the chat view over `pane_id`, or its terminal; `false` when the
    /// pane has no chat to show.
    pub(crate) fn set_raw(&mut self, pane_id: &str, raw: bool) -> bool {
        let Some(target) = self.pane(pane_id).map(|pane| pane.target.clone()) else {
            return false;
        };
        if raw {
            self.raw.insert(target);
        } else {
            self.raw.remove(&target);
        }
        true
    }
}
