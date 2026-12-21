// ABOUTME: Installs a synthetic Briefing reading for a native capture fixture.
// ABOUTME: Applies the snapshot as the event reader does, then polls it.
use super::*;

impl Endpoint {
    /// Applies `snapshot` to this endpoint's inbox and polls it, as its event
    /// reader does, and answers the time the Briefing roster read it at.
    #[cfg(all(feature = "integration-test", target_os = "macos"))]
    pub(crate) fn install_snapshot_for_capture(
        &mut self,
        snapshot: spaceport_client::protocol::ClientShellSnapshot,
    ) -> Option<u64> {
        if let Ok(mut state) = self.connection.inbox.lock() {
            state.apply(
                spaceport_client::ClientEvent::Snapshot(Arc::new(snapshot)),
                crate::state::describe,
                crate::state::localize,
            );
        }
        self.poll(Instant::now());
        self.briefing.held().map(|held| held.observed_at_ms())
    }
}
