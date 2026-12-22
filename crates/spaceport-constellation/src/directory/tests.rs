//! Shutting a directory down: dropping one closes its endpoint while the
//! runtime is still alive, so iroh does not log an ungraceful drop. The
//! endpoint binds loopback only, like the integration tests.
use super::*;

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
