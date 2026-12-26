//! The shared Core metadata subscription and Spaceport document observation.
//! A worker owns blocking Core reads; windows consume only published facts.

mod remote;

use super::workspace_document::{self, NAME, VersionedDocument};
use gpui::{App, Global};
pub(super) use remote::RemoteStatus;
use remote::{Remote, RemoteRequest};
use spaceport_backend::{Change, TerminalInfo};
use spaceport_core_client::{
    CoreBackend, CoreBatch,
    wire::{Doc, MachineList, MachineView},
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

const MACHINE_REFRESH: Duration = Duration::from_secs(2);
fn needs_document(batch: &CoreBatch) -> bool {
    batch.missed
        || batch
            .documents
            .iter()
            .any(|notice| notice.machine.is_none() && notice.name == NAME)
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error(transparent)]
    Core(#[from] spaceport_core_client::Error),
    #[error(transparent)]
    Document(#[from] workspace_document::Error),
    #[error("could not start the Core observation worker")]
    Worker(#[from] std::io::Error),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Freshness {
    #[default]
    Missing,
    Synchronizing,
    Fresh,
    Stale,
}

#[derive(Clone, Default)]
pub(super) struct Projection {
    core_id: Option<String>,
    epoch: u64,
    freshness: Freshness,
    terminals: Vec<TerminalInfo>,
    document: Option<VersionedDocument>,
    error: Option<Arc<Error>>,
    machines: Option<Arc<[MachineView]>>,
    machine_error: Option<Arc<Error>>,
    remote: Remote,
    revision: u64,
}

impl Projection {
    pub(super) fn epoch(&self) -> u64 {
        self.epoch
    }

    /// The key of group `id` in the Spaceport document of the Core observed.
    pub(super) fn group_key(&self, id: uuid::Uuid) -> Option<crate::browser::CoreGroupKey> {
        crate::browser::CoreGroupKey::new(self.core_id()?, None, NAME, id)
    }

    /// Whether this is a fresh observation of `core_id` that lists
    /// `terminal_id`.
    pub(super) fn observes(&self, core_id: &str, terminal_id: &str) -> bool {
        self.listed(core_id, terminal_id).is_some()
    }

    /// What `core_id` reports of the terminal it lists as `address`, while
    /// this is a fresh observation of that Core.
    pub(super) fn listed(&self, core_id: &str, address: &str) -> Option<&TerminalInfo> {
        if !self.fresh() || self.core_id() != Some(core_id) {
            return None;
        }
        self.terminals()
            .iter()
            .find(|info| info.id.as_str() == address)
    }

    pub fn begin(&mut self, epoch: u64) {
        self.core_id = None;
        self.epoch = epoch;
        self.freshness = Freshness::Synchronizing;
        self.terminals.clear();
        self.document = None;
        self.error = None;
        self.machines = None;
        self.machine_error = None;
        self.remote.clear();
        self.revision += 1;
    }

    pub fn initial(
        &mut self,
        epoch: u64,
        terminals: Vec<TerminalInfo>,
        document: Result<VersionedDocument, Error>,
    ) {
        if epoch != self.epoch {
            return;
        }
        self.terminals = terminals;
        self.terminals.sort_by(|a, b| a.id.cmp(&b.id));
        self.replace_document(document);
        self.freshness = Freshness::Fresh;
        self.revision += 1;
    }

    pub fn batch(
        &mut self,
        epoch: u64,
        batch: CoreBatch,
        document: Option<Result<VersionedDocument, Error>>,
    ) {
        if epoch != self.epoch || self.freshness != Freshness::Fresh {
            return;
        }
        let changed = !batch.changes.is_empty() || document.is_some() || batch.missed;
        for change in batch.changes {
            match change {
                Change::Upsert(info) => {
                    if let Some(old) = self.terminals.iter_mut().find(|old| old.id == info.id) {
                        *old = info;
                    } else {
                        self.terminals.push(info);
                    }
                }
                Change::Removed(id) => self.terminals.retain(|info| info.id != id),
                Change::Resync(terminals) => self.terminals = terminals,
            }
        }
        if let Some(document) = document {
            self.replace_document(document);
        } else if batch.missed {
            self.document = None;
            self.error = None;
        }
        if changed {
            self.terminals.sort_by(|a, b| a.id.cmp(&b.id));
            self.revision += 1;
        }
    }

    pub fn lost(&mut self, epoch: u64) {
        if epoch != self.epoch {
            return;
        }
        self.freshness = Freshness::Stale;
        self.core_id = None;
        self.terminals.clear();
        self.document = None;
        self.error = None;
        self.machines = None;
        self.machine_error = None;
        self.remote.clear();
        self.revision += 1;
    }

    pub fn refresh_machines(&mut self, epoch: u64, result: Result<MachineList, Error>) {
        if epoch != self.epoch || self.freshness != Freshness::Fresh {
            return;
        }
        match result {
            Ok(catalog) => {
                let changed = self.machines.as_deref() != Some(catalog.machines.as_slice())
                    || self.machine_error.is_some();
                self.machines = Some(catalog.machines.into());
                self.machine_error = None;
                if changed {
                    self.revision += 1;
                }
            }
            Err(error) => {
                self.machines = None;
                self.machine_error = Some(Arc::new(error));
                self.revision += 1;
            }
        }
    }

    fn fail(&mut self, epoch: u64, error: Error) {
        self.lost(epoch);
        if epoch == self.epoch {
            self.error = Some(Arc::new(error));
        }
    }

    fn replace_document(&mut self, result: Result<VersionedDocument, Error>) {
        match result {
            Ok(document) => {
                self.document = Some(document);
                self.error = None;
            }
            Err(error) => {
                self.document = None;
                self.error = Some(Arc::new(error));
            }
        }
    }

    pub fn terminals(&self) -> &[TerminalInfo] {
        &self.terminals
    }

    pub fn core_id(&self) -> Option<&str> {
        self.core_id.as_deref()
    }

    pub fn document(&self) -> Option<&VersionedDocument> {
        self.document.as_ref()
    }

    pub fn machines(&self) -> Option<&[MachineView]> {
        self.machines.as_deref()
    }

    pub fn machine_error(&self) -> Option<&Error> {
        self.machine_error.as_deref()
    }

    pub fn fresh(&self) -> bool {
        self.freshness == Freshness::Fresh
    }

    pub fn stale(&self) -> bool {
        self.freshness == Freshness::Stale
    }

    pub fn error(&self) -> Option<&Error> {
        self.error.as_deref()
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn started(&self) -> bool {
        self.epoch != 0
    }
}

fn parse_document(
    result: Result<Doc, spaceport_core_client::Error>,
) -> Result<VersionedDocument, Error> {
    let doc = result?;
    Ok(VersionedDocument::read(doc)?)
}

fn sort_machines(mut catalog: MachineList) -> MachineList {
    catalog.machines.sort_by(|a, b| {
        a.machine
            .name
            .cmp(&b.machine.name)
            .then(a.machine.id.cmp(&b.machine.id))
    });
    catalog
}

type Mailbox = Arc<Mutex<Option<Projection>>>;
type MachineMailbox = Arc<Mutex<Option<Result<MachineList, Error>>>>;
type RemoteMailbox = Arc<Mutex<Option<(RemoteRequest, Result<VersionedDocument, Error>)>>>;

/// The remote document read the machine reader owes, and the wake that tells
/// it so: that reader waits until its next 2 s machine refresh or a request,
/// and a request that arrived in between must not wait for the refresh.
struct RemoteRequests {
    latest: Arc<Mutex<Option<RemoteRequest>>>,
    wake: mpsc::SyncSender<()>,
}

impl RemoteRequests {
    fn replace(&self, request: RemoteRequest) {
        replace_latest(&self.latest, request);
        // A full channel already holds a wake the reader has not taken yet.
        let _ = self.wake.try_send(());
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
struct RemoteSelection {
    generation: u64,
    machine_id: Option<String>,
}

type SelectedRemote = Arc<Mutex<RemoteSelection>>;

fn selected_remote(selection: &SelectedRemote) -> RemoteSelection {
    let state = match selection.lock() {
        Ok(state) => state,
        Err(poisoned) => poisoned.into_inner(),
    };
    state.clone()
}

fn publish(mailbox: &Mailbox, projection: &Projection) {
    replace_latest(mailbox, projection.clone());
}

fn replace_latest<T>(mailbox: &Arc<Mutex<Option<T>>>, latest: T) {
    let mut slot = match mailbox.lock() {
        Ok(slot) => slot,
        Err(poisoned) => poisoned.into_inner(),
    };
    *slot = Some(latest);
}

fn take_latest<T>(mailbox: &Arc<Mutex<Option<T>>>) -> Option<T> {
    let mut slot = match mailbox.lock() {
        Ok(slot) => slot,
        Err(poisoned) => poisoned.into_inner(),
    };
    slot.take()
}

/// One app-wide metadata subscription. Core attachments remain pane-owned.
#[derive(Default)]
pub(super) struct Observation {
    projection: Projection,
    remote_selection: SelectedRemote,
    mailbox: Option<Mailbox>,
    running: Option<Arc<AtomicBool>>,
    stop: Option<Arc<AtomicBool>>,
    last_start: Option<Instant>,
}

impl Global for Observation {}

impl Drop for Observation {
    fn drop(&mut self) {
        if let Some(stop) = &self.stop {
            stop.store(true, Ordering::Release);
        }
    }
}

impl Observation {
    pub fn install(cx: &mut App) {
        cx.set_global(Self::default());
    }

    pub fn ensure(&mut self, backend: CoreBackend) {
        if self.mailbox.is_some()
            || self
                .last_start
                .is_some_and(|then| then.elapsed() < Duration::from_secs(2))
        {
            return;
        }
        let epoch = self.projection.epoch + 1;
        self.projection.begin(epoch);
        self.last_start = Some(Instant::now());
        let mailbox = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let running = Arc::new(AtomicBool::new(true));
        let worker_stop = Arc::clone(&stop);
        let worker_running = Arc::clone(&running);
        let worker_mailbox = Arc::clone(&mailbox);
        let worker_selection = Arc::clone(&self.remote_selection);
        match std::thread::Builder::new()
            .name("herdr-core-observe".into())
            .spawn(move || {
                run(
                    backend,
                    epoch,
                    worker_stop,
                    worker_running,
                    worker_mailbox,
                    worker_selection,
                )
            }) {
            Ok(_) => {
                self.mailbox = Some(mailbox);
                self.running = Some(running);
                self.stop = Some(stop);
            }
            Err(error) => self.projection.fail(epoch, Error::Worker(error)),
        }
    }

    pub fn poll(&mut self) -> bool {
        let before = self.projection.revision();
        if let Some(latest) = self.mailbox.as_ref().and_then(take_latest)
            && latest.epoch == self.projection.epoch
        {
            self.projection = latest;
        }
        if self
            .running
            .as_ref()
            .is_some_and(|running| !running.load(Ordering::Acquire))
        {
            if self.projection.fresh() {
                self.projection.lost(self.projection.epoch);
            }
            self.mailbox = None;
            self.running = None;
            self.stop = None;
        }
        self.projection.revision() != before
    }

    pub fn projection(&self) -> &Projection {
        &self.projection
    }

    pub(crate) fn selected_remote(&self) -> Option<String> {
        selected_remote(&self.remote_selection).machine_id
    }

    pub(crate) fn select_remote(&mut self, machine_id: &str) -> bool {
        if !self.projection.fresh()
            || !self.projection.machines().is_some_and(|machines| {
                machines.iter().any(|view| {
                    view.machine.id == machine_id && view.state == super::CONNECTED_STATE
                })
            })
        {
            return false;
        }
        let mut selection = match self.remote_selection.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        selection.generation = selection.generation.wrapping_add(1);
        selection.machine_id =
            (selection.machine_id.as_deref() != Some(machine_id)).then(|| machine_id.to_owned());
        let current = selection.clone();
        drop(selection);
        self.projection.remote.select(
            self.projection.epoch,
            current.generation,
            current.machine_id,
            self.projection.machines.as_deref(),
        );
        self.projection.revision += 1;
        true
    }

    pub(crate) fn remote_status(&self, machine_id: &str) -> Option<&RemoteStatus> {
        let selected = selected_remote(&self.remote_selection);
        if selected.machine_id.as_deref() != Some(machine_id) {
            return None;
        }
        if !self.projection.fresh() {
            return Some(&RemoteStatus::Stale);
        }
        if self
            .projection
            .remote
            .matches(self.projection.epoch, selected.generation, machine_id)
        {
            self.projection.remote.status()
        } else {
            Some(&RemoteStatus::Loading)
        }
    }
}

#[cfg(test)]
pub(super) fn set_document_for_test(cx: &mut App, doc: Doc) {
    set_document_for_test_as(cx, "core-test", doc);
}

/// Whether a fresh Core observation exists. Only then does a group the
/// observation does not resolve count as gone rather than not yet seen.
pub(crate) fn core_observed(cx: &App) -> bool {
    cx.try_global::<Observation>()
        .is_some_and(|observation| observation.projection().fresh())
}

/// Whether `key`'s group is gone: an observation covers it and no longer lists
/// it. A launch restores a window on the group it showed last time even before
/// any observation exists, so a group nothing has observed yet is unknown, not
/// gone: the window's own tick clears the group once a document drops it.
pub(crate) fn core_group_gone(key: &crate::browser::CoreGroupKey, cx: &App) -> bool {
    core_observed(cx) && super::core_group_workspace(key, cx).is_none()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(super) fn set_document_for_test_as(cx: &mut App, core_id: &str, doc: Doc) {
    if !cx.has_global::<Observation>() {
        Observation::install(cx);
    }
    let observation = cx.global_mut::<Observation>();
    let epoch = observation.projection.epoch + 1;
    observation.projection.begin(epoch);
    observation.projection.core_id = Some(core_id.to_owned());
    observation
        .projection
        .initial(epoch, vec![], Ok(VersionedDocument::read(doc).unwrap()));
}

/// Replaces what the current observation reports of Core's terminals.
#[cfg(all(test, unix))]
pub(super) fn set_terminals_for_test(cx: &mut App, terminals: Vec<TerminalInfo>) {
    let projection = &mut cx.global_mut::<Observation>().projection;
    projection.terminals = terminals;
    projection.revision += 1;
}

/// Adds Core's machine catalog to the fresh observation a test already holds,
/// keeping the document and terminals it reports.
#[cfg(all(test, unix))]
pub(super) fn add_machines_for_test(cx: &mut App, machines: Vec<MachineView>) {
    let projection = &mut cx.global_mut::<Observation>().projection;
    let epoch = projection.epoch;
    assert!(projection.fresh(), "a fresh observation to add to");
    projection.refresh_machines(epoch, Ok(sort_machines(MachineList { machines })));
}

#[cfg(test)]
pub(super) fn set_document_stale_for_test(cx: &mut App) {
    let observation = cx.global_mut::<Observation>();
    let epoch = observation.projection.epoch;
    observation.projection.lost(epoch);
}

#[cfg(test)]
pub(super) fn set_machines_for_test(cx: &mut App, machines: Option<Vec<MachineView>>) {
    if !cx.has_global::<Observation>() {
        Observation::install(cx);
    }
    let observation = cx.global_mut::<Observation>();
    let epoch = observation.projection.epoch + 1;
    observation.projection.begin(epoch);
    if let Some(machines) = machines {
        observation.projection.freshness = Freshness::Fresh;
        observation
            .projection
            .refresh_machines(epoch, Ok(sort_machines(MachineList { machines })));
    } else {
        observation.projection.lost(epoch);
    }
}

#[cfg(test)]
pub(super) fn set_machine_catalog_pending_for_test(cx: &mut App) {
    if !cx.has_global::<Observation>() {
        Observation::install(cx);
    }
    let observation = cx.global_mut::<Observation>();
    let epoch = observation.projection.epoch + 1;
    observation.projection.begin(epoch);
}

#[cfg(test)]
pub(super) fn set_machine_error_for_test(cx: &mut App, error: spaceport_core_client::Error) {
    if !cx.has_global::<Observation>() {
        Observation::install(cx);
    }
    let observation = cx.global_mut::<Observation>();
    let epoch = observation.projection.epoch + 1;
    observation.projection.begin(epoch);
    observation.projection.freshness = Freshness::Fresh;
    observation
        .projection
        .refresh_machines(epoch, Err(Error::Core(error)));
}

#[cfg(test)]
#[allow(clippy::expect_used)]
pub(super) fn set_remote_document_for_test(cx: &mut App, machine_id: &str, doc: Doc) {
    let observation = cx.global_mut::<Observation>();
    let selected = selected_remote(&observation.remote_selection);
    assert_eq!(selected.machine_id.as_deref(), Some(machine_id));
    let request = observation
        .projection
        .remote
        .select(
            observation.projection.epoch,
            selected.generation,
            selected.machine_id,
            observation.projection.machines.as_deref(),
        )
        .expect("selected test machine is connected");
    observation
        .projection
        .remote
        .complete(request, parse_document(Ok(doc)));
    observation.projection.revision += 1;
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(super) fn set_selected_remote_machine_state_for_test(
    cx: &mut App,
    machine_id: &str,
    state: &str,
) {
    let observation = cx.global_mut::<Observation>();
    let epoch = observation.projection.epoch;
    let mut machines = observation.projection.machines().unwrap().to_vec();
    machines
        .iter_mut()
        .find(|view| view.machine.id == machine_id)
        .unwrap()
        .state = state.to_owned();
    observation
        .projection
        .refresh_machines(epoch, Ok(MachineList { machines }));
    observation
        .projection
        .remote
        .catalog(epoch, observation.projection.machines.as_deref());
}

fn run(
    backend: CoreBackend,
    epoch: u64,
    stop: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
    mailbox: Mailbox,
    selection: SelectedRemote,
) {
    let mut projection = Projection::default();
    projection.begin(epoch);
    if let Err(error) = watch(backend, epoch, &stop, &mailbox, &selection, &mut projection) {
        projection.fail(epoch, error);
        publish(&mailbox, &projection);
    }
    stop.store(true, Ordering::Release);
    running.store(false, Ordering::Release);
}

#[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 103 lines")]
fn watch(
    backend: CoreBackend,
    epoch: u64,
    stop: &Arc<AtomicBool>,
    mailbox: &Mailbox,
    selection: &SelectedRemote,
    projection: &mut Projection,
) -> Result<(), Error> {
    let (terminals, mut changes) = backend.watch()?;
    projection.core_id = Some(backend.core().hello().core.id.clone());
    let document = parse_document(backend.core().doc_get(NAME, None));
    projection.initial(epoch, terminals, document);
    publish(mailbox, projection);
    let machine_results: MachineMailbox = Arc::new(Mutex::new(None));
    let (wake, woken) = mpsc::sync_channel::<()>(1);
    let remote_requests = RemoteRequests {
        latest: Arc::new(Mutex::new(None)),
        wake,
    };
    let remote_results: RemoteMailbox = Arc::new(Mutex::new(None));
    let read_backend = backend.clone();
    let read_stop = Arc::clone(stop);
    let read_results = Arc::clone(&machine_results);
    let read_requests = Arc::clone(&remote_requests.latest);
    let read_remote_results = Arc::clone(&remote_results);
    if let Err(error) = std::thread::Builder::new()
        .name("herdr-core-machines".into())
        .spawn(move || {
            let mut next_machine_read = Instant::now();
            loop {
                if read_stop.load(Ordering::Acquire) {
                    break;
                }
                // The machine list is re-read on a 2 s timer; a remote document
                // request wakes this reader sooner, so neither waits on the other.
                if Instant::now() >= next_machine_read {
                    let result = read_backend
                        .core()
                        .machine_list()
                        .map(sort_machines)
                        .map_err(Error::Core);
                    replace_latest(&read_results, result);
                    next_machine_read = Instant::now() + MACHINE_REFRESH;
                }
                if let Some(request) = take_latest(&read_requests) {
                    let result = parse_document(
                        read_backend.core().doc_get(NAME, Some(&request.machine_id)),
                    );
                    replace_latest(&read_remote_results, (request, result));
                }
                let refresh = next_machine_read.saturating_duration_since(Instant::now());
                match woken.recv_timeout(refresh) {
                    // A request is waiting: the next pass reads it.
                    Ok(()) | Err(mpsc::RecvTimeoutError::Timeout) => {}
                    // The observer dropped its requests: nothing is left to read.
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        })
    {
        projection.refresh_machines(epoch, Err(Error::Worker(error)));
        publish(mailbox, projection);
    }
    let mut observed_selection = RemoteSelection::default();
    while !stop.load(Ordering::Acquire) {
        let current_selection = selected_remote(selection);
        if current_selection != observed_selection {
            observed_selection = current_selection;
            let request = projection.remote.select(
                epoch,
                observed_selection.generation,
                observed_selection.machine_id.clone(),
                projection.machines.as_deref(),
            );
            if let Some(request) = request {
                remote_requests.replace(request);
            }
            projection.revision += 1;
            publish(mailbox, projection);
        }
        let batch = changes.next_batch(Duration::from_millis(200))?;
        let remote_notice = batch.missed
            || batch
                .documents
                .iter()
                .any(|notice| notice.machine.is_some() && notice.name == NAME);
        if let Some(request) = projection.remote.invalidate(epoch, &batch) {
            remote_requests.replace(request);
        }
        let document =
            needs_document(&batch).then(|| parse_document(backend.core().doc_get(NAME, None)));
        if batch.missed || !batch.changes.is_empty() || document.is_some() || remote_notice {
            projection.batch(epoch, batch, document);
            if remote_notice {
                projection.revision += 1;
            }
            publish(mailbox, projection);
        }
        if let Some(result) = take_latest(&machine_results) {
            projection.refresh_machines(epoch, result);
            if let Some(request) = projection
                .remote
                .catalog(epoch, projection.machines.as_deref())
            {
                remote_requests.replace(request);
            }
            publish(mailbox, projection);
        }
        if let Some((request, result)) = take_latest(&remote_results) {
            projection.remote.complete(request, result);
            projection.revision += 1;
            publish(mailbox, projection);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
