// ABOUTME: Exposes the shared Spaceport idle-age bands to the Swift Agents screen.
// ABOUTME: Classifies archived observations using the time they were last confirmed.
pub use spaceport_client::agent_idle::IdleAgeGroup;

#[uniffi::remote(Enum)]
enum IdleAgeGroup {
    Recent,
    OneToFiveHours,
    FiveHoursOrMore,
    Unplaced,
}

#[uniffi::export]
pub fn idle_age_group(
    first_observed_ms: Option<u64>,
    onset_observed: bool,
    confirmed_at_ms: u64,
) -> IdleAgeGroup {
    first_observed_ms.map_or(IdleAgeGroup::Unplaced, |first_observed_ms| {
        spaceport_client::agent_idle::IdleObservation {
            first_observed_ms,
            onset_observed,
        }
        .minimum_group(confirmed_at_ms)
    })
}

/// One observation of a pane already matched by session, boot, pane ID and name.
#[derive(Clone, uniffi::Record)]
pub struct IdleSample {
    pub identity: Option<String>,
    pub status: String,
    pub sequence: Option<u64>,
    pub first_ms: Option<u64>,
    pub witnessed: bool,
    pub confirmed_ms: u64,
}

#[uniffi::export]
pub fn use_saved_idle(saved: IdleSample, current: IdleSample) -> bool {
    // Only a daemon sequence can bridge a gap. A fresh transition always wins,
    // even if an older observation also witnessed the start of an idle spell.
    let Some(start) = saved.first_ms else {
        return false;
    };
    matches!(saved.status.as_str(), "idle" | "done")
        && matches!(current.status.as_str(), "idle" | "done")
        && saved.identity == current.identity
        && saved.sequence.is_some_and(|seq| seq > 0)
        && saved.sequence == current.sequence
        && start > 0
        && start <= saved.confirmed_ms
        && saved.confirmed_ms <= current.confirmed_ms
        && !current.witnessed
        && (saved.witnessed
            || current
                .first_ms
                .is_none_or(|first| first == 0 || start < first))
}
