// ABOUTME: Walk every device a read can name: the saved catalog and what this run registered.
// ABOUTME: Give `rex list` and `rex doctor` one state and one ability set per device.
use super::{
    Health, Monitor,
    doctor::{self, Proof},
    hosts::Host,
};
use crate::menu::devices::RexDevices;
use gpui::App;
use spaceport_control_protocol::protocol::rex::{Ability, State};

/// Every device this run can report: each saved record in catalog order, then
/// each registered device the catalog does not hold, by target. A device
/// appears once, so no two reads disagree about what it is.
pub(crate) fn walk(cx: &App) -> Vec<Candidate<'_>> {
    let monitors = Monitor::all(cx);
    let mut candidates: Vec<Candidate> = RexDevices::saved(cx)
        .iter()
        .map(|saved| {
            let monitor = monitors
                .iter()
                .copied()
                .find(|m| m.device.as_deref() == Some(saved.target.as_str()));
            Candidate::new(monitor, Some(saved), &saved.target, cx)
        })
        .collect();
    let mut unsaved: Vec<&Monitor> = monitors
        .into_iter()
        .filter(|m| {
            candidates
                .iter()
                .all(|candidate| m.device.as_deref() != Some(candidate.target.as_str()))
        })
        .collect();
    unsaved.sort_by_key(|m| m.device.as_deref().map(str::to_owned));
    for monitor in unsaved {
        let target = monitor.device.as_deref().unwrap_or_default().to_owned();
        candidates.push(Candidate::new(Some(monitor), None, &target, cx));
    }
    candidates
}

/// One device a read can name, with what its channels prove now and every
/// action it offers. Both are computed once, while the run is walked.
pub(crate) struct Candidate<'a> {
    pub(crate) monitor: Option<&'a Monitor>,
    pub(crate) saved: Option<&'a Host>,
    pub(crate) target: String,
    pub(crate) proof: Proof,
    pub(crate) abilities: Vec<Ability>,
}

impl<'a> Candidate<'a> {
    fn new(monitor: Option<&'a Monitor>, saved: Option<&'a Host>, target: &str, cx: &App) -> Self {
        let proof = doctor::proof(monitor, cx);
        Self {
            abilities: doctor::abilities(proof),
            monitor,
            proof,
            saved,
            target: target.to_owned(),
        }
    }

    /// The same connection state `rex doctor` reports, with a device this run
    /// never opened reported as disconnected rather than absent.
    pub(crate) fn state(&self) -> State {
        self.monitor.map_or(State::Disconnected, |monitor| {
            doctor::state_of(monitor.session.health())
        })
    }

    /// A device the doctor names by `d1`, `d2`, … in the order it lists them:
    /// a saved label, or the address only to find what was saved.
    pub(crate) fn matches(&self, name: &str, index: usize) -> bool {
        id_of(index) == name
            || self
                .saved
                .is_some_and(|saved| saved.label.eq_ignore_ascii_case(name) || saved.target == name)
    }

    /// Only a device that is not connected now, and has an address a probe
    /// may open, is worth reading again.
    pub(crate) fn probeable(&self) -> bool {
        self.monitor.is_none_or(|monitor| {
            matches!(
                monitor.session.health(),
                Health::Stale | Health::Denied | Health::Error
            )
        }) && !self.target.is_empty()
    }

    /// The saved label, unless it is the address itself or reads like one: a
    /// pasted report then names no path, host or user.
    pub(crate) fn safe_label(&self) -> Option<String> {
        let label = self.saved?.label.trim();
        let private = label == self.target || label.contains(['/', '\\', '@', ':', '~']);
        (!label.is_empty() && !private).then(|| label.to_owned())
    }
}

/// The run-local name the doctor gives the device at `index`.
pub(crate) fn id_of(index: usize) -> String {
    format!("d{}", index + 1)
}
