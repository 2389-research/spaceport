// ABOUTME: Verifies worker-owned Kind::Credit coalescing under outbound backpressure.
// ABOUTME: Checks intact reads, saturation, and silence on closed or reused channels.

use super::*;

fn register(worker: &Worker<io::Cursor<Vec<u8>>>, link: &Link, channel: u32) -> Stream {
    let route = Arc::new(Route::new(false));
    locked(&worker.shared.routes).insert(channel, Arc::clone(&route));
    Stream {
        channel,
        link: link.clone(),
        route,
        shared: Arc::clone(&worker.shared),
    }
}

fn written(worker: &Worker<io::Cursor<Vec<u8>>>) -> Vec<(u32, Kind, Vec<u8>)> {
    let mut decoder = Decoder::default();
    decoder.push(worker.stream.get_ref());
    std::iter::from_fn(|| decoder.next_frame().unwrap())
        .map(|frame| (frame.channel, frame.kind, frame.payload))
        .collect()
}

fn attachment(stream: Stream) -> Attachment {
    let terminal = serde_json::from_value(crate::tests::terminal("t5")).unwrap();
    Attachment::new(stream, terminal, false)
}

#[test]
fn a_full_outbound_queue_never_drops_a_read_chunk_and_coalesces_credit() {
    let (mut worker, link) = memory_worker(MAX_OUTBOUND);
    let stream = register(&worker, &link, 5);
    let route = Arc::clone(&stream.route);
    let attachment = attachment(stream);

    for _ in 0..MAX_OUTBOUND {
        link.send(6, Kind::Data, b"fill").unwrap();
    }
    assert!(matches!(
        link.send(6, Kind::Data, b"overflow"),
        Err(Error::Busy)
    ));

    route.push(b"hello").unwrap();
    let first = attachment.read(Duration::ZERO).unwrap();
    assert_eq!(first.bytes, b"hello");

    route.push(b"world!").unwrap();
    let second = attachment.read(Duration::ZERO).unwrap();
    assert_eq!(second.bytes, b"world!");

    while worker.has_work() || !locked(&worker.shared.credited).is_empty() {
        assert!(worker.write_queued().unwrap());
    }

    let frames = written(&worker);
    let credits: Vec<_> = frames
        .iter()
        .filter(|(channel, kind, _)| *channel == 5 && *kind == Kind::Credit)
        .collect();
    assert_eq!(
        credits,
        [&(5, Kind::Credit, 11u32.to_le_bytes().to_vec())],
        "both reads coalesced into one credit frame without failing on Busy"
    );
    let data_count = frames
        .iter()
        .filter(|(channel, kind, _)| *channel == 6 && *kind == Kind::Data)
        .count();
    assert_eq!(data_count, MAX_OUTBOUND);
}

#[test]
fn credit_is_never_sent_for_a_closed_released_or_reused_channel() {
    // Remote close followed by channel reuse before the worker flushes.
    let (mut worker, link) = memory_worker(2);
    let old = register(&worker, &link, 5);
    let old_route = Arc::clone(&old.route);
    let old_attachment = attachment(old);
    old_route.push(b"bytes").unwrap();
    assert_eq!(old_attachment.read(Duration::ZERO).unwrap().bytes, b"bytes");
    worker
        .dispatch(Frame {
            channel: 5,
            kind: Kind::Close,
            payload: Vec::new(),
        })
        .unwrap();
    let _reused = register(&worker, &link, 5);
    assert!(worker.write_queued().unwrap());
    assert!(written(&worker).is_empty());

    // Local release behind queued data skips credit for the dropped stream.
    let (mut worker, link) = memory_worker(2);
    let stream = register(&worker, &link, 7);
    let route = Arc::clone(&stream.route);
    let att = attachment(stream);
    link.send(7, Kind::Data, b"queued").unwrap();
    route.push(b"read-before-drop").unwrap();
    assert_eq!(att.read(Duration::ZERO).unwrap().bytes, b"read-before-drop");
    drop(att);
    assert!(worker.write_queued().unwrap());
    assert_eq!(
        written(&worker),
        [
            (7, Kind::Data, b"queued".to_vec()),
            (7, Kind::Close, Vec::new()),
        ]
    );
}

#[test]
fn pending_credit_saturates_cleanly_across_reads() {
    let route = Route::new(false);
    assert!(route.add_credit(u32::MAX - 2));
    assert!(!route.add_credit(10));
    assert_eq!(route.take_credit(), u32::MAX);
    assert_eq!(route.take_credit(), 0);
}
