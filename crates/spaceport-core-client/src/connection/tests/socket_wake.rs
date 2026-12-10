// ABOUTME: Checks that a queued frame wakes the Core worker before the idle cap.
// ABOUTME: Covers coalescing, hang-up, partial frames, batches, and teardown.

use super::*;
use crate::tests::{MockCore, Socket, every_method, hello_reply};

/// Longer than any test's own deadline: a wait left to the cap fails the test.
const IDLE: Duration = Duration::from_secs(30);
/// How long a test waits for what only a wake can deliver.
const WAIT: Duration = Duration::from_secs(5);

/// A socket pair whose client end reads far past `WAIT`, so the read timeout
/// cannot stand in for a wake; the peer keeps `POLL` so its reads fail fast.
fn patient_pair() -> (Socket, Socket) {
    let (client, server) = crate::tests::pair();
    client.set_read_timeout(Some(IDLE)).unwrap();
    (client, server)
}

/// Until the worker is in a wait. Only then can a queued frame arrive by its
/// wake; one queued earlier could ride the pass the worker is about to run.
fn waited(client: &Core) {
    let deadline = Instant::now() + WAIT;
    while client.waits.load(Ordering::Acquire) == 0 {
        assert!(Instant::now() < deadline, "the worker never waited");
        thread::yield_now();
    }
}

/// A client whose worker waits `IDLE` with nothing queued.
fn connected_idle() -> (Core, MockCore) {
    let (client, server) = patient_pair();
    let core =
        thread::spawn(move || MockCore::accept(server, &hello_reply("0.1.13", &every_method())));
    let client = Core::over_idle(client, IDLE).unwrap();
    let (core, _) = core.join().unwrap();
    (client, core)
}

#[test]
fn a_queued_frame_ends_the_wait_before_the_idle_cap() {
    let (client, mut core) = connected_idle();
    waited(&client);
    client.link.send(1, Kind::Data, b"typed").unwrap();
    let frame = core.frame();
    assert_eq!(
        (frame.channel, frame.kind, frame.payload),
        (1, Kind::Data, b"typed".to_vec())
    );
}

#[test]
fn wakes_coalesce_and_are_drained_by_one_wait() {
    let (stream, _peer) = patient_pair();
    let (wake, wait) = wake::pair().unwrap();
    for _ in 0..1000 {
        wake.wake();
    }
    assert!(!wake::ready(&stream, &wait, Duration::ZERO).unwrap());
    // The drained wakes leave nothing to end the next wait, which runs out.
    let start = Instant::now();
    assert!(!wake::ready(&stream, &wait, Duration::from_millis(20)).unwrap());
    assert!(start.elapsed() >= Duration::from_millis(20));
}

#[test]
fn inbound_data_and_hang_up_report_the_stream_readable() {
    let (wake, wait) = wake::pair().unwrap();
    let (stream, mut peer) = patient_pair();
    peer.write_all(&[0]).unwrap();
    assert!(wake::ready(&stream, &wait, IDLE).unwrap());
    let (stream, peer) = patient_pair();
    drop(peer);
    assert!(wake::ready(&stream, &wait, IDLE).unwrap());
    drop(wake);
}

#[test]
fn a_partial_frame_survives_a_wake_between_its_bytes() {
    let (mut stream, mut peer) = patient_pair();
    let (wake, wait) = wake::pair().unwrap();
    let payload = br#"{"jsonrpc":"2.0","id":1,"result":{}}"#;
    let frame = crate::frame::encode(0, Kind::Data, payload).unwrap();
    let mut decoder = Decoder::default();
    let mut buffer = [0; 4096];

    peer.write_all(&frame[..5]).unwrap();
    assert!(wake::ready(&stream, &wait, IDLE).unwrap());
    let read = stream.read(&mut buffer).unwrap();
    decoder.push(&buffer[..read]);
    assert!(
        decoder.next_frame().unwrap().is_none(),
        "a header alone is not a frame"
    );

    // A queued frame ends the wait between the halves; the decoder keeps them.
    wake.wake();
    assert!(!wake::ready(&stream, &wait, Duration::ZERO).unwrap());
    assert!(decoder.next_frame().unwrap().is_none());

    peer.write_all(&frame[5..]).unwrap();
    assert!(wake::ready(&stream, &wait, IDLE).unwrap());
    let read = stream.read(&mut buffer).unwrap();
    decoder.push(&buffer[..read]);
    let decoded = decoder.next_frame().unwrap().unwrap();
    assert_eq!(
        (decoded.channel, decoded.kind, decoded.payload),
        (0, Kind::Data, payload.to_vec())
    );
}

#[test]
fn a_batch_bound_writes_its_share_and_leaves_the_rest_as_work() {
    let (mut worker, link) = memory_worker(3 * WRITE_BATCH);
    for index in 0..3 * WRITE_BATCH {
        link.send(1, Kind::Data, index.to_string().as_bytes())
            .unwrap();
    }
    // A pass stops at a batch; what it leaves behind is work to do, never
    // something to wait on.
    assert!(worker.write_queued().unwrap());
    assert!(worker.has_work());
    assert!(worker.write_queued().unwrap());
    assert!(worker.has_work());
    assert!(worker.write_queued().unwrap());
    assert!(!worker.has_work(), "every queued frame is written");
}

#[test]
fn more_frames_than_one_batch_arrive_whole_and_in_order() {
    let (client, mut core) = connected_idle();
    waited(&client);
    let total = 3 * WRITE_BATCH;
    for index in 0..total {
        client
            .link
            .send(1, Kind::Data, index.to_string().as_bytes())
            .unwrap();
    }
    let mut received = Vec::new();
    for _ in 0..total {
        let frame = core.frame();
        assert_eq!((frame.channel, frame.kind), (1, Kind::Data));
        received.push(String::from_utf8(frame.payload).unwrap());
    }
    // Every frame arrived once, in the order it was queued.
    let expected: Vec<String> = (0..total).map(|index| index.to_string()).collect();
    assert_eq!(received, expected);
}

#[test]
fn a_full_queue_is_busy_and_wakes_nothing() {
    let (stream, _peer) = patient_pair();
    let (outbound, queue) = crossbeam_channel::bounded(1);
    let (wake, wait) = wake::pair().unwrap();
    let link = Link::new(outbound, wake);
    link.send(7, Kind::Data, b"one").unwrap();
    // Spend the wake the accepted frame raised.
    assert!(!wake::ready(&stream, &wait, Duration::ZERO).unwrap());
    assert!(matches!(link.send(7, Kind::Data, b"two"), Err(Error::Busy)));
    // A refused frame raises no wake, so the next wait runs to its cap.
    let start = Instant::now();
    assert!(!wake::ready(&stream, &wait, Duration::from_millis(20)).unwrap());
    assert!(start.elapsed() >= Duration::from_millis(20));
    assert_eq!(queue.len(), 1);
}

#[test]
fn a_dropped_stream_closes_its_channel_before_the_idle_cap() {
    let (client, mut core) = connected_idle();
    let client = Arc::new(client);
    let subscribed = thread::spawn({
        let client = Arc::clone(&client);
        move || client.subscribe()
    });
    let request = core.request();
    core.answer(&request, json!({"channel": 3, "seq": 1, "terminals": []}));
    let subscription = subscribed.join().unwrap().unwrap();
    waited(&client);
    // The release alone is not work; its wake is what the worker must notice.
    drop(subscription);
    let close = core.frame();
    assert_eq!((close.channel, close.kind), (3, Kind::Close));
}

#[test]
fn dropping_the_core_ends_the_worker_without_the_idle_cap() {
    let (client, mut core) = connected_idle();
    let client = Arc::new(client);
    let subscribed = thread::spawn({
        let client = Arc::clone(&client);
        move || client.subscribe()
    });
    let request = core.request();
    core.answer(&request, json!({"channel": 3, "seq": 1, "terminals": []}));
    let mut subscription = subscribed.join().unwrap().unwrap();
    // Only a wake ends the worker's wait before `IDLE`, and its loss is what
    // the subscription reports.
    waited(&client);
    drop(client);
    assert!(matches!(subscription.next(WAIT), Err(Error::Lost)));
}
