// ABOUTME: The two display lists: one identity composed at the expanded plate and at the folded tab.
// ABOUTME: Carries the label, host, tab, suffix and art A2 and A3 resolved, so a size change repaints.

//! One identity is one composition at each of the two sizes the corner shows
//! (PRD VS-02), so the tab is never the expanded plate shrunk. The expanded
//! list draws the project line above a monospaced host and ordinal with the
//! mark beside them; the folded tab puts two initials in front of a compact
//! host, its ordinal and the pane's code on one line, with the mark's
//! silhouette leading (PRD §26).
//!
//! Both lists read one [`Commit`] — the label ID-01 resolved, the suffix ID-02
//! allocated, the accepted slot and the owner — which A3 prepared. Nothing here
//! hashes, probes, allocates or compares labels, so a density change repaints
//! the same facts instead of resolving them a second time.
//!
//! Nothing here measures text either. [`measure`](super::measure) fits a list to
//! the room it has by measuring it, so a word that reads in one list is never
//! assumed to read in the other.

use spaceport_settings::Treatment;

use super::state::Commit;
use super::waybill;

/// The geometry the expanded plate draws at: 283 × 78, a 14 px inset, 13 px
/// corners and a 49 px mark (PRD §26).
const EXPANDED: Metrics = Metrics {
    corners: 13.,
    gap: 4.,
    height: 78.,
    inset: 14.,
    mark: 49.,
    mark_gap: 10.,
    narrowest: 283.,
    width: 283.,
    widest: 283.,
};

/// The geometry the folded tab draws at: 148 × 32, growing to 240 and
/// tightening to 112, with the 19 px silhouette in front of the initials (PRD
/// §26, LY-01). The 8 px corners are the app's control radius.
const TAB: Metrics = Metrics {
    corners: crate::config::corners::CONTROL,
    gap: 4.,
    height: 32.,
    inset: 6.,
    mark: 19.,
    mark_gap: 8.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// Which of the two sizes the corner draws (PRD VS-02, LY-01). The preference's
/// starting size is one of these two, and so is the size a fit settles on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Density {
    /// The expanded plate, with the project line, the host and the ordinal.
    Expanded,
    /// The folded tab, with the silhouette, the initials, the host and the code.
    Tab,
}

/// The geometry one density draws at, in logical pixels (PRD §26, LY-01).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Metrics {
    /// The plate's corner radius.
    pub(crate) corners: f32,
    /// The gap between two parts of one line.
    pub(crate) gap: f32,
    /// The plate's height.
    pub(crate) height: f32,
    /// The padding between the plate's edge and its contents.
    pub(crate) inset: f32,
    /// The mark's box: the whole mark in the expanded plate and the silhouette
    /// in the folded tab.
    pub(crate) mark: f32,
    /// The gap between the mark and the text it leads.
    pub(crate) mark_gap: f32,
    /// The narrowest plate is drawn.
    pub(crate) narrowest: f32,
    /// The plate's preferred width.
    pub(crate) width: f32,
    /// The widest a plate that grows with its text is drawn.
    pub(crate) widest: f32,
}

impl Density {
    /// The geometry this density draws Callsign at.
    pub(crate) fn metrics(self) -> Metrics {
        match self {
            Self::Expanded => EXPANDED,
            Self::Tab => TAB,
        }
    }
}

/// Which of the published treatments' drawings a badge paints (PRD §27): 02
/// Waybill, and Callsign for 01 or any treatment this build does not draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Style {
    /// Treatment 01, Callsign: the washed plate with a 24-sign mark.
    Callsign,
    /// Treatment 02, Waybill: the ticket with the die-cut glyph and barcode.
    Waybill,
}

impl Style {
    /// The style `treatment` draws: Waybill for 02, and Callsign for every
    /// other treatment (PRD EN-03).
    pub(crate) fn of(treatment: Treatment) -> Self {
        if treatment.id() == waybill::TREATMENT {
            Self::Waybill
        } else {
            Self::Callsign
        }
    }

    /// The geometry this style draws at `density`.
    pub(crate) fn metrics(self, density: Density) -> Metrics {
        match self {
            Self::Callsign => density.metrics(),
            Self::Waybill => match density {
                Density::Expanded => waybill::EXPANDED,
                Density::Tab => waybill::TAB,
            },
        }
    }

    /// The size the project line is shaped and drawn at, against the body's
    /// `text_size`: Waybill doubles it (PRD §27), Callsign draws it at the body
    /// size.
    pub(crate) fn project_size(self, text_size: f32) -> f32 {
        match self {
            Self::Callsign => text_size,
            Self::Waybill => text_size * waybill::PROJECT_SCALE,
        }
    }

    /// The width the stub takes from the plate's right edge: Waybill's
    /// perforation, and nothing for Callsign.
    pub(crate) fn stub(self) -> f32 {
        match self {
            Self::Callsign => 0.,
            Self::Waybill => waybill::STUB,
        }
    }
}

/// Which fact a part of a display list states, so a painter draws the word the
/// list meant rather than the word at a position (PRD VS-02). The project line
/// above the parts carries its own role so the measure step reads it in the
/// face the painter draws it in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// The unique pane code ID-02 allocated, which no elision drops.
    Code,
    /// The host the pane runs on.
    Host,
    /// Two initials of the project line, which only the folded tab draws and
    /// which are the first thing to go when the tab has no room.
    Initials,
    /// The number of the tab the sidebar shows, whose digits no elision clips.
    Ordinal,
    /// The project line above the parts, drawn in its own face; the display
    /// holds it whole in `Display::project` rather than as a [`Part`].
    Project,
}

/// One part of a display list: one fact, and the text that states it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Part {
    /// Which fact the text states.
    pub(crate) role: Role,
    /// The text, already cut to fit when the list was fitted.
    pub(crate) text: String,
}

impl Part {
    /// The text as the painter shapes it (AX-02): external values keep their
    /// own direction, so a host or ordinal never reorders the line it sits in.
    pub(crate) fn shaped(&self) -> String {
        match self.role {
            Role::Host | Role::Ordinal => isolate(&self.text),
            Role::Code | Role::Initials | Role::Project => self.text.clone(),
        }
    }
}

/// `text` wrapped in a first-strong isolate (AX-02), so a host or ordinal in a
/// mixed or right-to-left line keeps its own direction. An empty value stays
/// empty rather than becoming an invisible pair of controls.
pub(crate) fn isolate(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    format!("\u{2068}{text}\u{2069}")
}

/// One identity composed at one size: the facts it was composed from, and the
/// words it paints, in painting order (PRD VS-02).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Display {
    /// The identity every part belongs to, as A3 committed it.
    pub(crate) commit: Commit,
    /// Which size this list composes.
    pub(crate) density: Density,
    /// The parts of the line under the project line, in painting order: the
    /// host, its ordinal and the code; the folded tab puts its initials first.
    pub(crate) line: Vec<Part>,
    /// The project line the expanded plate draws, `None` in the folded tab,
    /// which keeps initials and never shrinks a whole title card into its tab.
    pub(crate) project: Option<String>,
    /// Waybill's stub text: the two-digit ordinal centred above the barcode,
    /// `None` in Callsign, in the folded tab, and where the label has no tab.
    pub(crate) stub: Option<Part>,
    /// Whether the interface reads right to left, so the mark leads from the
    /// right of the plate. The plate itself stays at the physical upper right
    /// in every locale (LY-01).
    pub(crate) rtl: bool,
}

impl Display {
    /// The list `density` composes for `commit`, before anything is measured.
    pub(crate) fn of(commit: &Commit, density: Density, rtl: bool) -> Self {
        let style = Style::of(commit.art.treatment);
        let mut line = Vec::new();
        let mut stub = None;
        let project = match density {
            Density::Expanded => Some(commit.label.headline.clone()),
            Density::Tab => {
                push(&mut line, Role::Initials, &commit.label.compact);
                None
            }
        };
        push(&mut line, Role::Host, &commit.label.host);
        if let Some(tab) = commit.label.tab {
            if style == Style::Waybill && density == Density::Expanded {
                stub = Some(Part {
                    role: Role::Ordinal,
                    text: format!("{tab:02}"),
                });
            } else {
                push(&mut line, Role::Ordinal, &format!("#{tab}"));
            }
        }
        if let Some(code) = &commit.suffix {
            push(&mut line, Role::Code, code);
        }
        Self {
            commit: commit.clone(),
            density,
            line,
            project,
            rtl,
            stub,
        }
    }
}

/// `text` as a part stating `role`, unless it says nothing at all.
fn push(line: &mut Vec<Part>, role: Role, text: &str) {
    if !text.is_empty() {
        line.push(Part {
            role,
            text: text.to_owned(),
        });
    }
}
