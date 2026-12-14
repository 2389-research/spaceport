use std::{
    io::Write,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use crossbeam_channel::unbounded;
use serde_json::json;

use super::*;

/// How long a test waits for the writer to report, only to fail a stuck run.
const WAIT: Duration = Duration::from_secs(10);

/// An agent's input that fails once it has taken a number of bytes, keeps what
/// it took, and remembers every write it was handed.
struct FakeInput {
    /// Whether a flush reports a broken pipe.
    flush_fails: bool,
    /// How many bytes it takes before every write fails.
    limit: usize,
    taken: Arc<Mutex<Vec<u8>>>,
    tried: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Write for FakeInput {
    fn write(&mut self, out: &[u8]) -> std::io::Result<usize> {
        self.tried.lock().unwrap().push(out.to_vec());
        let taken = self.taken.lock().unwrap().len();
        if taken >= self.limit {
            return Err(std::io::ErrorKind::BrokenPipe.into());
        }
        let take = (self.limit - taken).min(out.len());
        self.taken.lock().unwrap().extend_from_slice(&out[..take]);
        Ok(take)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self.flush_fails {
            true => Err(std::io::ErrorKind::BrokenPipe.into()),
            false => Ok(()),
        }
    }
}

/// A writer over [`FakeInput`], and what it made of the lines it was given.
struct FailingWriter {
    failures: Receiver<Error>,
    taken: Arc<Mutex<Vec<u8>>>,
    tried: Arc<Mutex<Vec<Vec<u8>>>>,
    writer: thread::JoinHandle<()>,
}

impl FailingWriter {
    /// A writer whose input takes `limit` bytes before it fails, and whose
    /// flush fails when asked to, with the way to hand it lines.
    fn new(limit: usize, flush_fails: bool) -> (Outbox, Self) {
        let taken: Arc<Mutex<Vec<u8>>> = Arc::default();
        let tried: Arc<Mutex<Vec<Vec<u8>>>> = Arc::default();
        let input = FakeInput {
            flush_fails,
            limit,
            taken: Arc::clone(&taken),
            tried: Arc::clone(&tried),
        };
        let (reported, failures) = unbounded();
        let (outbox, writer) = spawn_writer(input, move |error| {
            let _ = reported.send(error);
        })
        .unwrap();
        (
            outbox,
            Self {
                failures,
                taken,
                tried,
                writer,
            },
        )
    }
}

#[test]
fn a_line_the_input_never_took_says_none_of_it_was_written() {
    let (outbox, writer) = FailingWriter::new(0, false);
    outbox.notify("session/cancel", &json!({})).unwrap();
    writer.writer.join().unwrap();

    let error = writer.failures.recv_timeout(WAIT).unwrap();
    assert!(matches!(error, Error::AgentWrite { partial: false, .. }));
    assert_eq!(
        error.to_string(),
        "could not write to the agent",
        "nothing reached it, so it holds no part of a message"
    );
    assert!(writer.taken.lock().unwrap().is_empty());
}

#[test]
fn a_line_that_stops_partway_is_reported_and_not_sent_again() {
    let (outbox, writer) = FailingWriter::new(5, false);
    outbox.notify("session/cancel", &json!({})).unwrap();
    // Whatever else was waiting is dropped rather than replayed after it.
    let _ = outbox.notify("session/cancel", &json!({}));
    writer.writer.join().unwrap();

    let error = writer.failures.recv_timeout(WAIT).unwrap();
    assert!(matches!(error, Error::AgentWrite { partial: true, .. }));
    assert_eq!(
        error.to_string(),
        "could not finish writing to the agent, so what it read is unknown"
    );
    assert!(
        writer.failures.try_recv().is_err(),
        "one report for one line"
    );
    let taken = writer.taken.lock().unwrap().clone();
    assert_eq!(taken.len(), 5, "exactly the bytes the input took");
    let tried = writer.tried.lock().unwrap();
    assert_eq!(
        &taken[..],
        &tried[0][..5],
        "the rest of the line is never handed over again"
    );
}

#[test]
fn a_flush_that_fails_says_what_the_agent_read_is_unknown() {
    let (outbox, writer) = FailingWriter::new(usize::MAX, true);
    outbox.notify("session/cancel", &json!({})).unwrap();
    writer.writer.join().unwrap();

    assert!(
        !writer.taken.lock().unwrap().is_empty(),
        "the whole line was written"
    );
    assert!(matches!(
        writer.failures.recv_timeout(WAIT).unwrap(),
        Error::AgentWrite { partial: true, .. }
    ));
}

#[test]
fn a_queue_that_closes_ends_the_writer_without_a_failure() {
    let (outbox, writer) = FailingWriter::new(usize::MAX, false);
    outbox.notify("session/cancel", &json!({})).unwrap();
    drop(outbox);
    writer.writer.join().unwrap();

    assert!(
        writer.failures.try_recv().is_err(),
        "a writer whose queue closed failed at nothing"
    );
}
