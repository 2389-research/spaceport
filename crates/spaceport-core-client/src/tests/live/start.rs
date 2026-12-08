//! `start`: the start command brings a real installed Core up in a private
//! home, and a binary that is not there fails as a start, not a connection.

use super::*;

/// How long a started Core has to listen. Only a stuck run reads this
/// deadline; a Core that comes up is joined as soon as it answers.
const START_TIMEOUT: Duration = Duration::from_secs(20);

#[test]
#[ignore = "needs HERDR_CORE_TEST_BINARY"]
fn a_start_brings_up_a_core_the_client_then_joins() {
    let binary = std::env::var_os("HERDR_CORE_TEST_BINARY").expect("HERDR_CORE_TEST_BINARY");
    let mut sandbox = Sandbox::empty(binary);
    let endpoint = Endpoint::resolve(|name| sandbox.var(name)).unwrap();
    assert!(
        matches!(Core::connect(&endpoint), Err(Error::Connect { .. })),
        "the private endpoint already answers before the start"
    );

    crate::start::start(
        Path::new(&sandbox.binary),
        |command| {
            command
                .env_clear()
                .envs(sandbox.vars.iter().map(|(name, value)| (name, value)));
        },
        START_TIMEOUT,
    )
    .unwrap();
    assert_eq!(sandbox.connect().hello().generation, 1);

    // `stop` asserts the private Core's own `server stop` exited successfully;
    // the start is what this test proves, so no wait on the endpoint follows.
    sandbox.stop().unwrap();
}

#[test]
fn a_start_at_a_binary_that_is_not_there_names_the_start() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join(crate::start::PROGRAM);
    let result = crate::start::start(&binary, |_| {}, Duration::from_secs(5));
    let Err(Error::Start { binary: at, source }) = result else {
        panic!("{result:?}");
    };
    assert_eq!(at, binary);
    assert_eq!(source.kind(), io::ErrorKind::NotFound);
}
