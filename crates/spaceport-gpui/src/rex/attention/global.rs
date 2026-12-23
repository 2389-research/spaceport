//! The app's inbox, the file it is kept in, and the reading it is judged at.

use super::store::{self, FILE, Saved};
use super::{Document, Filter, Inbox, Receipt, SCHEMA};
use crate::rex::fleet::Device;
use gpui::{App, BorrowAppContext as _, Global};
use std::path::PathBuf;

/// How long a reading that only refreshed events already kept waits before
/// it is saved, so a roster observed every moment does not rewrite the file
/// that often. A reading that keeps an event new is saved at once.
pub(super) const REFRESH_SAVE_SECONDS: u64 = 60 * 60;

/// The app's inbox and the worker that saves it. One window's change is
/// another's on its next read, because they read the same copy.
#[derive(Default)]
pub(crate) struct Attention {
    inbox: Inbox,
    writer: Option<spaceport_state_file::Writer<Saved>>,
    quitting: bool,
    /// The reading of the last write, so only a refresh worth saving makes
    /// another.
    saved_at: u64,
}

impl Global for Attention {}

impl Attention {
    /// Called before starting GPUI. A missing or damaged file starts empty.
    pub(crate) fn load() -> Self {
        Self::at(Self::path())
    }

    fn path() -> Option<PathBuf> {
        crate::preferences::state_dir().map(|dir| dir.join(FILE))
    }

    /// An inbox holding `inbox`, kept in no file: the events and gaps a window
    /// shows for a test, without the state directory a launch reads. Gated with
    /// `sidebar::layout_tests::rex_inbox`, the test that draws it.
    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
    pub(crate) fn seeded(inbox: Inbox) -> Self {
        Self {
            inbox,
            ..Self::default()
        }
    }

    fn at(path: Option<PathBuf>) -> Self {
        let saved = path
            .as_deref()
            .map(|path| store::read(path).map_err(crate::Error::from))
            .transpose()
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "Cannot restore the Rex attention inbox");
                None
            })
            .unwrap_or_default();
        let writer = path.and_then(|path| {
            match spaceport_state_file::Writer::start("rex-attention", path) {
                Ok(writer) => Some(writer),
                Err(error) => {
                    tracing::warn!(%error, "Cannot start the Rex attention worker");
                    None
                }
            }
        });
        let mut inbox = saved.into_inbox();
        // Retention is judged at the launch that reads the file, so a file
        // left for longer than it keeps never shows an event of that age.
        inbox.prune(now());
        Self {
            inbox,
            writer,
            quitting: false,
            saved_at: now(),
        }
    }

    pub(crate) fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.on_app_quit(|cx| {
            let attention = cx.global_mut::<Self>();
            attention.quitting = true;
            let writer = attention.writer.take();
            cx.background_executor().spawn(async move {
                if let Some(writer) = writer {
                    writer.finish();
                }
            })
        })
        .detach();
    }

    /// The app's inbox, or none for a launch that never installed one.
    pub(crate) fn of(cx: &App) -> Option<&Self> {
        cx.try_global::<Self>()
    }

    /// Reads one device's agents at this reading, keeping what is new and
    /// marking a gap when the device's history could not be read, and saves
    /// the result when it is worth a write.
    pub(crate) fn note(cx: &mut App, device: Device, instance: Option<&str>) {
        if !cx.has_global::<Self>() {
            return;
        }
        let at = now();
        let mut changed = 0;
        cx.update_global::<Self, _>(|attention, _| {
            let gaps = attention.inbox.gaps().len();
            let added = match instance {
                Some(instance) => attention.inbox.observe_instance(&device, instance, at),
                None => attention.inbox.observe(&device, at),
            };
            changed = added + attention.inbox.gaps().len().saturating_sub(gaps);
            if attention.due(changed, at) {
                attention.saved_at = at;
                attention.changed();
            }
        });
        // An event kept or a gap marked is one no window has drawn yet, and a
        // roster arrives without one; ask for the frame that shows it.
        if changed > 0 {
            cx.refresh_windows();
        }
    }

    /// Whether this reading is worth a write: a new event or gap at once, and
    /// what was already kept once an hour, so its age survives a restart
    /// without the file being replaced on every roster.
    fn due(&self, added: usize, at: u64) -> bool {
        due(
            added,
            self.inbox.items().len() + self.inbox.gaps().len(),
            at,
            self.saved_at,
        )
    }

    /// The inbox `filter` names, judged at this reading, or an empty document
    /// for a launch that never installed one.
    pub(crate) fn listing(cx: &App, filter: &Filter) -> Document {
        let at = now();
        Self::of(cx).map_or_else(
            || Document {
                schema: SCHEMA.into(),
                now: at,
                unread: 0,
                items: Vec::new(),
                gaps: Vec::new(),
            },
            |attention| attention.inbox.select(filter, at),
        )
    }

    /// Settles one event as read. Never any authority over the agent.
    pub(crate) fn acknowledge(cx: &mut App, id: &str) -> Receipt {
        Self::settle(cx, id, |attention, at| attention.inbox.acknowledge(id, at))
    }

    /// Holds one event out of the inbox for `seconds`.
    pub(crate) fn snooze(cx: &mut App, id: &str, seconds: u64) -> Receipt {
        Self::settle(cx, id, |attention, at| {
            attention.inbox.snooze(id, seconds, at)
        })
    }

    fn settle(cx: &mut App, id: &str, settle: impl FnOnce(&mut Self, u64) -> bool) -> Receipt {
        let at = now();
        if !cx.has_global::<Self>() {
            return Receipt {
                schema: SCHEMA.into(),
                now: at,
                item: None,
                unread: 0,
            };
        }
        cx.update_global::<Self, _>(|attention, _| {
            if settle(attention, at) {
                attention.changed();
            }
            Receipt {
                schema: SCHEMA.into(),
                now: at,
                item: attention.inbox.item(id).cloned(),
                unread: attention.inbox.unread(at),
            }
        })
    }

    fn changed(&mut self) {
        if self.quitting {
            return;
        }
        if let Some(writer) = &self.writer {
            writer.save(Saved::of(&self.inbox));
        }
    }
}

/// Whether a reading of the inbox is worth a write: an event it just kept is
/// saved at once, and events already kept are refreshed at most once an hour.
pub(super) fn due(added: usize, kept: usize, at: u64, saved_at: u64) -> bool {
    added > 0 || (kept > 0 && at.saturating_sub(saved_at) >= REFRESH_SAVE_SECONDS)
}

/// The reading the inbox judges everything at: Unix seconds of the wall
/// clock, which a caller passes into every decision instead of the inbox
/// reading it itself.
pub(crate) fn now() -> u64 {
    chrono::Utc::now().timestamp().max(0) as u64
}
