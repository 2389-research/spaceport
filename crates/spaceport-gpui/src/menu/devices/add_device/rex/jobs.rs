// ABOUTME: Start the catalog writes and connect attempts a Rex panel asks for.
// ABOUTME: Order their answers, and let a test answer them itself.
use super::presets;
use super::propose::Checked;
use super::{Devices, Host, hosts};
use gpui::*;
use std::sync::{Arc, Mutex};

impl Devices {
    /// The number of the catalog write a panel is starting.
    pub(super) fn begin_catalog_write(&mut self) -> u64 {
        self.catalog_writes += 1;
        self.catalog_writes
    }

    /// Whether the answer to catalog write `write` is the newest one: a write
    /// that answers after a later one has nothing to apply, because the disk
    /// and the window already hold what the later write returned.
    pub(super) fn catalog_answer_is_newest(&mut self, write: u64) -> bool {
        if write <= self.catalog_applied {
            return false;
        }
        self.catalog_applied = write;
        true
    }

    /// One catalog job on the background executor, whose answer the panel that
    /// asked applies.
    #[cfg(not(test))]
    pub(super) fn start_catalog_job(
        &mut self,
        job: impl Future<Output = Result<Vec<Host>, hosts::Error>> + Send + 'static,
        cx: &mut App,
    ) -> Task<Result<Vec<Host>, hosts::Error>> {
        let _ = self;
        cx.background_spawn(job)
    }

    /// A test answers every catalog job itself, with the catalog the job would
    /// have written: nothing in a test dials the address a readdress checks or
    /// writes this machine's saved devices, so the job is dropped unrun.
    #[cfg(test)]
    pub(super) fn start_catalog_job(
        &mut self,
        job: impl Future<Output = Result<Vec<Host>, hosts::Error>> + Send + 'static,
        cx: &mut App,
    ) -> Task<Result<Vec<Host>, hosts::Error>> {
        drop(job);
        let (answer, wait) = futures_channel::oneshot::channel();
        self.writes.push(answer);
        cx.background_spawn(
            async move { wait.await.unwrap_or_else(|_| Err(hosts::Error::Missing)) },
        )
    }

    /// One connect attempt on the background executor. A test never dials a
    /// device, so there the attempt is dropped unrun and waits for nothing: the
    /// test reads the state the app is in while the device is opening.
    #[cfg(not(test))]
    pub(super) fn start_connect_job<T: Send + 'static>(
        &mut self,
        job: impl Future<Output = T> + Send + 'static,
        cx: &mut App,
    ) -> Task<T> {
        let _ = self;
        cx.background_spawn(job)
    }

    /// The attempt is dropped unrun, so the app is left opening the device:
    /// that is the state a test reads, and no fixture dials anything.
    #[cfg(test)]
    pub(super) fn start_connect_job<T: Send + 'static>(
        &mut self,
        job: impl Future<Output = T> + Send + 'static,
        cx: &mut App,
    ) -> Task<T> {
        drop(job);
        cx.background_spawn(std::future::pending())
    }

    /// One proposal check on the background executor, whose answer the
    /// parked request reads from `done`. A test answers it itself: nothing in
    /// a test reads this machine's saved devices or dials an SSH alias.
    #[cfg(not(test))]
    pub(crate) fn start_propose_job(
        &mut self,
        job: impl Future<Output = Checked> + Send + 'static,
        done: Arc<Mutex<Option<Checked>>>,
        cx: &mut App,
    ) -> Task<()> {
        let _ = self;
        cx.background_spawn(async move {
            let checked = job.await;
            if let Ok(mut slot) = done.lock() {
                *slot = Some(checked);
            }
        })
    }

    /// The check is dropped unrun and waits for the answer a test gives.
    #[cfg(test)]
    pub(crate) fn start_propose_job(
        &mut self,
        job: impl Future<Output = Checked> + Send + 'static,
        done: Arc<Mutex<Option<Checked>>>,
        cx: &mut App,
    ) -> Task<()> {
        drop(job);
        let (answer, wait) = futures_channel::oneshot::channel();
        self.proposes.push(answer);
        cx.background_spawn(async move {
            let checked = wait
                .await
                .unwrap_or_else(|_| Checked::Unavailable("dropped".into()));
            if let Ok(mut slot) = done.lock() {
                *slot = Some(checked);
            }
        })
    }

    /// Answers the proposal check a request started, as the check would.
    #[cfg(test)]
    pub(crate) fn answer_propose(&mut self, checked: Checked) -> bool {
        self.proposes
            .pop()
            .is_some_and(|answer| answer.send(checked).is_ok())
    }

    /// Answers the catalog job a panel started, as the catalog would. Answers
    /// the newest one first, since a test asks for one change at a time.
    #[cfg(test)]
    pub(super) fn answer_catalog_write(&mut self, saved: Result<Vec<Host>, hosts::Error>) -> bool {
        self.writes
            .pop()
            .is_some_and(|write| write.send(saved).is_ok())
    }

    /// One read of the saved presets on the background executor, whose answer
    /// the panel applies.
    #[cfg(not(test))]
    pub(super) fn start_preset_job(
        &mut self,
        job: impl Future<Output = presets::Read> + Send + 'static,
        cx: &mut App,
    ) -> Task<presets::Read> {
        let _ = self;
        cx.background_spawn(job)
    }

    /// A test answers every preset read itself: nothing in a test reads this
    /// machine's preset file or checks what its file system holds.
    #[cfg(test)]
    pub(super) fn start_preset_job(
        &mut self,
        job: impl Future<Output = presets::Read> + Send + 'static,
        cx: &mut App,
    ) -> Task<presets::Read> {
        drop(job);
        let (answer, wait) = futures_channel::oneshot::channel();
        self.reads.push(answer);
        cx.background_spawn(async move {
            wait.await
                .unwrap_or_else(|_| Err(presets::ReadError::Abandoned))
        })
    }

    /// Answers the preset read a panel started, as a read of the file would.
    #[cfg(test)]
    pub(super) fn answer_preset_read(&mut self, entries: presets::Read) -> bool {
        self.reads
            .pop()
            .is_some_and(|read| read.send(entries).is_ok())
    }
}
