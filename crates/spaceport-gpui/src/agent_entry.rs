// ABOUTME: Decides what an agent visit opens from the saved Briefing entry choice.
// ABOUTME: Keeps existing navigation for a default, damaged or Briefing-less build.
//! The desktop half of the entry choice decision D3 settled (#732): whether a
//! person choosing an agent lands in that agent's Briefing or in the navigation
//! this client has always used.
//!
//! One choice covers the whole installation and is stored with the rest of the
//! settings, so a restart reads it the way it reads every other value. It is
//! read at the visit and never kept: a new choice reaches the next selection and
//! moves nothing already open. No pane is focused, resized, closed or
//! reconnected, no input is written or replayed, and a draft stays with the
//! target it was typed for, because deciding answers a question about the next
//! visit rather than touching a view.
//!
//! # What a visit opens
//!
//! Only a person's selection asks the choice. An explicit Terminal shortcut and
//! a window restored at launch name their own destination: the shortcut passes
//! [`AgentVisit::Terminal`] and opens the live pane whatever the choice says,
//! and a restored window opens what it showed without visiting anything. Both
//! are the app's existing navigation, so neither is a visit the choice could
//! send anywhere else.
//!
//! A Briefing is a surface this window has to draw. This build draws the roster
//! (#752), so a Briefing choice opens that roster surface instead of the pane;
//! its detail is still #758. A build that draws none keeps the pane the visit
//! always opened, which is the fallback the rollout asks of a build without the
//! surface: a visit lands where it always did, and no control promises a place
//! that is not drawn. [`BRIEFING_DRAWN`] is that fact about this build and
//! [`opens_pane`] is the whole decision.
//!
//! A value this build cannot read refuses the whole settings file, so the
//! launch draws the defaults instead and the existing navigation shows; a value
//! a running window cannot read leaves the last good settings in place. Neither
//! case rewrites the file, because the build that stored a word this one does
//! not know must still read what it wrote.
//!
//! # What it never does
//!
//! Reading the choice approves nothing. It authorizes no answer, approval,
//! steering, search or new task, so every one of those actions stays its own
//! decision and no entry choice turns one on. Nothing here reads a clock, asks a
//! daemon, draws, focuses or attaches to a terminal, sends input or persists
//! anything.

use crate::config::Config;
use spaceport_settings::AgentVisit;

/// Whether this window draws an agent's Briefing.
///
/// The roster is drawn from #752 on, so a Briefing choice opens that surface
/// where a selection used to open its pane; the detail beside a chosen row is
/// still #758. A build that draws none keeps the pane the visit always opened.
pub(crate) const BRIEFING_DRAWN: bool = true;

/// Whether the visit `visit` opens the agent's own pane, and so its terminal.
///
/// A selection asks the saved entry choice; an explicit Terminal shortcut and a
/// restored window answer the pane without reading it. `briefing_drawn` is
/// whether this window can open the agent's Briefing at all — [`BRIEFING_DRAWN`]
/// is what this build answers — and a visit whose Briefing cannot be drawn
/// opens the pane rather than nothing.
pub(crate) fn opens_pane(config: &Config, visit: AgentVisit, briefing_drawn: bool) -> bool {
    !(briefing_drawn && config.agent_entry.opens_briefing(visit))
}

#[cfg(test)]
mod tests;
