// ABOUTME: Retries a Core start whose core was replaced while it ran.
// ABOUTME: Restarts this computer's stale core once, never resending a lost start.
//! A core whose executable was replaced while it ran, as a rebuild or an
//! in-place update does, refuses every new terminal until it restarts
//! ([`Error::stale_core`]). This computer's core is restarted once
//! ([`super::hub::repair`]) and the start tried again on the new one; programs
//! already running keep running. A start whose link was lost is never sent
//! again, since its program may have started before the answer was lost.

use super::{Error, spawning::Spawned};
use spaceport_backend::Spawn;
use spaceport_core_client::CoreBackend;
use std::sync::mpsc;

/// Starts `spawn` on `backend`, restarting this computer's stale core once.
/// Blocking: this is the start worker's body, never the UI thread.
pub(super) fn spawn_worker(
    mut backend: CoreBackend,
    spawn: Spawn,
    expected: Option<String>,
    send: mpsc::SyncSender<Spawned>,
) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("herdr-core-spawn".into())
        .spawn(move || {
            let seen = super::hub::restarts();
            let (result, replaced) = retry(
                &mut backend,
                |core| core.spawn(&spawn).map_err(Error::from),
                || replacement(expected.as_deref(), super::hub::repair(seen)?),
            );
            let _ = send.send(Spawned {
                replaced: replaced.then_some(backend),
                result,
            });
        })
        .map(drop)
}

/// Validate before handing a new provider to `retry`: after that point a
/// program would already have been started on the replacement.
pub(super) fn replacement(
    expected: Option<&str>,
    backend: CoreBackend,
) -> Result<CoreBackend, Error> {
    let actual = &backend.core().hello().core.id;
    if let Some(expected) = expected
        && expected != actual
    {
        return Err(Error::WrongCore {
            expected: expected.to_owned(),
            actual: actual.clone(),
        });
    }
    Ok(backend)
}

/// What [`spawn_worker`] decides, over any provider: `start` once, and when
/// the core is stale, ask `repair` for a link to the restarted core and
/// `start` again there. True when `provider` was replaced, as it is when the
/// start ran on a core another start had already restarted.
pub(super) fn retry<P, T>(
    provider: &mut P,
    start: impl Fn(&P) -> Result<T, Error>,
    repair: impl FnOnce() -> Result<P, Error>,
) -> (Result<T, Error>, bool) {
    let stale = |error: Error| match error.stale_core() {
        true => Error::StaleCore(Box::new(error)),
        false => error,
    };
    let error = match start(provider) {
        // A stale refusal came before the core ran anything, so trying again
        // cannot start a second program.
        Err(error) if error.stale_core() => error,
        started => return (started, false),
    };
    tracing::warn!(%error, "Restarting this computer's herdr-core, which cannot start terminals");
    match repair() {
        Ok(fresh) => {
            *provider = fresh;
            (start(provider).map_err(stale), true)
        }
        Err(failed) => (Err(Error::StaleCoreRestart(Box::new(failed))), false),
    }
}
