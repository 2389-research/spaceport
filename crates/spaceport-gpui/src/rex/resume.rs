// ABOUTME: Word which programs Rex expects to resume, from the one report rex doctor reads.
// ABOUTME: Name the selected workspace's terminals for a read that joins nothing.
use super::{Health, Monitor};
use crate::i18n::fl;
use spaceport_backend::resume::{Gap, Reason, Resume};
use std::sync::Arc;

/// The workspace a resume read covers: its ID and label, and each terminal
/// with the label the roster gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Target {
    pub(crate) session_id: Arc<str>,
    pub(crate) label: String,
    pub(crate) terminals: Vec<Terminal>,
}

/// One terminal of that workspace, as the read names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Terminal {
    pub(crate) block_id: Arc<str>,
    pub(crate) label: String,
}

impl Target {
    /// Whether `report` answers this target: the same workspace, and the same
    /// terminals in the same order with the same labels. A report that does not
    /// is read again; one that does is kept until Rex names a change, so no
    /// timer asks Rex for a record nothing changed.
    pub(crate) fn answered_by(&self, report: &spaceport_backend::resume::Report) -> bool {
        report.session_id == self.session_id.as_ref()
            && report.terminals.len() == self.terminals.len()
            && self
                .terminals
                .iter()
                .zip(&report.terminals)
                .all(|(terminal, answered)| {
                    answered.block_id == terminal.block_id.as_ref()
                        && answered.label.as_deref() == Some(terminal.label.as_str())
                })
    }
}

impl Monitor {
    /// The workspace the app selected for this device, as a resume read names
    /// it: the one `shown` reports, with every terminal its tabs hold. Nothing
    /// is asked of a device no window draws.
    pub(crate) fn resume_target(&self) -> Option<Target> {
        if self.session.health() != Health::Live || !self.drawn_by_any() {
            return None;
        }
        // A page open on a workspace of this device answers from that
        // workspace, even when another window of the device drew last.
        let drawn = self
            .resume_page
            .as_deref()
            .and_then(|session| {
                self.drawn_windows()
                    .find(|drawn| drawn.space.id.as_ref() == session)
            })
            .or_else(|| self.shown())?;
        let rows = &self.observation.as_ref()?.rows;
        let terminals = drawn
            .space
            .tabs
            .iter()
            .flat_map(|tab| &tab.panes)
            // A block that reports no state is no terminal, so it holds no
            // program Rex could resume.
            .filter_map(|pane| {
                let row = rows.iter().find(|row| row.key == pane.key)?;
                row.state?;
                Some(Terminal {
                    block_id: pane.key.1.clone(),
                    label: row.label.clone(),
                })
            })
            .collect();
        Some(Target {
            session_id: drawn.space.id.clone(),
            label: drawn.space.label.clone(),
            terminals,
        })
    }
}

/// One terminal's state, as its row and the sentence above it name it.
pub(crate) fn state(resume: &Resume) -> String {
    match resume {
        Resume::Expected { .. } => fl!("resume-state-expected"),
        Resume::Shell { .. } => fl!("resume-state-shell"),
        Resume::Unknown { .. } => fl!("resume-state-unknown"),
    }
}

/// The sentences under one terminal's state: what it means, why Rex would not
/// restore it or why there is no answer, and the line that keeps "expected"
/// from reading as a promise.
pub(crate) fn lines(resume: &Resume) -> Vec<String> {
    match resume {
        Resume::Expected { program } => vec![
            fl!("resume-expected-body", program = program.clone()),
            fl!("resume-expected-note"),
        ],
        Resume::Shell { reason, .. } => vec![
            fl!("resume-shell-body"),
            fl!("resume-shell-reason", reason = reason_word(*reason)),
            fl!("resume-shell-note"),
        ],
        Resume::Unknown { gap } => vec![gap_word(*gap), fl!("resume-unknown-note")],
    }
}

/// Why Rex would not restore a saved record, in plain words.
fn reason_word(reason: Reason) -> String {
    match reason {
        Reason::Untrusted => fl!("resume-reason-untrusted"),
        Reason::NotChosen => fl!("resume-reason-not-chosen"),
        Reason::RuleGone => fl!("resume-reason-rule-gone"),
        Reason::Changed => fl!("resume-reason-changed"),
        Reason::Unknown => fl!("resume-reason-unknown"),
    }
}

/// Why Spaceport has no state for a terminal, in plain words.
fn gap_word(gap: Gap) -> String {
    match gap {
        Gap::NoRecord => fl!("resume-why-no-record"),
        Gap::ReadFailed => fl!("resume-why-read-failed"),
        Gap::NoMethod => fl!("resume-why-no-method"),
    }
}

#[cfg(test)]
mod tests;
