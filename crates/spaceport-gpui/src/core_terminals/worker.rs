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
    Backend, ClientPaneInputEvent, Role, Size, SurfaceUpdate, Terminal, TerminalId,
};
use std::{
    sync::{
        Arc, Mutex, PoisonError,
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
}

/// The latest screen, and whether the window has seen it.
#[derive(Default)]
pub(crate) struct Mailbox {
    changed: AtomicBool,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    inputs: std::sync::atomic::AtomicUsize,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    parked: AtomicBool,
    screen: Mutex<Screen>,
    stop: AtomicBool,
}

impl Mailbox {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn stopped(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }

    // Only the UI thread enqueues input and parks a view. A pending key
    // requires cancellation of the worker, including membership checks.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn park(&self) -> bool {
        self.parked.store(true, Ordering::Release);
        !self.stopped() && self.inputs.load(Ordering::Acquire) == 0
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn resume(&self) {
        self.parked.store(false, Ordering::Release);
    }

    pub(crate) fn stop(&self) {
        self.stop.store(true, Ordering::Release);
    }

    fn update(&self, change: impl FnOnce(&mut Screen)) {
        change(&mut self.screen.lock().unwrap_or_else(PoisonError::into_inner));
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

/// The view's end of a terminal's worker. Dropping it stops the worker on
/// its next wait; nothing joins it.
pub(crate) struct Link {
    commands: std::sync::mpsc::SyncSender<Command>,
    pub(crate) mailbox: Arc<Mailbox>,
}

impl Link {
    #[cfg(test)]
    pub(crate) fn for_test() -> Self {
        Self::test_queue(MAX_COMMANDS).0
    }

    #[cfg(test)]
    pub(super) fn test_queue(capacity: usize) -> (Self, std::sync::mpsc::Receiver<Command>) {
        let (commands, queue) = std::sync::mpsc::sync_channel(capacity);
        (
            Self {
                commands,
                mailbox: Arc::new(Mailbox::default()),
            },
            queue,
        )
    }

    /// Whether the command entered the worker queue.
    pub(crate) fn send(&self, command: Command) -> bool {
        use std::sync::mpsc::TrySendError;
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        let input = matches!(command, Command::Input(_));
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if input {
            if self.mailbox.parked.load(Ordering::Acquire) {
                return false;
            }
            self.mailbox.inputs.fetch_add(1, Ordering::Relaxed);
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
        if input && !sent {
            self.mailbox.inputs.fetch_sub(1, Ordering::Release);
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
    queue: std::sync::mpsc::Receiver<Command>,
    writes: Writes,
}

impl Commands {
    fn next_write(&mut self) -> Option<(Command, usize)> {
        let mut command = self.pending.take().or_else(|| self.queue.try_recv().ok())?;
        let mut count = 1;
        if self.writes == Writes::GroupText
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
    let (commands, queue) = std::sync::mpsc::sync_channel(MAX_COMMANDS);
    let receiver = Commands {
        pending: None,
        queue,
        writes,
    };
    let mailbox = Arc::new(Mailbox::default());
    let shared = Arc::clone(&mailbox);
    std::thread::Builder::new()
        .name("spaceport-terminal".into())
        .spawn(move || run(&backend, &id, size, role, receiver, &shared))?;
    Ok(Link { commands, mailbox })
}

fn run<B: Backend>(
    backend: &B,
    id: &TerminalId,
    size: Size,
    role: Role,
    mut commands: Commands,
    mailbox: &Mailbox,
) {
    let fail = |error: &dyn std::error::Error| {
        mailbox.stop();
        #[cfg(feature = "integration-test")]
        eprintln!("Terminal worker stopped: {error}");
        tracing::info!(%error, terminal = %id, "terminal stopped");
        mailbox.update(|screen| screen.failure = Some(error.to_string()));
    };
    let mut terminal = match backend.attach(id, size, role) {
        Ok(terminal) => terminal,
        Err(error) => return fail(&error),
    };
    // Give the display a turn after every network write, even during sustained typing.
    let budget = if commands.writes == Writes::GroupText {
        1
    } else {
        MAX_COMMANDS
    };
    while !mailbox.stop.load(Ordering::Acquire) {
        for _ in 0..budget {
            let Some((command, _count)) = commands.next_write() else {
                break;
            };
            if mailbox.stop.load(Ordering::Acquire) {
                return;
            }
            let applied = match command {
                Command::Focus(focused) => terminal.focus(focused),
                Command::Input(input) => {
                    let result = terminal.input(&input);
                    #[cfg(any(target_os = "macos", target_os = "linux"))]
                    mailbox.inputs.fetch_sub(_count, Ordering::Release);
                    result
                }
                Command::Resize(size) => terminal.resize(size),
            };
            if let Err(error) = applied {
                return fail(&error);
            }
        }
        if mailbox.stop.load(Ordering::Acquire) {
            return;
        }
        match terminal.next(POLL) {
            Ok(updates) if updates.is_empty() => {}
            Ok(updates) => {
                let ended = updates
                    .iter()
                    .any(|update| matches!(update, SurfaceUpdate::Ended(_)));
                // Focus requests can arrive before the next UI tick takes the final screen.
                if ended {
                    mailbox.stop();
                }
                mailbox
                    .update(|screen| updates.into_iter().for_each(|update| screen.apply(update)));
                // An ended terminal's last screen stays shown; its stream
                // answers at once from here on, so waiting again would spin.
                if ended {
                    return;
                }
            }
            Err(error) => return fail(&error),
        }
    }
}
