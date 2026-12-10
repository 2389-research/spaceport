//! A sampler whose thread ended on its own is replaced on the next poll,
//! rather than keeping its host's last reading forever.
use super::*;
use crate::{
    host_load::{Monitor, Worker},
    worker_stop::Stop,
};
use std::sync::{Arc, mpsc};

/// A reading no parser can produce, so nothing a sampler reports can bring it
/// back by chance.
fn seeded() -> Load {
    load(120., Memory::Percent(150.))
}

#[test]
fn a_sampler_that_ended_is_replaced_on_the_next_poll() {
    let mut hosts = HostLoad::default();
    // A worker whose thread has ended: the sender of its results is gone, so
    // its receiver reports the disconnect and never a sample.
    let (sender, results) = mpsc::sync_channel(2);
    drop(sender);
    let stop = Arc::new(Stop::default());
    hosts.monitors.insert(
        Host::Local,
        Monitor {
            worker: Some(Worker {
                stop: stop.clone(),
                results,
            }),
            reading: Reading {
                error: None,
                found: seeded(),
            },
        },
    );
    assert_eq!(hosts.get(&Host::Local), Some(&seeded()));
    // Finding the dead sampler takes the whole monitor with it, so the frozen
    // reading goes and the window is told it did.
    assert!(hosts.poll([Host::Local]), "the reading it froze on goes");
    assert_eq!(hosts.get(&Host::Local), None, "nothing is shown as current");
    // The poll after that finds the host unwatched and starts a new sampler,
    // which is what keeps its load from freezing for good.
    hosts.poll([Host::Local]);
    let monitor = hosts
        .monitors
        .get(&Host::Local)
        .expect("the next poll leaves a monitor for the host");
    let worker = monitor.worker.as_ref().expect("and a sampler behind it");
    assert!(
        !Arc::ptr_eq(&worker.stop, &stop),
        "a new sampler, not the one that ended"
    );
}

#[test]
fn a_sampler_that_is_still_running_keeps_its_monitor() {
    let mut hosts = HostLoad::default();
    let stop = Arc::new(Stop::default());
    let (_sender, results) = mpsc::sync_channel(2);
    hosts.monitors.insert(
        Host::Local,
        Monitor {
            worker: Some(Worker {
                stop: stop.clone(),
                results,
            }),
            reading: Reading {
                error: None,
                found: seeded(),
            },
        },
    );
    assert!(!hosts.poll([Host::Local]), "nothing shown changed");
    let monitor = hosts.monitors.get(&Host::Local).expect("the host is kept");
    let worker = monitor.worker.as_ref().expect("with its sampler");
    assert!(
        Arc::ptr_eq(&worker.stop, &stop),
        "a live sampler is not replaced"
    );
    assert_eq!(
        monitor.reading.found,
        seeded(),
        "and keeps the reading it already showed"
    );
}
