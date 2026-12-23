// ABOUTME: Publish one terminal's prepared frames to its window.
// ABOUTME: Bound command batches and discard queued work on cancellation.
//! One thread per shown terminal. It owns the attached `Terminal`, whatever
//! backend made it, applies the view's commands between waits for output,
//! and keeps the latest screen in a mailbox the window reads on its tick.
//! Nothing here runs on the UI thread, and the UI never waits for it.

use super::screen::Screen;
#[cfg(test)]
mod tests;
use spaceport_backend::{
    Backend, ClientPaneInputEvent, Refusal, Role, Size, SurfaceUpdate, Terminal, TerminalId,
};
use std::{
    cell::RefCell,
    sync::{
        Arc, Mutex, PoisonError, Weak,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

/// How long a wait for output lasts before queued commands are applied.
const POLL: Duration = Duration::from_millis(8);
/// Commands queued for one terminal; typing faster than this drops keys
/// with a warning rather than growing without bound.
const MAX_COMMANDS: usize = 256;

/// What the view asks of its terminal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Focus(bool),
    Input(ClientPaneInputEvent),
    Resize(Size),
    ScrollBy(i32),
    ScrollTo(u64),
}

impl Command {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn blocks_parking(&self) -> bool {
        matches!(self, Self::Input(_) | Self::Resize(_))
    }
}

/// The latest screen, and whether the window has seen it.
#[derive(Default)]
pub(crate) struct Mailbox {
    changed: AtomicBool,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    parked: AtomicBool,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pending_writes: std::sync::atomic::AtomicUsize,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    read_loss: std::sync::OnceLock<(std::time::Instant, u64)>,
    screen: Mutex<Screen>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    sibling: AtomicBool,
    stop: AtomicBool,
}

/// The Rex client failure behind a terminal error, whichever layer raised it:
/// a Rex attachment and its terminal refuse as the runtime's `terminal::Error`,
/// while a backend outside that wrapper, such as the desktop fixture, still
/// raises the client's own error.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn client_error<'a>(
    error: &'a (dyn std::error::Error + 'static),
) -> Option<&'a spaceport_rex_client::Error> {
    if let Some(error) = error.downcast_ref() {
        return Some(error);
    }
    match error.downcast_ref::<spaceport_rex_runtime::terminal::Error>()? {
        spaceport_rex_runtime::terminal::Error::Client(error) => Some(error),
        spaceport_rex_runtime::terminal::Error::Stale { .. } => None,
    }
}

impl Mailbox {
    // A disconnect during attach can mean that the program already exited.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn record_setup_failure(&self, error: &(dyn std::error::Error + 'static)) {
        use spaceport_rex_client::Error;
        if !matches!(client_error(error), Some(Error::Disconnected)) {
            self.record_read_failure(error);
        }
    }

    // Never infer eligibility from a failed write.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn record_read_failure(&self, error: &(dyn std::error::Error + 'static)) {
        if !self.writes_pending()
            && client_error(error).is_some_and(spaceport_rex_client::Error::retryable_transport)
        {
            use std::hash::{BuildHasher, RandomState};
            let now = std::time::Instant::now();
            let _ = self.read_loss.set((now, RandomState::new().hash_one(now)));
        }
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn read_loss(&self) -> Option<(std::time::Instant, u64)> {
        self.read_loss.get().copied()
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn stopped(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }

    // Only the UI thread sends commands and parks views. Cancel pending
    // writes so a membership or size check cannot authorize a hidden pane.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn park(&self) -> bool {
        self.sibling.store(false, Ordering::Release);
        self.parked.store(true, Ordering::Release);
        !self.stopped() && !self.writes_pending()
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn writes_pending(&self) -> bool {
        self.pending_writes.load(Ordering::Acquire) != 0
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) fn finish_writes(&self, count: usize) {
        self.pending_writes.fetch_sub(count, Ordering::Release);
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn show_sibling(&self) {
        self.sibling.store(true, Ordering::Release);
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn resume(&self) {
        self.sibling.store(false, Ordering::Release);
        self.parked.store(false, Ordering::Release);
    }

    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
    pub(crate) fn expired_read_for_test(&self) {
        let lost = std::time::Instant::now() - Duration::from_secs(40);
        assert!(self.read_loss.set((lost, 0)).is_ok());
        self.stop();
    }

    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
    pub(crate) fn publish_for_test(&self, update: SurfaceUpdate) {
        self.update(|screen| screen.apply(update));
    }

    pub(crate) fn stop(&self) {
        self.stop.store(true, Ordering::Release);
    }

    fn fail(&self, id: &TerminalId, error: &dyn std::error::Error) {
        self.stop();
        #[cfg(feature = "integration-test")]
        eprintln!("Terminal worker stopped: {error}");
        tracing::info!(%error, terminal = %id, "terminal stopped");
        self.update(|screen| screen.failure = Some(error.to_string()));
    }

    fn update(&self, change: impl FnOnce(&mut Screen)) {
        let mut screen = self.screen.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut screen);
        self.changed.store(true, Ordering::Release);
        // Publish the final screen before a stopped worker can look like transport loss.
        // Hold the lock until the view can also see that input has stopped.
        if screen.ended.is_some() {
            self.stop();
        }
    }

    /// Record what the host refused to resize, and notify only when that
    /// changed: a drag asks for a size many times a second.
    pub(crate) fn resize_refused(&self, refusal: Option<Refusal>) {
        let mut screen = self.screen.lock().unwrap_or_else(PoisonError::into_inner);
        if screen.refused == refusal {
            return;
        }
        screen.refused = refusal;
        self.changed.store(true, Ordering::Release);
    }

    /// Record whether the last scroll asked for history this terminal no
    /// longer holds, and notify only when that changed: a drag scrolls many
    /// times a second.
    fn history_expired(&self, expired: bool) {
        let mut screen = self.screen.lock().unwrap_or_else(PoisonError::into_inner);
        if screen.history_expired == expired {
            return;
        }
        screen.history_expired = expired;
        self.changed.store(true, Ordering::Release);
    }

    pub(crate) fn changed(&self) -> bool {
        self.changed.load(Ordering::Acquire)
    }

    /// The screen, when it changed since the last take.
    pub(crate) fn take(&self) -> Option<Screen> {
        if !self.changed() {
            return None;
        }
        // A worker can still be preparing image bytes. Keep the dirty flag for the next tick.
        let screen = match self.screen.try_lock() {
            Ok(screen) => screen,
            Err(std::sync::TryLockError::WouldBlock) => return None,
            Err(std::sync::TryLockError::Poisoned(error)) => error.into_inner(),
        };
        self.changed
            .swap(false, Ordering::AcqRel)
            .then(|| screen.clone())
    }
}

type Hover = Mutex<Option<Command>>;

/// The view's end of a terminal's worker. Dropping it stops the worker on
/// its next wait; nothing joins it.
pub(crate) struct Link {
    commands: std::sync::mpsc::SyncSender<Queued>,
    hover: Option<RefCell<Weak<Hover>>>,
    pub(crate) mailbox: Arc<Mailbox>,
}

enum Queued {
    Fixed(Command),
    Hover(Arc<Hover>),
}

pub(super) struct Queue(std::sync::mpsc::Receiver<Queued>);

impl Queue {
    pub(super) fn try_recv(&self) -> Result<Command, std::sync::mpsc::TryRecvError> {
        match self.0.try_recv()? {
            Queued::Fixed(command) => Ok(command),
            Queued::Hover(slot) => slot
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take()
                .ok_or(std::sync::mpsc::TryRecvError::Empty),
        }
    }

    pub(super) fn try_iter(&self) -> impl Iterator<Item = Command> + '_ {
        std::iter::from_fn(|| self.try_recv().ok())
    }
}

impl Link {
    #[cfg(test)]
    pub(crate) fn for_test() -> Self {
        Self::test_queue(MAX_COMMANDS).0
    }

    #[cfg(test)]
    pub(super) fn test_queue(capacity: usize) -> (Self, Queue) {
        Self::queue(capacity, Writes::Individual)
    }

    fn queue(capacity: usize, writes: Writes) -> (Self, Queue) {
        let (commands, queue) = std::sync::mpsc::sync_channel(capacity);
        (
            Self {
                commands,
                hover: (writes == Writes::GroupText).then(RefCell::default),
                mailbox: Arc::new(Mailbox::default()),
            },
            Queue(queue),
        )
    }

    // Only the last adjacent hover is replaceable. Once the worker takes it
    // or another event intervenes, the next move needs its own queue slot.
    fn enqueue_event(&self, command: Command) -> Option<Queued> {
        let Some(hover) = &self.hover else {
            return Some(Queued::Fixed(command));
        };
        let last = hover.take();
        if !matches!(
            command,
            Command::Input(ClientPaneInputEvent::Mouse {
                kind: spaceport_backend::ClientMouseKind::Moved,
                ..
            })
        ) {
            return Some(Queued::Fixed(command));
        }
        if let Some(slot) = last.upgrade()
            && let Ok(mut pending) = slot.try_lock()
            && pending.is_some()
        {
            *pending = Some(command);
            hover.replace(last);
            return None;
        }
        let slot = Arc::new(Mutex::new(Some(command)));
        hover.replace(Arc::downgrade(&slot));
        Some(Queued::Hover(slot))
    }

    /// Whether the command entered the worker queue.
    pub(crate) fn send(&self, command: Command) -> bool {
        use std::sync::mpsc::TrySendError;
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        let write = command.blocks_parking();
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if write {
            let sibling_fit = matches!(command, Command::Resize(_))
                && self.mailbox.sibling.load(Ordering::Acquire);
            if self.mailbox.parked.load(Ordering::Acquire) && !sibling_fit {
                return false;
            }
        }
        let Some(command) = self.enqueue_event(command) else {
            return true;
        };
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if write {
            self.mailbox.pending_writes.fetch_add(1, Ordering::Relaxed);
        }
        let sent = match self.commands.try_send(command) {
            Ok(()) => true,
            Err(TrySendError::Full(_)) => {
                tracing::warn!("Terminal command queue full");
                false
            }
            Err(TrySendError::Disconnected(_)) => false,
        };
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if write && !sent {
            self.mailbox.finish_writes(1);
        }
        sent
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.mailbox.stop();
    }
}

/// Herdr consumes individual events. Each Rex write includes a membership
/// check and a receipt, so combine text already waiting on the same worker.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Writes {
    Individual,
    GroupText,
}

const MAX_TEXT_EVENTS: usize = 32;
const MAX_TEXT_BYTES: usize = 4096;

// Carry a command across output polls when it cannot join the current write.
struct Commands {
    pending: Option<Command>,
    queue: Queue,
    writes: Writes,
}

impl Commands {
    fn next_write(&mut self) -> Option<(Command, usize)> {
        let mut command = self.pending.take().or_else(|| self.queue.try_recv().ok())?;
        let mut count = 1;
        if self.writes == Writes::GroupText && matches!(command, Command::Resize(_)) {
            // A drag produces sizes faster than SSH can acknowledge them.
            // Stop at the first input so each key sees the intended grid.
            for next in self.queue.try_iter().take(MAX_COMMANDS - 1) {
                if !matches!(next, Command::Resize(_)) {
                    self.pending = Some(next);
                    break;
                }
                command = next;
                count += 1;
            }
        } else if self.writes == Writes::GroupText
            && let Command::Input(ClientPaneInputEvent::TextCommit(text)) = &mut command
            && text.len() < MAX_TEXT_BYTES
            && !text.contains(char::is_control)
        {
            for next in self.queue.try_iter().take(MAX_TEXT_EVENTS - 1) {
                if let Command::Input(ClientPaneInputEvent::TextCommit(part)) = &next
                    && part.len() <= MAX_TEXT_BYTES - text.len()
                    && !part.contains(char::is_control)
                {
                    text.push_str(part);
                    count += 1;
                } else {
                    self.pending = Some(next);
                    break;
                }
            }
        }
        Some((command, count))
    }
}

/// Attaches `id` on a new thread and keeps its screen in the returned link.
pub(crate) fn spawn<B>(backend: B, id: TerminalId, size: Size, role: Role) -> std::io::Result<Link>
where
    B: Backend + 'static,
{
    spawn_with(backend, id, size, role, Writes::Individual)
}

pub(crate) fn spawn_with<B: Backend + 'static>(
    backend: B,
    id: TerminalId,
    size: Size,
    role: Role,
    writes: Writes,
) -> std::io::Result<Link> {
    let (link, queue) = Link::queue(MAX_COMMANDS, writes);
    let receiver = Commands {
        pending: None,
        queue,
        writes,
    };
    let shared = Arc::clone(&link.mailbox);
    std::thread::Builder::new()
        .name("spaceport-terminal".into())
        .spawn(move || run(&backend, &id, size, role, receiver, &shared))?;
    Ok(link)
}

fn run<B: Backend>(
    backend: &B,
    id: &TerminalId,
    size: Size,
    role: Role,
    mut commands: Commands,
    mailbox: &Mailbox,
) {
    let fail = |error: &dyn std::error::Error| mailbox.fail(id, error);
    let mut terminal = match backend.attach(id, size, role) {
        Ok(terminal) => terminal,
        Err(error) => {
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            mailbox.record_setup_failure(&error);
            return fail(&error);
        }
    };
    // Give the display a turn after every network write, even during sustained typing.
    let budget = if commands.writes == Writes::GroupText {
        1
    } else {
        MAX_COMMANDS
    };
    // A busy data stream can yield before consuming an input. Keep that batch
    // ahead of the next command, including any boundary held by next_write.
    let mut deferred = None;
    while !mailbox.stop.load(Ordering::Acquire) {
        for _ in 0..budget {
            let Some((command, _count)) = deferred.take().or_else(|| commands.next_write()) else {
                break;
            };
            if mailbox.stop.load(Ordering::Acquire) {
                return;
            }
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            let write = command.blocks_parking();
            let resizing = matches!(command, Command::Resize(_));
            // A scroll alone says whether the terminal held the rows it asked
            // for, so only a scroll answers this.
            let mut history_expired = None;
            let applied = match command {
                Command::Focus(focused) => terminal.focus(focused),
                Command::Input(input) => match terminal.try_input(&input) {
                    Ok(false) => {
                        deferred = Some((Command::Input(input), _count));
                        break;
                    }
                    outcome => outcome.map(|_| ()),
                },
                Command::Resize(size) => terminal.resize(size),
                Command::ScrollBy(delta) => {
                    scroll_by(&mut terminal, delta);
                    // A relative scroll reaches wherever the history ends.
                    history_expired = Some(false);
                    Ok(())
                }
                Command::ScrollTo(offset) => {
                    history_expired = Some(scroll_to(&mut terminal, offset));
                    Ok(())
                }
            };
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            if write {
                mailbox.finish_writes(_count);
            }
            if let Err(error) = applied {
                // A host that answers without serving the method is still
                // attached: keep the pane so the keys it does take arrive,
                // and say the size did not.
                if resizing && let Some(refusal) = terminal.resize_refused(&error) {
                    mailbox.resize_refused(Some(refusal));
                } else {
                    return fail(&error);
                }
            } else if resizing {
                mailbox.resize_refused(None);
            }
            if let Some(expired) = history_expired {
                mailbox.history_expired(expired);
            }
        }
        if mailbox.stop.load(Ordering::Acquire) {
            return;
        }
        let wait = if deferred.is_some() {
            Duration::ZERO
        } else {
            POLL
        };
        match terminal.next(wait) {
            Ok(updates) if updates.is_empty() => {}
            Ok(updates) => {
                let ended = updates
                    .iter()
                    .any(|update| matches!(update, SurfaceUpdate::Ended(_)));
                let scroll = terminal.scroll_metrics();
                mailbox.update(|screen| {
                    screen.scroll = scroll;
                    updates.into_iter().for_each(|update| screen.apply(update));
                });
                // An ended terminal's last screen stays shown; its stream
                // answers at once from here on, so waiting again would spin.
                if ended {
                    return;
                }
            }
            Err(error) => {
                #[cfg(any(target_os = "macos", target_os = "linux"))]
                mailbox.record_read_failure(&error);
                return fail(&error);
            }
        }
    }
}

/// Move the view by `delta` rows of the history this terminal holds.
fn scroll_by(terminal: &mut impl Terminal, delta: i32) {
    if let Some(scroll) = terminal.scroll_metrics() {
        terminal.scroll_to(
            scroll
                .offset_from_bottom
                .saturating_add_signed(i64::from(delta)),
        );
    }
}

/// Move the view to a history offset, answering whether the terminal still
/// holds rows that far back. A restore asks for the offset a quit recorded,
/// and the attachment clamps one past its history to the oldest row it holds,
/// so comparing first is what lets the pane say the rows are gone rather than
/// moving somewhere the user did not leave it. A terminal with no local
/// history lands nowhere and has nothing to report.
fn scroll_to(terminal: &mut impl Terminal, offset: u64) -> bool {
    let expired = terminal
        .scroll_metrics()
        .is_some_and(|scroll| offset > scroll.max_offset_from_bottom);
    terminal.scroll_to(offset);
    expired
}
