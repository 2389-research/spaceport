use super::*;
use crate::{
    limits::{LIVENESS_TIMEOUT, PING_TIMEOUT},
    liveness::Request,
};

#[test]
fn a_liveness_probe_pings_at_once_and_fails_sooner_than_a_routine_ping() {
    let now = Instant::now();
    let mut health = Health::new(now);
    assert!(health.probe(now, LIVENESS_TIMEOUT));
    assert!(!health.tick(now + LIVENESS_TIMEOUT - POLL).unwrap());
    assert!(matches!(
        health.tick(now + LIVENESS_TIMEOUT),
        Err(Error::HealthTimeout)
    ));

    // A probe while a routine ping is outstanding only brings its deadline forward.
    let mut health = Health::new(now);
    assert!(health.tick(now + Duration::from_secs(5)).unwrap());
    let probed = now + Duration::from_secs(6);
    assert!(!health.probe(probed, LIVENESS_TIMEOUT));
    assert!(health.tick(probed + LIVENESS_TIMEOUT).is_err());

    // An answer clears it, and a later probe sends a new ping.
    let mut health = Health::new(now);
    assert!(health.probe(now, LIVENESS_TIMEOUT));
    health.received(now + POLL);
    assert!(!health.tick(now + LIVENESS_TIMEOUT).unwrap());
    assert!(health.probe(now + LIVENESS_TIMEOUT, LIVENESS_TIMEOUT));
}

#[test]
fn check_liveness_sends_a_ping_now_on_an_ssh_link_and_drops_a_silent_one() {
    let (client, mut server, worker) = test_client_mode(false, true);
    server
        .set_read_timeout(Some(Duration::from_secs(8)))
        .unwrap();
    receive(&mut server);
    let mut welcome: Value = serde_json::from_str(WELCOME).unwrap();
    welcome["methods"] = json!(["client_shell.surface.set"]);
    welcome["capabilities"] = json!([
        "surface_interest",
        "presentation_effects_fence",
        "health_check"
    ]);
    send(
        &mut server,
        ServerMessage::EndpointControl {
            kind: ENDPOINT_WELCOME_KIND.into(),
            data: welcome.to_string(),
        },
    );
    send(
        &mut server,
        ServerMessage::EndpointControl {
            kind: ENDPOINT_SNAPSHOT_KIND.into(),
            data: SNAPSHOT.into(),
        },
    );
    event(&client);
    event(&client);
    let asked = Instant::now();
    client.handle.check_liveness(Suspicion::Slept);
    assert!(
        matches!(receive(&mut server), ClientMessage::EndpointControl { kind, .. } if kind == "endpoint.health.ping.v1")
    );
    // Well before a quiet link's five seconds: the probe sent it.
    assert!(asked.elapsed() < Duration::from_secs(2));
    // Unanswered, the link fails on the probe's deadline, not the routine one.
    // Bounded the way every worker join is bounded: a worker that stops
    // signalling fails the test instead of hanging it.
    assert!(matches!(
        idle_wait::join_within(worker, Duration::from_secs(10)),
        Err(Error::HealthTimeout)
    ));
    let waited = asked.elapsed();
    assert!(
        waited >= LIVENESS_TIMEOUT && waited < PING_TIMEOUT,
        "{waited:?}"
    );
}

#[test]
fn the_strongest_suspicion_not_yet_sent_sets_the_deadline() {
    let pace = Pace::default();
    assert_eq!(Suspicion::Slept.timeout(pace), LIVENESS_TIMEOUT);
    assert_eq!(Suspicion::NetworkChanged.timeout(pace), PING_TIMEOUT);
    let request = Request::default();
    assert!(!request.pending());
    request.ask(Suspicion::Slept);
    request.ask(Suspicion::NetworkChanged);
    assert!(request.pending());
    // A network change reported after a sleep does not weaken the ask.
    assert_eq!(request.take(), Some(Suspicion::Slept));
    assert_eq!(request.take(), None);
    request.ask(Suspicion::NetworkChanged);
    assert_eq!(request.take(), Some(Suspicion::NetworkChanged));
}

/// After a network change a link may still be retransmitting after a short
/// stall: it answers later than a sleep's probe allows and stays up, while a
/// dead one is still found within a routine ping's ten seconds.
#[test]
fn a_network_change_probe_lets_a_stalled_link_answer_later_than_a_sleep_probe_allows() {
    let pace = Pace::default();
    let now = Instant::now();
    let mut health = Health::new(now);
    assert!(health.probe(now, Suspicion::NetworkChanged.timeout(pace)));
    assert!(
        !health
            .tick(now + LIVENESS_TIMEOUT + Duration::from_secs(1))
            .unwrap()
    );
    assert!(matches!(
        health.tick(now + PING_TIMEOUT),
        Err(Error::HealthTimeout)
    ));

    // A link across a sleep has usually died, and keeps the few seconds it had.
    let mut health = Health::new(now);
    assert!(health.probe(now, Suspicion::Slept.timeout(pace)));
    assert!(matches!(
        health.tick(now + LIVENESS_TIMEOUT),
        Err(Error::HealthTimeout)
    ));
}
