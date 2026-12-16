// ABOUTME: Verifies a value the worker could not write is kept and tried again.
// ABOUTME: Holds the first attempt to a failure so the retry is deterministic.
use super::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// A value that counts each attempt to write it, and can be made to fail the
/// way a torn write does: as text this build cannot produce.
struct Attempted {
    attempts: Arc<AtomicUsize>,
    failing: Arc<AtomicBool>,
    tried: mpsc::SyncSender<()>,
}

impl Serialize for Attempted {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Read before the attempt is announced, so the first one has failed
        // before the test can let it succeed.
        let failing = self.failing.load(Ordering::SeqCst);
        self.attempts.fetch_add(1, Ordering::SeqCst);
        let _ = self.tried.try_send(());
        if failing {
            return Err(serde::ser::Error::custom("not this time"));
        }
        7u32.serialize(serializer)
    }
}

#[test]
fn a_value_that_cannot_be_written_is_tried_again_until_it_is() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.json");
    let attempts = Arc::new(AtomicUsize::new(0));
    let failing = Arc::new(AtomicBool::new(true));
    let (tried, attempt) = mpsc::sync_channel(1);
    let writer = Writer::start("state-retry", path.clone()).unwrap();
    writer.save(Attempted {
        attempts: attempts.clone(),
        failing: failing.clone(),
        tried,
    });
    assert!(
        attempt
            .recv_timeout(std::time::Duration::from_secs(5))
            .is_ok(),
        "the first attempt"
    );
    assert!(!path.exists());

    // A retry may already have failed before this thread clears the flag.
    // The worker must keep the value through every failed attempt.
    failing.store(false, Ordering::SeqCst);
    assert!(
        attempt
            .recv_timeout(std::time::Duration::from_secs(5))
            .is_ok(),
        "a second attempt"
    );
    writer.finish();
    assert!(attempts.load(Ordering::SeqCst) >= 2);
    assert_eq!(
        serde_json::from_slice::<u32>(&fs::read(&path).unwrap()).unwrap(),
        7
    );
}
