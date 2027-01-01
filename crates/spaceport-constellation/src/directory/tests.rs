//! Shutting a directory down and listener hardening: dropping one closes its
//! endpoint while the runtime is still alive, stalled clients time out and
//! release their handler slot, and connections past the concurrency cap are
//! refused immediately. All endpoints bind loopback only.
use super::*;
use spaceport_control_protocol::presence::{Counts, Presence, SigningKey, Tier};

const NOW: u64 = 1_700_000_000;

fn failed(what: &str, error: impl std::fmt::Display) -> ! {
    panic!("{what}: {error}")
}

fn sample_record() -> PresenceRecord {
    let key = SigningKey::generate().unwrap_or_else(|error| failed("key generated", error));
    let presence = Presence {
        instance: key.instance(),
        tier: Tier::Presence,
        counts: Counts {
            working: 1,
            sessions: 1,
            ..Counts::default()
        },
        issued_at: NOW,
        expires_at: NOW + 90,
        sequence: 1,
    };
    PresenceRecord::sign(presence, &key).unwrap_or_else(|error| failed("record signed", error))
}

#[test]
fn dropping_a_directory_closes_its_endpoint() {
    let directory = PeerDirectory::bind(Options {
        bind: Bind::Loopback,
        peers: Vec::new(),
        relay_mode: RelayMode::Disabled,
    })
    .unwrap_or_else(|error| panic!("an endpoint bound on loopback: {error}"));
    // An `Endpoint` clone shares the endpoint's inner state, so it can be
    // asked whether the close ran after the directory is gone.
    let endpoint = directory.endpoint.clone();
    assert!(!endpoint.is_closed());
    drop(directory);
    assert!(endpoint.is_closed());
}

fn test_runtime() -> Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap_or_else(|error| failed("runtime started", error))
}

async fn wait_for_slots(slots: &PeerSlots, peer: EndpointId, expected: usize) {
    let waited = timeout(Duration::from_secs(5), slots.wait_for_count(peer, expected)).await;
    assert!(
        waited.is_ok(),
        "timed out waiting for peer {peer} active slot count to reach {expected}"
    );
}

#[test]
fn per_peer_cap_refuses_excess_without_blocking_other_peers() {
    let runtime = test_runtime();
    runtime.block_on(async {
        let server = bind_endpoint(Bind::Loopback, RelayMode::Disabled)
            .await
            .unwrap_or_else(|error| failed("server bound", error));
        let records = Arc::new(Mutex::new(BTreeMap::new()));
        let record = sample_record();
        lock_records(&records).insert(record.presence().instance, record);

        let limits = ListenerLimits {
            max_concurrent: MAX_CONCURRENT_PEERS,
            max_per_peer: MAX_CONCURRENT_PER_PEER,
            handshake_timeout: HANDSHAKE_TIMEOUT,
            answer_timeout: Duration::from_secs(10),
        };
        let slots = PeerSlots::new(limits.max_per_peer);
        let server_task = tokio::spawn(answer_peers_with(
            server.clone(),
            Arc::clone(&records),
            limits,
            Arc::clone(&slots),
        ));
        let addr = server.addr();

        let client_a = bind_endpoint(Bind::Loopback, RelayMode::Disabled)
            .await
            .unwrap_or_else(|error| failed("client A bound", error));
        let client_b = bind_endpoint(Bind::Loopback, RelayMode::Disabled)
            .await
            .unwrap_or_else(|error| failed("client B bound", error));

        // Client A fills its entire per-peer quota with silent/stalled
        // connections that complete the handshake and never send a request.
        let mut stalled = Vec::with_capacity(MAX_CONCURRENT_PER_PEER);
        for index in 0..MAX_CONCURRENT_PER_PEER {
            let conn = client_a
                .connect(addr.clone(), wire::ALPN)
                .await
                .unwrap_or_else(|error| failed(&format!("stalled connect {index}"), error));
            stalled.push(conn);
        }
        wait_for_slots(&slots, client_a.id(), MAX_CONCURRENT_PER_PEER).await;

        // An excess poll from client A gets an immediate close error, never a
        // client timeout, and must not leak a global permit or peer slot.
        let excess = timeout(Duration::from_secs(5), fetch(&client_a, &addr)).await;
        assert!(
            matches!(excess, Ok(Err(ref error)) if !matches!(error, Error::Timeout { .. })),
            "excess connection past MAX_CONCURRENT_PER_PEER must fail immediately: {excess:?}"
        );

        // While client A is still holding all of its per-peer slots open, a
        // distinct peer (client B) polls cleanly and reads the published record.
        let raw = timeout(Duration::from_secs(5), fetch(&client_b, &addr))
            .await
            .unwrap_or_else(|_| failed("client B poll", "timed out"))
            .unwrap_or_else(|error| failed("client B poll", error));
        let parsed = wire::read_answer(&raw);
        assert_eq!(parsed.unreadable, 0);
        assert_eq!(parsed.records, vec![record]);

        // Releasing client A's stalled connections drops its RAII guards,
        // removes its map entry, and allows client A to poll again.
        for conn in stalled {
            conn.close(0u32.into(), b"done");
        }
        wait_for_slots(&slots, client_a.id(), 0).await;
        wait_for_slots(&slots, client_b.id(), 0).await;
        assert!(slots.is_empty());

        let recovered = timeout(Duration::from_secs(5), fetch(&client_a, &addr))
            .await
            .unwrap_or_else(|_| failed("client A recovery poll", "timed out"))
            .unwrap_or_else(|error| failed("client A recovery poll", error));
        let parsed = wire::read_answer(&recovered);
        assert_eq!(parsed.unreadable, 0);
        assert_eq!(parsed.records, vec![record]);

        client_a.close().await;
        client_b.close().await;
        server.close().await;
        let _ = server_task.await;
    });
}

#[test]
fn global_cap_refuses_excess_immediately_and_recovers_when_released() {
    let runtime = test_runtime();
    runtime.block_on(async {
        let server = bind_endpoint(Bind::Loopback, RelayMode::Disabled)
            .await
            .unwrap_or_else(|error| failed("server bound", error));
        let records = Arc::new(Mutex::new(BTreeMap::new()));
        let record = sample_record();
        lock_records(&records).insert(record.presence().instance, record);

        let limits = ListenerLimits {
            max_concurrent: 2,
            max_per_peer: 2,
            handshake_timeout: HANDSHAKE_TIMEOUT,
            answer_timeout: Duration::from_secs(10),
        };
        let slots = PeerSlots::new(limits.max_per_peer);
        let server_task = tokio::spawn(answer_peers_with(
            server.clone(),
            Arc::clone(&records),
            limits,
            Arc::clone(&slots),
        ));
        let addr = server.addr();

        let client_a = bind_endpoint(Bind::Loopback, RelayMode::Disabled)
            .await
            .unwrap_or_else(|error| failed("client A bound", error));
        let client_b = bind_endpoint(Bind::Loopback, RelayMode::Disabled)
            .await
            .unwrap_or_else(|error| failed("client B bound", error));

        let stalled_one = client_a
            .connect(addr.clone(), wire::ALPN)
            .await
            .unwrap_or_else(|error| failed("first stalled connect", error));
        let stalled_two = client_a
            .connect(addr.clone(), wire::ALPN)
            .await
            .unwrap_or_else(|error| failed("second stalled connect", error));
        wait_for_slots(&slots, client_a.id(), 2).await;

        // Every global permit is occupied, so a third connection is refused
        // immediately at `incoming.refuse()` without waiting for a timeout.
        let excess = timeout(
            Duration::from_secs(5),
            client_b.connect(addr.clone(), wire::ALPN),
        )
        .await;
        assert!(
            matches!(excess, Ok(Err(_))),
            "excess connection past max_concurrent must be refused immediately: {excess:?}"
        );

        stalled_one.close(0u32.into(), b"done");
        stalled_two.close(0u32.into(), b"done");
        wait_for_slots(&slots, client_a.id(), 0).await;
        assert!(slots.is_empty());

        let raw = timeout(Duration::from_secs(5), fetch(&client_b, &addr))
            .await
            .unwrap_or_else(|_| failed("poll after release", "timed out"))
            .unwrap_or_else(|error| failed("poll after release", error));
        let parsed = wire::read_answer(&raw);
        assert_eq!(parsed.unreadable, 0);
        assert_eq!(parsed.records, vec![record]);

        client_a.close().await;
        client_b.close().await;
        server.close().await;
        let _ = server_task.await;
    });
}

#[test]
fn stalled_peers_time_out_and_free_their_slots() {
    let runtime = test_runtime();
    runtime.block_on(async {
        let server = bind_endpoint(Bind::Loopback, RelayMode::Disabled)
            .await
            .unwrap_or_else(|error| failed("server bound", error));
        let records = Arc::new(Mutex::new(BTreeMap::new()));
        let record = sample_record();
        lock_records(&records).insert(record.presence().instance, record);

        let limits = ListenerLimits {
            max_concurrent: 2,
            max_per_peer: 2,
            handshake_timeout: HANDSHAKE_TIMEOUT,
            answer_timeout: Duration::from_millis(200),
        };
        let slots = PeerSlots::new(limits.max_per_peer);
        let server_task = tokio::spawn(answer_peers_with(
            server.clone(),
            Arc::clone(&records),
            limits,
            Arc::clone(&slots),
        ));
        let addr = server.addr();

        let client = bind_endpoint(Bind::Loopback, RelayMode::Disabled)
            .await
            .unwrap_or_else(|error| failed("client bound", error));

        let stalled_one = client
            .connect(addr.clone(), wire::ALPN)
            .await
            .unwrap_or_else(|error| failed("first stalled connect", error));
        let stalled_two = client
            .connect(addr.clone(), wire::ALPN)
            .await
            .unwrap_or_else(|error| failed("second stalled connect", error));
        wait_for_slots(&slots, client.id(), 2).await;

        // Both stalled connections are closed by `answer_timeout` and release
        // their global permits and per-peer slot entries.
        let closed_one = timeout(Duration::from_secs(5), stalled_one.closed()).await;
        let closed_two = timeout(Duration::from_secs(5), stalled_two.closed()).await;
        assert!(
            closed_one.is_ok() && closed_two.is_ok(),
            "stalled connections must be closed by answer_timeout"
        );
        wait_for_slots(&slots, client.id(), 0).await;
        assert!(slots.is_empty());

        let raw = timeout(Duration::from_secs(5), fetch(&client, &addr))
            .await
            .unwrap_or_else(|_| failed("poll after timeout recovery", "timed out"))
            .unwrap_or_else(|error| failed("poll after timeout recovery", error));
        let parsed = wire::read_answer(&raw);
        assert_eq!(parsed.unreadable, 0);
        assert_eq!(parsed.records, vec![record]);

        client.close().await;
        server.close().await;
        let _ = server_task.await;
    });
}
