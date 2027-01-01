// ABOUTME: Exercises ServicePreview shutdown when the SSH runtime exits first.
// ABOUTME: Guards against ServicePreview::stop wedging after runtime abort.
use super::*;
use crate::ssh::{service_preview::ServicePreview, transport::ConnectedSsh};
use std::time::Instant;

#[test]
fn stop_returns_promptly_after_runtime_shuts_down() -> Result<(), Box<dyn std::error::Error>> {
    let server = peer::Server::start();
    let rt = runtime()?;
    let transport = ConnectedSsh::default();
    let session = rt.block_on(async {
        let session =
            Arc::new(transport::authenticate(&server.host(), server.password(), None).await?);
        transport.connect(&session);
        Ok::<_, SshError>(session)
    })?;

    let preview = ServicePreview::default();
    let local_port = preview.start(&transport, 8080)?;
    assert_ne!(local_port, 0);

    // Abort the preview task the same way open_bridge does when the SSH pump exits.
    rt.shutdown_background();
    drop(session);

    let started = Instant::now();
    preview.stop()?;
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "stop waited {:?} instead of waking on task drop",
        started.elapsed()
    );
    // Calling stop again after cleanup remains a fast no-op.
    preview.stop()?;
    Ok(())
}
