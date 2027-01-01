// ABOUTME: Regression tests for Core call ownership and stream cleanup.
// ABOUTME: Uses bounded coordination and explicitly isolated protocol fixtures.

use super::*;
use crate::tests::connected;
use std::thread;

/// A worker writing into memory, whose queue holds `capacity` frames.
pub(super) fn memory_worker(capacity: usize) -> (Worker<io::Cursor<Vec<u8>>>, Link) {
    let (outbound, queue) = crossbeam_channel::bounded(capacity);
    let (wake, wait) = wake::pair().unwrap();
    let worker = Worker {
        closing: VecDeque::new(),
        crediting: VecDeque::new(),
        decoder: Decoder::default(),
        idle: POLL,
        queue,
        shared: Arc::new(Shared::default()),
        stop: Arc::new(AtomicBool::new(false)),
        stream: io::Cursor::new(Vec::new()),
        wait: Some(wait),
        #[cfg(unix)]
        waits: Arc::default(),
        written: 0,
    };
    (worker, Link::new(outbound, wake))
}

mod abandoned;
mod credit;
mod cycles;
mod lifecycle;
mod live;
mod release;
#[cfg(unix)]
mod socket_wake;
