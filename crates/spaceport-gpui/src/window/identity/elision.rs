// ABOUTME: AX-02's collision recheck after elision: visible labels stay apart at the fitted room.
// ABOUTME: Reads the window's entries and held codes; never allocates a slot or rewrites a preference.

//! ID-02 resolves collisions on the labels a reader would see whole. Elision
//! can make two whole labels that differed only in the trimmed middle read
//! alike, so after the ladder fits a label the window checks the visible text
//! against every other reachable pane's visible text at the same room. When
//! they read alike, the pane's stable key gives it a code, extended until the
//! visible texts differ, and the window fits the label again with that code.
//! The code is held for the pane's lifetime like any other suffix.

use gpui::Window;
use spaceport_client::protocol::{PaneSurfaceFrame, PaneSurfacePane};

use super::SpaceportWindow;
use crate::identity::{
    collision,
    display::{Density, Role},
    hash,
    measure::{self, Inputs, Placement, Rect},
    state::{Art, Commit, Corner},
};

impl SpaceportWindow {
    /// The placement after checking AX-02's post-elision collisions: when the
    /// fitted visible label reads like another reachable pane's, gives this
    /// pane a stable code and refits, or `None` when no collision needs one.
    pub(super) fn identity_recheck_elision(
        &mut self,
        surface: &PaneSurfaceFrame,
        pane: &PaneSurfacePane,
        commit: &Commit,
        placement: &Placement,
        corner: Corner,
        window: &Window,
    ) -> Option<(Commit, Placement)> {
        if !elided(commit, placement) {
            return None;
        }
        let metrics = self.metrics();
        let inner = pane.inner_rect;
        let composition = |text: &str| super::composition_width(window, &self.config, text);
        let obstacles = self.identity_obstacles(surface, pane, corner, metrics, &composition);
        let usable = Rect::new(
            f32::from(inner.x) * metrics.width,
            f32::from(inner.y) * metrics.height,
            f32::from(inner.width) * metrics.width,
            f32::from(inner.height) * metrics.height,
        );
        let density = placement.display.density;
        let rtl = crate::direction::is_rtl();
        let others = self.visible_labels(pane, commit, density, usable, &obstacles, rtl, window);
        let shown = measure::visible_text(placement);
        if !others.iter().any(|other| other == &shown) {
            return None;
        }
        let digest = hash::owner_hash(&commit.owner.scope, &commit.owner.id);
        // An owner that already carries a derived code extends it from its own
        // length: two alike-label groups can hold the same short code, and
        // elision can then make the differently named panes read alike with
        // it. A reserved local code is not derived, so the search starts over
        // at the shortest derived code.
        let from = match commit.suffix.as_deref() {
            Some(held)
                if held
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) =>
            {
                held.chars()
                    .count()
                    .clamp(collision::SHORTEST, collision::LONGEST)
            }
            _ => collision::SHORTEST,
        };
        for length in from..=collision::LONGEST {
            let code = collision::code(digest, length);
            if commit.suffix.as_deref() == Some(code.as_str()) {
                continue;
            }
            let mut candidate = commit.clone();
            candidate.suffix = Some(code.clone());
            let Some(placed) =
                self.fit_candidate(&candidate, density, usable, &obstacles, rtl, window)
            else {
                continue;
            };
            let visible = measure::visible_text(&placed);
            if others.iter().all(|other| other != &visible) {
                self.identity.suffixes.hold(commit.owner.clone(), code);
                return Some((candidate, placed));
            }
        }
        None
    }

    /// Every other reachable pane's visible label at the same room.
    #[allow(
        clippy::too_many_arguments,
        reason = "2026-12-20: the fit inputs are already a struct in measure"
    )]
    fn visible_labels(
        &self,
        pane: &PaneSurfacePane,
        commit: &Commit,
        density: Density,
        usable: Rect,
        obstacles: &[Rect],
        rtl: bool,
        window: &Window,
    ) -> Vec<String> {
        let Some((_, entries)) = self.identity_owner(&pane.pane_id) else {
            return Vec::new();
        };
        let mut visible = Vec::new();
        for (owner, label) in entries {
            if owner == commit.owner {
                continue;
            }
            let other = Commit {
                art: Art::of(&owner, None, commit.art.treatment),
                label,
                owner: owner.clone(),
                slot: None,
                suffix: self.identity.suffixes.held(&owner).map(str::to_owned),
            };
            if let Some(placed) =
                self.fit_candidate(&other, density, usable, obstacles, rtl, window)
            {
                visible.push(measure::visible_text(&placed));
            }
        }
        visible
    }

    /// `commit` fitted at `density` in the room the window already measured.
    fn fit_candidate(
        &self,
        commit: &Commit,
        density: Density,
        usable: Rect,
        obstacles: &[Rect],
        rtl: bool,
        window: &Window,
    ) -> Option<Placement> {
        let advance =
            |role: Role, text: &str, at: f32| super::shaped(window, &self.config, role, text, at);
        measure::fit(
            commit,
            &Inputs {
                advance: &advance,
                obstacles,
                rtl,
                start: density,
                text_size: self.config.ui.size,
                usable,
            },
            density,
        )
    }
}

/// Whether the fitted list dropped or changed any word of the commit's label.
fn elided(commit: &Commit, placement: &Placement) -> bool {
    placement
        .display
        .project
        .as_deref()
        .is_some_and(|project| project != commit.label.headline)
        || placement
            .display
            .line
            .iter()
            .any(|part| part.role == Role::Host && part.text != commit.label.host)
        || (placement.display.density == Density::Tab
            && !commit.label.compact.is_empty()
            && placement
                .display
                .line
                .iter()
                .all(|part| part.role != Role::Initials))
}
