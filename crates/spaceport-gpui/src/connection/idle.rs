// ABOUTME: Remembers confirmed idle spells between desktop launches.
// ABOUTME: Matches opaque identifiers only against a fresh daemon snapshot.
use super::{ConnectTarget, LiveState};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use spaceport_client::{
    agent_idle::{IdleObservation, IdleTracker},
    protocol::ClientShellSnapshot,
    text::agent_name,
};
use spaceport_state_file::Writer;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    fmt::Write,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Weak},
};

const MAX_TARGETS: usize = 128;
pub(super) const MAX_AGENTS: usize = 256;

type Saved = BTreeMap<String, Spells>;

// Windows and parked groups can deliver the same daemon's snapshots out of order.
#[derive(Clone)]
struct Reading {
    at_ms: u64,
    boot: String,
    session: u64,
    tracker: IdleTracker,
}

impl Reading {
    fn is_stale(&self, snapshot: &ClientShellSnapshot, at_ms: u64, session: u64) -> bool {
        if self.boot != snapshot.boot_id {
            // A retired connection may drain queued frames long after a restart.
            return session < self.session;
        }
        // Snapshot revisions belong to each client. Compare daemon sequences for shared panes.
        let mut advanced = false;
        for agent in &snapshot.agents {
            if let Some(previous) = self.tracker.sequence(&agent.pane_id)
                && agent.state_change_seq != 0
            {
                if agent.state_change_seq < previous {
                    return true;
                }
                advanced |= agent.state_change_seq > previous;
            }
        }
        !advanced && at_ms < self.at_ms
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Spells {
    confirmed_ms: u64,
    #[serde(skip)]
    latest: Option<Reading>,
    rows: BTreeMap<String, IdleObservation>,
}

struct Store {
    next_session: u64,
    saved: Saved,
    writer: Option<Writer<Saved>>,
}

pub(crate) struct History(Rc<RefCell<Store>>);
impl gpui::Global for History {}

pub(super) struct Session {
    history: Rc<RefCell<Store>>,
    last: RefCell<Option<Weak<ClientShellSnapshot>>>,
    scope: String,
    session: u64,
}

// Frame each field independently so different splits cannot alias one another.
fn key(fields: &[&[u8]]) -> String {
    let mut hash = Sha256::new();
    for field in fields {
        hash.update((field.len() as u64).to_le_bytes());
        hash.update(field);
    }
    let mut id = String::with_capacity(64);
    for byte in hash.finalize() {
        let _ = write!(id, "{byte:02x}");
    }
    id
}

impl History {
    pub(crate) fn load(target: &ConnectTarget) -> Option<Self> {
        Self::for_launch(&crate::preferences::state_dir()?, target)
    }

    pub(super) fn for_launch(dir: &std::path::Path, target: &ConnectTarget) -> Option<Self> {
        // Explicit targets can run alongside the normal app with the same state directory.
        let name = if matches!(target, ConnectTarget::Local) {
            "agent-idle-v1.json".to_owned()
        } else {
            format!("agent-idle-v1-{}.json", Self::scope(target)?)
        };
        Some(Self::at(dir.join(name)))
    }

    pub(super) fn at(path: PathBuf) -> Self {
        let digest =
            |key: &String| key.len() == 64 && key.bytes().all(|byte| byte.is_ascii_hexdigit());
        let saved = spaceport_state_file::read(&path, 8 * 1024 * 1024)
            .ok()
            .flatten()
            .and_then(|bytes| serde_json::from_slice::<Saved>(&bytes).ok())
            .filter(|saved| {
                saved.len() <= MAX_TARGETS
                    && saved.iter().all(|(scope, spells)| {
                        digest(scope)
                            && spells.rows.len() <= MAX_AGENTS
                            && spells.rows.keys().all(digest)
                    })
            })
            .unwrap_or_default();
        let writer = Writer::start("agent-idle", path)
            .map_err(|error| {
                tracing::warn!(%error, "Cannot start idle history writer");
            })
            .ok();
        Self(Rc::new(RefCell::new(Store {
            next_session: 0,
            saved,
            writer,
        })))
    }

    pub(crate) fn install(self, cx: &mut gpui::App) {
        cx.set_global(self);
        cx.on_app_quit(|cx| {
            let writer = cx.global::<Self>().0.borrow_mut().writer.take();
            cx.background_executor().spawn(async move {
                if let Some(writer) = writer {
                    writer.finish();
                }
            })
        })
        .detach();
    }

    #[cfg(test)]
    pub(super) fn finish(self) {
        if let Some(writer) = self.0.borrow_mut().writer.take() {
            writer.finish();
        }
    }

    fn scope(target: &ConnectTarget) -> Option<String> {
        Some(match target {
            ConnectTarget::Ssh { target, session } => {
                key(&[b"ssh", target.as_bytes(), session.as_bytes()])
            }
            ConnectTarget::Wsl { distro, session } => {
                key(&[b"wsl", distro.as_bytes(), session.as_bytes()])
            }
            _ => key(&[
                b"socket",
                target.socket_path().ok()?.as_os_str().as_encoded_bytes(),
            ]),
        })
    }

    pub(super) fn session(&self, target: &ConnectTarget) -> Option<Session> {
        let scope = Self::scope(target)?;
        let mut store = self.0.borrow_mut();
        store.next_session += 1;
        Some(Session {
            history: self.0.clone(),
            last: RefCell::default(),
            scope,
            session: store.next_session,
        })
    }
}

impl Session {
    pub(super) fn observe(&self, state: &mut LiveState) {
        let Some(snapshot) = &state.snapshot else {
            return;
        };
        let confirmed_ms = state.last_agent_snapshot_ms;
        if !state.status.is_connected() || confirmed_ms == 0 || snapshot.boot_id.is_empty() {
            return;
        }
        // Terminal frames can share one committed snapshot. Only reconcile it once.
        let mut last = self.last.borrow_mut();
        if last
            .as_ref()
            .is_some_and(|old| old.as_ptr() == Arc::as_ptr(snapshot))
        {
            return;
        }
        *last = Some(Arc::downgrade(snapshot));
        let mut store = self.history.borrow_mut();
        let spells = store.saved.entry(self.scope.clone()).or_default();
        let mut changed = spells.observe(
            snapshot,
            &mut state.idle_tracker,
            confirmed_ms,
            self.session,
        );
        if store.saved.len() > MAX_TARGETS
            && let Some(oldest) = store
                .saved
                .iter()
                .min_by_key(|(_, entry)| entry.confirmed_ms)
                .map(|(id, _)| id.clone())
        {
            store.saved.remove(&oldest);
            changed = true;
        }
        if changed && let Some(writer) = &store.writer {
            writer.save(store.saved.clone());
        }
    }
}

impl Spells {
    fn observe(
        &mut self,
        snapshot: &ClientShellSnapshot,
        tracker: &mut IdleTracker,
        at_ms: u64,
        session: u64,
    ) -> bool {
        let mut rows = BTreeMap::new();
        for agent in &snapshot.agents {
            if rows.len() == MAX_AGENTS {
                break;
            }
            let pane = &agent.pane_id;
            if agent.state_change_seq == 0 || tracker.get(pane).is_none() {
                continue;
            }
            let id = key(&[
                snapshot.boot_id.as_bytes(),
                pane.as_bytes(),
                agent_name(agent).as_bytes(),
                &[u8::from(agent.agent.is_some())],
                agent.agent.as_deref().unwrap_or_default().as_bytes(),
                &agent.state_change_seq.to_le_bytes(),
            ]);
            // Only a concurrent reader can confirm this spell after our reading.
            // A future timestamp loaded from disk indicates an unreliable clock.
            if let Some(&saved) = self.rows.get(&id)
                && (self.latest.is_some() || self.confirmed_ms <= at_ms)
            {
                tracker.restore(pane, saved, self.confirmed_ms.min(at_ms));
            }
            if let Some(age) = tracker.get(pane) {
                rows.insert(id, age);
            }
        }
        if self
            .latest
            .as_ref()
            .is_some_and(|last| last.is_stale(snapshot, at_ms, session))
        {
            return false;
        }
        // Even a working snapshot with no idle rows fences older observations.
        self.latest = Some(Reading {
            at_ms,
            boot: snapshot.boot_id.clone(),
            session: self
                .latest
                .as_ref()
                .map_or(session, |last| last.session.max(session)),
            // Share the live roster. The disk limit applies only to saved idle rows.
            tracker: tracker.clone(),
        });
        if self.rows == rows
            && (rows.is_empty() || at_ms.saturating_sub(self.confirmed_ms) < 3_600_000)
        {
            return false;
        }
        self.confirmed_ms = at_ms;
        self.rows = rows;
        true
    }
}
