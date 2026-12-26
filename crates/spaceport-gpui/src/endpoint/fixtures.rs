// ABOUTME: Installs link state for headless fixtures without dialing fixture targets.
// ABOUTME: Routes fixture writes through the crate's transition owner and the app's performers.
use super::*;

impl Endpoint {
    #[cfg(unix)]
    pub(crate) fn config_reload_pending_for_test(&self) -> bool {
        self.config_reload_pending
    }

    pub(crate) fn never_connect(&mut self) {
        self.host.never_connect_for_test();
    }

    /// Applies `snapshot` to this endpoint's inbox and polls it, as its event
    /// reader does, and answers the time the Briefing roster read it at.
    pub(crate) fn read_snapshot_for_test(
        &mut self,
        snapshot: spaceport_client::protocol::ClientShellSnapshot,
    ) -> Option<u64> {
        self.never_connect();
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

    /// The time the Briefing roster read its newest snapshot at.
    pub(crate) fn briefing_observed_at_for_test(&self) -> Option<u64> {
        self.briefing.held().map(|held| held.observed_at_ms())
    }

    pub(crate) fn set_retry_at_for_test(&mut self, at: Instant) {
        self.host.set_retry_at_for_test(at);
    }

    pub(crate) fn lose_connection_for_test(&mut self, reason: &str) {
        self.set_failure_for_test(Some(spaceport_endpoint::Failure::Transport {
            reason: Some(reason.into()),
            needs_user: false,
        }));
    }

    pub(crate) fn lose_herdr_for_test(&mut self, reason: &str) {
        self.set_failure_for_test(Some(spaceport_endpoint::Failure::Missing {
            reason: Some(reason.into()),
        }));
    }

    pub(crate) fn set_version_mismatch_for_test(&mut self, mismatch: Option<VersionMismatch>) {
        self.set_failure_for_test(
            mismatch.map(|mismatch| spaceport_endpoint::Failure::Version {
                mismatch,
                reason: None,
            }),
        );
    }

    fn set_failure_for_test(&mut self, why: Option<spaceport_endpoint::Failure>) {
        self.host
            .set_failure_for_test(self.connection.handle.is_some(), why);
    }

    #[cfg(unix)]
    pub(crate) fn attempts_for_test(&self) -> u32 {
        self.host.attempts_for_test()
    }

    #[cfg(unix)]
    pub(crate) fn set_attempts_for_test(&mut self, attempts: u32) {
        self.host.set_attempts_for_test(attempts);
    }

    pub(crate) fn detach_for_test(&mut self) {
        self.host.detach_for_test();
    }

    pub(crate) fn set_enabled_for_test(&mut self, enabled: bool) {
        self.host.set_enabled_for_test(enabled, self.transport());
    }

    #[cfg(unix)]
    pub(in crate::endpoint) fn online_since(&self) -> Option<Instant> {
        self.host.online_since()
    }

    #[cfg(unix)]
    pub(in crate::endpoint) fn clear_stability_for_test(&mut self) {
        self.host.clear_stability_for_test();
    }
}
