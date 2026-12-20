// ABOUTME: AX-01/AX-03 wording: the button's accessible name and the tooltip's safe facts.
// ABOUTME: Bounds every external field before shaping and isolates host and ordinal direction.

//! The badge's words, in one place. The accessible action name (AX-01) says
//! what activation does and then the safe name, host, tab, pane code and status
//! the reader can ask for; the tooltip (PRD §06) states the same facts once the
//! pointer rests. Both read one [`Facts`] value, so the two can never disagree.
//!
//! Every external field is bounded and stripped of controls and bidi overrides
//! before it is shaped (AX-03). The host and ordinal are then wrapped in a
//! first-strong isolate so a mixed or right-to-left line keeps their direction.
//! Nothing here names an endpoint URI, a credential, a working path or prompt
//! content: the label ID-01 resolved is the only name, and it already prefers
//! the configured alias and hashes any unnamed endpoint's ID.

use super::SpaceportWindow;
use crate::i18n::fl;
use crate::identity::measure::Placement;
use spaceport_client::text::safe_text;
use spaceport_sidebar::agents::PANE_CAPTION_LIMIT;

/// The bound on a status word, matching Herdr's own state-label cap.
const STATUS_LIMIT: usize = 80;

/// The bound on a host word: the caption cap less the `Host ` word and the
/// bidi isolate pair the tooltip line adds around it, so the finished line
/// stays within the same caption bound.
const HOST_LIMIT: usize = PANE_CAPTION_LIMIT - 8;

/// The bound on a pane code: seven base-32 characters carry every bit of a
/// digest, so nothing longer can be one.
const CODE_LIMIT: usize = 8;

/// The safe facts one badge states, shared by its accessible name and tooltip.
pub(super) struct Facts {
    /// The name a reader reads first (ID-01's headline).
    pub(super) name: String,
    /// Where the pane runs.
    pub(super) host: String,
    /// The tab number the sidebar shows, when it shows one.
    pub(super) tab: Option<usize>,
    /// The unique pane code ID-02 allocated, when the label needed one.
    pub(super) code: Option<String>,
    /// The agent's bounded status word, when the focused pane hosts an agent.
    pub(super) status: Option<String>,
}

impl Facts {
    /// The bounded facts of `placement`'s commit and `status`.
    pub(super) fn of(placement: &Placement, status: Option<&str>) -> Self {
        let commit = &placement.display.commit;
        Self {
            code: commit.suffix.as_deref().map(bound_code),
            host: bound(&commit.label.host, HOST_LIMIT),
            name: bound(&commit.label.headline, PANE_CAPTION_LIMIT),
            status: status.map(|word| bound(word, STATUS_LIMIT)),
            tab: commit.label.tab,
        }
    }
}

/// The full accessible name AX-01 asks for: the action, then the safe name,
/// host, tab, code and status. `expanded` states what the badge currently is,
/// so the action says what activating it will do.
pub(super) fn accessible_name(placement: &Placement, status: Option<&str>) -> String {
    let facts = Facts::of(placement, status);
    let expanded = placement.display.density == crate::identity::display::Density::Expanded;
    let mut parts = vec![if expanded {
        fl!("identity-accessible-minimize")
    } else {
        fl!("identity-accessible-expand")
    }];
    if !facts.name.is_empty() {
        parts.push(facts.name.clone());
    }
    if !facts.host.is_empty() {
        parts.push(fl!("identity-accessible-host", host = facts.host.as_str()));
    }
    if let Some(tab) = facts.tab {
        parts.push(fl!("identity-accessible-tab", tab = tab));
    }
    if let Some(code) = &facts.code {
        parts.push(fl!("identity-accessible-code", code = code.as_str()));
    }
    if let Some(status) = &facts.status {
        parts.push(status.clone());
    }
    let joined = parts.join(&fl!("sidebar-spoken-separator"));
    fl!("identity-accessible-sentence", parts = joined)
}

/// The one tooltip's lines, in order: the name, host, tab, code, status and the
/// action a click takes. A fact the identity does not have is left out, never
/// invented.
pub(super) fn tooltip_lines(placement: &Placement, status: Option<&str>) -> Vec<String> {
    let facts = Facts::of(placement, status);
    let mut lines = vec![facts.name.clone()];
    lines.push(fl!("identity-tooltip-host", host = facts.host.as_str()));
    if let Some(tab) = facts.tab {
        lines.push(fl!("identity-tooltip-tab", tab = tab));
    }
    if let Some(code) = &facts.code {
        lines.push(fl!("identity-tooltip-code", code = code.as_str()));
    }
    if let Some(status) = &facts.status {
        lines.push(fl!("identity-tooltip-status", status = status.as_str()));
    }
    lines.push(fl!("identity-tooltip-action"));
    lines
}

/// The focused pane's agent's status word, as the sidebar words it: the
/// daemon's own bounded label where it names one, the app's word otherwise.
pub(super) fn focused_status(window: &SpaceportWindow) -> Option<String> {
    let snapshot = window.live.snapshot.as_ref()?;
    let focused = snapshot.focused_pane_id.as_deref()?;
    let agent = snapshot
        .agents
        .iter()
        .find(|agent| agent.pane_id == focused)?;
    let fallback = crate::sidebar::status_text(agent.agent_status);
    Some(crate::sidebar::state_label(agent, &fallback).into_owned())
}

/// `text` as one bounded safe line: controls, bidi overrides and runs of
/// whitespace never reach the shaped label.
fn bound(text: &str, limit: usize) -> String {
    let safe = safe_text(text, limit);
    safe.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The pane code, bounded and safe.
fn bound_code(code: &str) -> String {
    bound(code, CODE_LIMIT)
}
