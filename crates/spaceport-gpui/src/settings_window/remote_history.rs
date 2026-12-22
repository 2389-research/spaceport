// ABOUTME: Implements Settings remote history interactions.
// ABOUTME: Connects native controls to Settings state and persistence.
//! Herdr's pane history switch on each connected SSH host. Every host's
//! daemon reads its own config, so each host's row reads that host's file over
//! SSH on a background worker. The switch itself belongs to the host: Settings
//! shows what it reads and changes nothing there.
// i18n: migrated

use super::SettingsWindow;
use crate::herdr_settings::RemotePaneHistory;
use gpui::Context;
use spaceport_client::{ConnectTarget, ScriptHost, SshLane};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

pub(super) enum HostState {
    Loading,
    Ready(RemotePaneHistory),
    /// Display text with the causes, such as the SSH failure, prepared once.
    Failed(String),
}

pub(super) struct Host {
    pub target: String,
    pub label: String,
    pub state: HostState,
    generation: u64,
    cancel: Arc<AtomicBool>,
}

impl Drop for Host {
    /// A host that disconnects, is reloaded, or leaves with the window stops
    /// its SSH command.
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

/// Work for a background worker, fenced by `generation` so a late result
/// cannot overwrite a newer read of the same host.
#[derive(Debug)]
pub(super) struct Job {
    pub target: String,
    pub generation: u64,
    pub cancel: Arc<AtomicBool>,
}

/// Reads one host's switch; tests swap in a reader that never opens SSH.
pub(super) type RemoteRead =
    Arc<dyn Fn(&str, &AtomicBool) -> crate::Result<RemotePaneHistory> + Send + Sync>;

pub(super) struct RemoteHistory {
    hosts: Vec<Host>,
    generation: u64,
    pub read: RemoteRead,
}

impl Default for RemoteHistory {
    fn default() -> Self {
        Self {
            hosts: Vec::new(),
            generation: 0,
            read: Arc::new(|target, cancel| {
                RemotePaneHistory::load(ScriptHost::Ssh(target, SshLane::Quick), cancel)
                    .map_err(crate::Error::from)
            }),
        }
    }
}

impl RemoteHistory {
    pub fn hosts(&self) -> &[Host] {
        &self.hosts
    }

    fn host(&mut self, target: String, label: String) -> (Host, Job) {
        self.generation = self.generation.wrapping_add(1);
        let cancel = Arc::new(AtomicBool::new(false));
        let job = Job {
            target: target.clone(),
            generation: self.generation,
            cancel: cancel.clone(),
        };
        let host = Host {
            target,
            label,
            state: HostState::Loading,
            generation: self.generation,
            cancel,
        };
        (host, job)
    }

    /// Follows `connected` (label, target) pairs in order, one entry per
    /// target. New hosts start loading; with `reload`, so does every kept one.
    pub fn sync(
        &mut self,
        connected: impl IntoIterator<Item = (String, String)>,
        reload: bool,
    ) -> Vec<Job> {
        let mut previous = std::mem::take(&mut self.hosts);
        let mut jobs = Vec::new();
        for (label, target) in connected {
            if self.hosts.iter().any(|host| host.target == target) {
                continue;
            }
            let kept = if reload {
                None
            } else {
                previous
                    .iter()
                    .position(|host| host.target == target)
                    .map(|index| previous.swap_remove(index))
            };
            let host = match kept {
                Some(mut host) => {
                    host.label = label;
                    host
                }
                None => {
                    let (host, job) = self.host(target, label);
                    jobs.push(job);
                    host
                }
            };
            self.hosts.push(host);
        }
        jobs
    }

    /// Applies a finished read. `false` when the host has since gone or been
    /// read again.
    pub fn finish(
        &mut self,
        target: &str,
        generation: u64,
        result: crate::Result<RemotePaneHistory>,
    ) -> bool {
        let Some(host) = self
            .hosts
            .iter_mut()
            .find(|host| host.target == target && host.generation == generation)
        else {
            return false;
        };
        host.state = match result {
            Ok(history) => HostState::Ready(history),
            Err(error) => HostState::Failed(describe(&error)),
        };
        true
    }
}

impl SettingsWindow {
    /// Connected SSH endpoints as (label, target), one per host: sessions on
    /// one host share its config.
    fn connected_ssh_hosts(&self) -> Vec<(String, String)> {
        let mut hosts: Vec<(String, String)> = Vec::new();
        for host in &self.source_window.hosts {
            if let ConnectTarget::Ssh { target, .. } = &host.target
                && !hosts.iter().any(|(_, known)| known == target)
            {
                hosts.push((host.label.clone(), target.clone()));
            }
        }
        hosts
    }

    /// Cheap when nothing changed: the source notifies on every update, and
    /// this repaints Settings only when its host list does.
    pub(super) fn sync_remote_history(&mut self, reload: bool, cx: &mut Context<Self>) {
        let hosts = self.connected_ssh_hosts();
        let unchanged = !reload
            && hosts.len() == self.remote_history.hosts.len()
            && hosts
                .iter()
                .zip(&self.remote_history.hosts)
                .all(|((label, target), host)| *label == host.label && *target == host.target);
        if unchanged {
            return;
        }
        for job in self.remote_history.sync(hosts, reload) {
            let read = self.remote_history.read.clone();
            let task = cx.background_executor().spawn(async move {
                let result = read(&job.target, &job.cancel);
                (job, result)
            });
            cx.spawn(async move |this, cx| {
                let (job, result) = task.await;
                let _ = this.update(cx, |this, cx| {
                    if this
                        .remote_history
                        .finish(&job.target, job.generation, result)
                    {
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }
}

/// The error and its causes. A wrapper that displays its source verbatim
/// would repeat it, so a cause equal to the text before it is skipped.
fn describe(error: &(dyn std::error::Error + 'static)) -> String {
    let mut parts: Vec<String> = Vec::new();
    for cause in std::iter::successors(Some(error), |cause| cause.source()) {
        let text = cause.to_string();
        if parts.last() != Some(&text) && !text.is_empty() {
            parts.push(text);
        }
    }
    parts.join(": ")
}

#[cfg(test)]
mod tests;
