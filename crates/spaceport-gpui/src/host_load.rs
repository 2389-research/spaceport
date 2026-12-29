//! Each connected host's CPU and memory load, for the sidebar's host rows and
//! `spaceport host load`.
//!
//! Every host has its own worker thread sampling it every few seconds through
//! one long-lived `sh`: a local one for this machine, the host's own over SSH
//! for a remote one, and a distribution's own through `wsl.exe` for WSL. The UI
//! thread only starts and stops workers and takes their answers on later ticks,
//! so a slow `top` or an unreachable host never blocks rendering or delays
//! another host. These are the machines' own numbers; nothing about them rides
//! on the Herdr wire, and a daemon-reported value stays the daemon's to send.

mod error;
mod render;
mod sample;

pub(crate) use error::Error;
#[cfg(test)]
mod tests;

use crate::worker_stop::Stop;
pub(crate) use render::{pressure_word, summary};
use spaceport_control_protocol::protocol::hosts::MemoryPressure;
use spaceport_endpoint::period;
use spaceport_remote::{Host, Shell};
use std::{
    collections::HashMap,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};

/// Load is read at human pace, and `top` is not free on a laptop.
const INTERVAL: Duration = Duration::from_secs(10);
/// A host that could not be sampled is tried again after this long.
const RETRY: Duration = Duration::from_secs(30);
const STEP_TIMEOUT: Duration = Duration::from_secs(10);
/// Hosts are few; an unbounded endpoint list still cannot start more workers.
const HOST_LIMIT: usize = 16;

/// One host's latest load. Nothing here is made up: what the host did not
/// report is `None` or [`Memory::Unavailable`], never zero.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Load {
    /// Percent of CPU in use over the time between two samples.
    pub cpu: Option<f32>,
    pub memory: Memory,
}

/// A host's memory use, in the shape its platform reports it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Memory {
    /// Percent of the host's memory in use.
    Percent(f32),
    /// macOS reports pressure rather than a percentage.
    Pressure(MemoryPressure),
    /// The host did not report it.
    #[default]
    Unavailable,
}

impl Load {
    /// How hard the host is working, from 0 to 1, for a scene to show: the
    /// harder pressed of its processor and its memory. An ordinary machine's
    /// background work and a well-used memory are 0, as is what went unreported.
    pub(crate) fn strain(&self) -> f32 {
        let share = |percent: f32, from: f32, to: f32| {
            if percent.is_finite() {
                ((percent - from) / (to - from)).clamp(0., 1.)
            } else {
                0.
            }
        };
        let cpu = self.cpu.map_or(0., |percent| share(percent, 25., 95.));
        let memory = match self.memory {
            Memory::Percent(percent) => share(percent, 80., 98.),
            Memory::Pressure(MemoryPressure::Warn) => 0.5,
            Memory::Pressure(MemoryPressure::Critical) => 1.,
            Memory::Pressure(MemoryPressure::Normal) | Memory::Unavailable => 0.,
        };
        cpu.max(memory)
    }
}

/// The shell a host is sampled through.
fn open(host: &Host) -> Result<Shell, Error> {
    match host {
        Host::Local => local_shell(),
        Host::Ssh(target) => Shell::connect(target).map_err(Error::Scan),
        // A distribution is sampled as a Linux host, from its own `/proc`.
        Host::Wsl(distro) => Shell::connect_wsl(distro).map_err(Error::Scan),
    }
}

#[cfg(unix)]
fn local_shell() -> Result<Shell, Error> {
    let mut command = spaceport_client::new_command("/bin/sh");
    command
        .arg("-s")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    Shell::start(command).map_err(Error::Scan)
}

/// Windows has neither `/proc` nor `sysctl`, and its own tools are not wired
/// up, so this machine's load goes unread rather than shown as an idle one.
#[cfg(windows)]
fn local_shell() -> Result<Shell, Error> {
    Err(Error::Unsupported)
}

fn step(shell: &mut Shell) -> Result<sample::Sample, Error> {
    let output = shell
        .run(sample::COMMAND, STEP_TIMEOUT)
        .map_err(Error::Scan)?;
    sample::parse(&output.stdout)
}

struct Worker {
    stop: Arc<Stop>,
    results: mpsc::Receiver<Result<Load, Error>>,
}

impl Drop for Worker {
    /// The thread ends after its current sample; nothing waits for it here.
    fn drop(&mut self) {
        self.stop.stop();
    }
}

fn spawn(host: Host) -> Option<Worker> {
    let stop = Arc::new(Stop::default());
    let (sender, results) = mpsc::sync_channel(2);
    let shared = stop.clone();
    let spawned = thread::Builder::new()
        .name("spaceport-host-load".into())
        .spawn(move || run(&host, &shared, &sender));
    match spawned {
        Ok(_) => Some(Worker { stop, results }),
        Err(error) => {
            tracing::warn!(category = "host-load", %error, "could not start a load sampler");
            None
        }
    }
}

fn run(host: &Host, stop: &Stop, results: &mpsc::SyncSender<Result<Load, Error>>) {
    let mut shell: Option<Shell> = None;
    // The CPU counters of the sample before this one, which turn the next
    // sample's counters into a percent.
    let mut counters: Option<sample::Cpu> = None;
    loop {
        let opened = match shell.take() {
            Some(shell) => Ok(shell),
            None => open(host),
        };
        let result = opened.and_then(|mut opened| {
            let sample = step(&mut opened);
            // A failed step leaves the shell unusable; a missing source does not.
            if !matches!(sample, Err(Error::Scan(_))) {
                shell = Some(opened);
            }
            let (load, next) = sample?.load(counters);
            counters = next;
            Ok(load)
        });
        let waited = if result.is_ok() { INTERVAL } else { RETRY };
        // Each host takes its own share of the wait, so machines that came up
        // together do not read theirs on one frame.
        let due = Instant::now() + period(host, waited);
        match results.try_send(result) {
            // The UI is behind; it will take the next one.
            Ok(()) | Err(mpsc::TrySendError::Full(_)) => {}
            Err(mpsc::TrySendError::Disconnected(_)) => return,
        }
        if !stop.wait(due) {
            return;
        }
    }
}

/// One host's latest reading.
#[derive(Default)]
struct Reading {
    /// Why the latest sample failed, as last logged; the last good load stays
    /// shown.
    error: Option<String>,
    /// What that sample found, as it last succeeded.
    found: Load,
}

impl Reading {
    /// Whether anything shown changed.
    fn apply(&mut self, result: Result<Load, Error>) -> bool {
        match result {
            Ok(found) => {
                self.error = None;
                if found == self.found {
                    return false;
                }
                self.found = found;
                true
            }
            Err(error) => {
                // Nothing shown changes; the reason is logged once, not every retry.
                let text = error.to_string();
                if self.error.as_deref() != Some(text.as_str()) {
                    tracing::warn!(category = "host-load", error = ?error, "could not read system load");
                    self.error = Some(text);
                }
                false
            }
        }
    }
}

#[derive(Default)]
struct Monitor {
    /// None once its thread could not start. A thread that ends on its own
    /// takes its monitor with it, so the next poll starts a new one.
    worker: Option<Worker>,
    reading: Reading,
}

/// Every watched host's latest load, keyed by host.
#[derive(Default)]
pub(crate) struct HostLoad {
    monitors: HashMap<Host, Monitor>,
}

impl HostLoad {
    /// `host`'s latest load; None while nothing has been read from it.
    pub(crate) fn get(&self, host: &Host) -> Option<&Load> {
        let found = &self.monitors.get(host)?.reading.found;
        (*found != Load::default()).then_some(found)
    }

    /// Shows `load` for `host` as if a sample had read it, with no worker.
    #[cfg(any(test, feature = "integration-test"))]
    pub(crate) fn seed(&mut self, host: Host, load: Load) {
        self.monitors.insert(
            host,
            Monitor {
                worker: None,
                reading: Reading {
                    error: None,
                    found: load,
                },
            },
        );
    }

    /// Samples exactly `hosts` (at most [`HOST_LIMIT`]): starts workers for new
    /// ones, stops and forgets the rest, and takes finished samples, forgetting
    /// a host whose sampler ended so the next poll starts a new one. Returns
    /// whether anything shown changed.
    pub fn poll(&mut self, hosts: impl IntoIterator<Item = Host>) -> bool {
        let mut wanted: Vec<Host> = Vec::new();
        for host in hosts {
            if wanted.len() == HOST_LIMIT {
                break;
            }
            // Several sessions on one machine share its sample.
            if !wanted.contains(&host) {
                wanted.push(host);
            }
        }
        let mut changed = false;
        self.monitors.retain(|host, monitor| {
            let keep = wanted.contains(host);
            changed |= !keep && monitor.reading.found != Load::default();
            keep
        });
        for host in wanted {
            self.monitors
                .entry(host)
                .or_insert_with_key(|host| Monitor {
                    worker: spawn(host.clone()),
                    reading: Reading::default(),
                });
        }
        // A sampler whose thread ended leaves no worker and no receiver, so
        // its monitor is dropped below rather than kept with a frozen reading.
        let mut ended: Vec<Host> = Vec::new();
        for (host, monitor) in &mut self.monitors {
            while let Some(worker) = &monitor.worker {
                match worker.results.try_recv() {
                    Ok(result) => changed |= monitor.reading.apply(result),
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        ended.push(host.clone());
                        break;
                    }
                }
            }
        }
        // A host that keeps dying is retried at poll rate, but its sampler's
        // own RETRY spaces out a host that keeps failing to answer.
        for host in ended {
            changed |= self
                .monitors
                .remove(&host)
                .is_some_and(|monitor| monitor.reading.found != Load::default());
        }
        changed
    }
}
