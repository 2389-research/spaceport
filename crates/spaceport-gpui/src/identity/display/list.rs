// ABOUTME: The display lists' own types: the role a part states and one identity composed at one size.
// ABOUTME: Composed from the commit's resolved facts only: no measuring, hashing or painting.

//! One identity's two lists, as [`Display::of`] composes them: the project line
//! the expanded plate draws, the parts under it in painting order, the initials
//! only the folded tab keeps and the bidi isolate AX-02 wraps an external value
//! in. The lists are named by [`Style`](super::Style) and fitted by
//! [`measure`](super::super::measure); nothing here measures, hashes or paints.

use super::*;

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
    /// `None` in Callsign and Orrery, in the folded tab, and where the label has
    /// no tab.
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
