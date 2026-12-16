// ABOUTME: Repeats attach and subscription release cycles inside one connection.
// ABOUTME: Counts the records and frames each cycle holds, peaks at, and leaves.

use super::*;

/// The connection records a released stream must not leave behind, plus the
/// outbound frames not yet written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Held {
    closing: usize,
    pending: usize,
    queue: usize,
    released: usize,
    routes: usize,
}

impl Held {
    fn max(self, other: Self) -> Self {
        Self {
            closing: self.closing.max(other.closing),
            pending: self.pending.max(other.pending),
            queue: self.queue.max(other.queue),
            released: self.released.max(other.released),
            routes: self.routes.max(other.routes),
        }
    }
}

fn held(worker: &Worker<io::Cursor<Vec<u8>>>) -> Held {
    Held {
        closing: worker.closing.len(),
        pending: locked(&worker.shared.pending).len(),
        queue: worker.queue.len(),
        released: locked(&worker.shared.released).len(),
        routes: locked(&worker.shared.routes).len(),
    }
}

/// Folds the records held right now into the running peak.
fn sample(peak: &mut Held, worker: &Worker<io::Cursor<Vec<u8>>>) {
    *peak = peak.max(held(worker));
}

/// Every frame the worker wrote, as (channel, kind, payload).
fn written(worker: &Worker<io::Cursor<Vec<u8>>>) -> Vec<(u32, Kind, Vec<u8>)> {
    let mut decoder = Decoder::default();
    decoder.push(worker.stream.get_ref());
    std::iter::from_fn(|| decoder.next_frame().unwrap())
        .map(|frame| (frame.channel, frame.kind, frame.payload))
        .collect()
}

/// How many CLOSEs the worker wrote on each channel.
fn closes(worker: &Worker<io::Cursor<Vec<u8>>>) -> BTreeMap<u32, usize> {
    let mut counts = BTreeMap::new();
    for (channel, kind, _) in written(worker) {
        if kind == Kind::Close {
            *counts.entry(channel).or_default() += 1;
        }
    }
    counts
}

/// Opens one stream the way `Core::call` does: register the call, mark it
/// sent, claim the answer, then take the route the connection installed.
fn open_stream(
    worker: &Worker<io::Cursor<Vec<u8>>>,
    link: &Link,
    id: u64,
    method: Method,
    channel: u32,
    peak: &mut Held,
) -> Stream {
    let answer = worker.shared.register(id, method, false).unwrap();
    worker.shared.sent(id);
    sample(peak, worker);
    assert!(matches!(
        worker
            .shared
            .deliver(id, Ok(json!({"channel": channel})), Some(channel)),
        Delivery::Answered
    ));
    sample(peak, worker);
    let reply = worker
        .shared
        .finish(
            id,
            method,
            &answer,
            answer
                .try_recv()
                .map_err(|_| RecvTimeoutError::Disconnected),
        )
        .expect("a stream answer reaches its call");
    let (channel, route) = reply.route.expect("a stream answer opens a route");
    Stream {
        channel,
        link: link.clone(),
        route,
        shared: Arc::clone(&worker.shared),
    }
}

fn attachment(stream: Stream) -> Attachment {
    let terminal = serde_json::from_value(crate::tests::terminal("t9")).unwrap();
    Attachment::new(stream, terminal, false)
}

/// Ends the stream the way the view does: the claim drops, never the socket.
fn release(method: Method, stream: Stream) {
    match method {
        Method::TerminalAttach => drop(attachment(stream)),
        _ => drop(Subscription::new(stream, 0, Vec::new())),
    }
}

#[test]
fn attach_and_subscription_cycles_close_each_route_once_and_hold_nothing() {
    let (mut worker, link) = memory_worker(1);
    let baseline = held(&worker);
    assert_eq!(baseline, Held::default(), "a fresh worker holds no record");
    let mut peak = baseline;
    let mut routes = Vec::new();
    let mut expected = BTreeMap::new();

    for cycle in 0..8 {
        let channel = 2 + cycle;
        let method = if cycle % 2 == 0 {
            Method::TerminalAttach
        } else {
            Method::EventsSubscribe
        };
        let stream = open_stream(
            &worker,
            &link,
            u64::from(cycle) + 1,
            method,
            channel,
            &mut peak,
        );
        routes.push(Arc::downgrade(&stream.route));
        // A full queue: the CLOSE must wait behind the frame accepted here.
        assert!(link.send(channel, Kind::Data, b"queued").is_ok());
        assert!(matches!(
            link.send(channel, Kind::Data, b"full"),
            Err(Error::Busy)
        ));
        sample(&mut peak, &worker);
        release(method, stream);
        sample(&mut peak, &worker);

        assert!(worker.write_queued().unwrap());
        assert_eq!(
            written(&worker)[usize::try_from(2 * cycle).unwrap()..],
            [
                (channel, Kind::Data, b"queued".to_vec()),
                (channel, Kind::Close, Vec::new()),
            ],
            "cycle {cycle} closes once, after the frame its release outlived"
        );
        expected.insert(channel, 1);
        assert_eq!(held(&worker), baseline, "cycle {cycle} retained a record");
    }

    assert_eq!(closes(&worker), expected);
    assert!(
        routes.iter().all(|route| route.upgrade().is_none()),
        "a closed route stays retained"
    );
    // One live call and route, one queued frame, one release waiting to be
    // written; a CLOSE is due only inside a write turn.
    assert_eq!(
        peak,
        Held {
            closing: 0,
            pending: 1,
            queue: 1,
            released: 1,
            routes: 1,
        }
    );
}

#[test]
fn live_streams_leave_the_full_call_budget_and_close_in_batches() {
    let (mut worker, link) = memory_worker(MAX_IN_FLIGHT * 2);
    let baseline = held(&worker);
    let mut peak = baseline;
    let mut streams = Vec::new();
    let mut routes = Vec::new();
    let mut expected = BTreeMap::new();
    for channel in (1..).take(WRITE_BATCH + 1) {
        let stream = open_stream(
            &worker,
            &link,
            u64::from(channel),
            Method::EventsSubscribe,
            channel,
            &mut peak,
        );
        routes.push(Arc::downgrade(&stream.route));
        expected.insert(channel, 1);
        streams.push(stream);
    }
    let live = Held {
        routes: streams.len(),
        ..baseline
    };
    assert_eq!(peak, Held { pending: 1, ..live });
    assert_eq!(held(&worker), live);

    // Each stream's opening call has finished, so all call slots are free.
    let first = streams.len() as u64 + 1;
    let past_limit = first + MAX_IN_FLIGHT as u64;
    let mut waiting = Vec::new();
    for id in first..past_limit {
        let answer = worker
            .shared
            .register(id, Method::TerminalList, false)
            .unwrap();
        waiting.push((id, answer));
    }
    assert!(matches!(
        worker
            .shared
            .register(past_limit, Method::TerminalList, false),
        Err(Error::Busy)
    ));
    assert_eq!(
        held(&worker),
        Held {
            pending: MAX_IN_FLIGHT,
            ..live
        }
    );
    for (id, answer) in waiting {
        worker.shared.cancel_unsent(id);
        assert!(matches!(answer.try_recv(), Err(TryRecvError::Disconnected)));
    }
    assert_eq!(held(&worker), live);

    for stream in streams {
        release(Method::EventsSubscribe, stream);
    }
    assert_eq!(
        held(&worker),
        Held {
            released: live.routes,
            ..live
        }
    );
    assert!(worker.write_queued().unwrap());
    assert_eq!(
        held(&worker),
        Held {
            closing: 1,
            routes: 1,
            ..baseline
        }
    );
    assert!(worker.write_queued().unwrap());
    assert_eq!(closes(&worker), expected);
    assert!(routes.iter().all(|route| route.upgrade().is_none()));
    assert_eq!(held(&worker), baseline);
}

#[test]
fn a_loaded_queue_defers_two_closes_one_turn_and_writes_each_once() {
    let (mut worker, link) = memory_worker(WRITE_BATCH);
    let baseline = held(&worker);
    let mut peak = baseline;
    let mut routes = Vec::new();

    for (channel, id) in [(30, 1), (31, 2)] {
        let stream = open_stream(
            &worker,
            &link,
            id,
            Method::TerminalAttach,
            channel,
            &mut peak,
        );
        routes.push(Arc::downgrade(&stream.route));
        release(Method::TerminalAttach, stream);
    }
    for _ in 0..WRITE_BATCH {
        link.send(1, Kind::Data, b"queued").unwrap();
    }
    sample(&mut peak, &worker);

    // The first turn spends its whole batch on frames the releases outlived.
    assert!(worker.write_queued().unwrap());
    sample(&mut peak, &worker);
    assert_eq!(
        held(&worker),
        Held {
            closing: 2,
            pending: 0,
            queue: 0,
            released: 0,
            routes: 2,
        }
    );
    // The next turn writes both, and they are due together.
    assert!(worker.write_queued().unwrap());
    assert_eq!(held(&worker), baseline);

    let mut frames = vec![(1, Kind::Data, b"queued".to_vec()); WRITE_BATCH];
    frames.push((30, Kind::Close, Vec::new()));
    frames.push((31, Kind::Close, Vec::new()));
    assert_eq!(written(&worker), frames);
    assert_eq!(closes(&worker), BTreeMap::from([(30, 1), (31, 1)]));
    assert!(routes.iter().all(|route| route.upgrade().is_none()));
    assert_eq!(
        peak,
        Held {
            closing: 2,
            pending: 1,
            queue: WRITE_BATCH,
            released: 2,
            routes: 2,
        }
    );
}

#[test]
fn a_cycle_cut_by_loss_holds_nothing_and_closes_nothing() {
    let (mut worker, link) = memory_worker(2);
    let baseline = held(&worker);
    let mut peak = baseline;

    let stream = open_stream(&worker, &link, 1, Method::TerminalAttach, 9, &mut peak);
    release(Method::TerminalAttach, stream);
    assert!(worker.write_queued().unwrap());
    let settled = written(&worker);
    assert_eq!(settled, [(9, Kind::Close, Vec::new())]);

    // A route released before the worker sees it, and a call still waiting.
    let dropped = open_stream(&worker, &link, 2, Method::EventsSubscribe, 10, &mut peak);
    release(Method::EventsSubscribe, dropped);
    let waiting = worker.shared.register(3, Method::DocGet, false).unwrap();
    sample(&mut peak, &worker);
    worker.shared.lose();
    assert_eq!(held(&worker), baseline);
    assert!(worker.write_queued().unwrap());
    assert_eq!(written(&worker), settled, "loss must not close a channel");
    assert!(matches!(
        waiting.try_recv(),
        Err(TryRecvError::Disconnected)
    ));
    assert!(matches!(
        worker.shared.register(4, Method::DocGet, false),
        Err(Error::Lost)
    ));
    // One route awaiting its CLOSE and one waiting call, both cleared by loss.
    assert_eq!(
        peak,
        Held {
            closing: 0,
            pending: 1,
            queue: 0,
            released: 1,
            routes: 1,
        }
    );
}
