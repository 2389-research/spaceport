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

#[test]
fn stalled_peers_fill_the_cap_refuse_excess_and_time_out_to_free_slots() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap_or_else(|error| failed("runtime started", error));

    runtime.block_on(async {
        let server = bind_endpoint(Bind::Loopback, RelayMode::Disabled)
            .await
            .unwrap_or_else(|error| failed("server bound", error));
        let records = Arc::new(Mutex::new(BTreeMap::new()));
        let record = sample_record();
        lock_records(&records).insert(record.presence().instance, record);

        let answer_timeout = Duration::from_millis(200);
        let server_task = tokio::spawn(answer_peers_with(
            server.clone(),
            Arc::clone(&records),
            2,
            answer_timeout,
        ));
        let addr = server.addr();

        let client = bind_endpoint(Bind::Loopback, RelayMode::Disabled)
            .await
            .unwrap_or_else(|error| failed("client bound", error));

        // Occupy both concurrent handler slots with stalled connections that
        // complete the handshake and never open a request stream.
        let stalled_one = client
            .connect(addr.clone(), wire::ALPN)
            .await
            .unwrap_or_else(|error| failed("first stalled connect", error));
        let stalled_two = client
            .connect(addr.clone(), wire::ALPN)
            .await
            .unwrap_or_else(|error| failed("second stalled connect", error));

        // A third concurrent connection exceeds the cap of 2 and is refused.
        let excess = timeout(
            Duration::from_millis(150),
            client.connect(addr.clone(), wire::ALPN),
        )
        .await;
        assert!(
            matches!(excess, Ok(Err(_)) | Err(_)),
            "excess connection past MAX_CONCURRENT_PEERS must be refused: {excess:?}"
        );

        // Wait for the server's per-connection deadline to drop both stalled
        // connections and release their semaphore permits.
        let closed_one = timeout(Duration::from_secs(2), stalled_one.closed()).await;
        let closed_two = timeout(Duration::from_secs(2), stalled_two.closed()).await;
        assert!(
            closed_one.is_ok() && closed_two.is_ok(),
            "stalled connections must be closed by ANSWER_TIMEOUT"
        );

        // Once permits are released, a normal poll succeeds immediately.
        let raw = fetch(&client, &addr)
            .await
            .unwrap_or_else(|error| failed("poll after timeout recovery", error));
        let parsed = wire::read_answer(&raw);
        assert_eq!(parsed.unreadable, 0);
        assert_eq!(parsed.records, vec![record]);

        client.close().await;
        server.close().await;
        let _ = server_task.await;
    });
}
