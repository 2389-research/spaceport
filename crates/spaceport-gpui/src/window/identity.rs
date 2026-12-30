// ABOUTME: The window's side of the identity: the commit it prepares, the claim, the fit and the badge.
// ABOUTME: Reads config.session_identity and the presented frame; writes no preference and no pane.
//!
//! What the windows layer adds to the identity model: the owner the focused
//! pane names, the label ID-01 reads for every agent the window lists, the
//! suffix ID-02 allocates, the slot the accepted art comes from, and the claim
//! ID-03 takes — all from state the window already holds. Then LY-01's ladder,
//! LY-02's restore window and LY-03's yield place the badge, and the painter
//! draws it inside the focused pane's cells.
//!
//! Three rules this file keeps:
//!
//! - It reads `config.session_identity` and never writes it. No rung, fold,
//!   Peek, Hide, reveal, resize, Zen and no second window reaches a preference
//!   or the save queue: the fold is [`gesture::Fold`], a field of this window.
//! - It draws nothing over a surface LY-03 reserves: the corner yields to a tab
//!   at the same anchor through the box that surface holds, and hides where even
//!   that does not fit.
//! - It draws no words of its own. Only a bound owner's committed identity is
//!   painted; ID-03's neutral `Switching…`, `Disconnected` and "Session unknown"
//!   tabs are the app's words to localize, and the Settings slice that adds
//!   session identity's own wording owns them.
//!
//! What it leaves to later slices, recorded rather than guessed at: a pane that
//! hosts no agent has no identity, because ID-01 reads the records the sidebar
//! paints and only agents carry them; a herdr-core group draws no badge yet,
//! since its panes come from Core's own document rather than this frame's
//! panes; and the window's allocator is its own for now, so two windows listing
//! one workspace can give an owner different slots and dyes, and its slots are
//! never retired: the session store (A5, #1372) owns one shared allocator and
//! retirement.

use gpui::{prelude::*, *};
use spaceport_client::protocol::{ClientShellSnapshot, PaneSurfaceFrame, PaneSurfacePane};
use spaceport_settings::{Motion, StartingSize};

mod actions;
mod elision;
mod geometry;
mod handoff;
mod interaction;
#[cfg(test)]
mod tests;
mod tooltip;
mod wording;

use super::SpaceportWindow;
use crate::i18n::fl;
use crate::identity::{
    allocator::{Allocator, Owner},
    collision::Suffixes,
    degrade::Governor,
    display::{Density, Metrics, Role, Style},
    fit::{self, Fit},
    gesture,
    handoff::Handoff,
    label::{self, Label, Source, Words},
    measure::{self, Placement, Rect},
    owner,
    paint::{self, Ink},
    state::{self, Claim, Commit, Connection, Corner, FrameProof, Shown, Signals},
};
use crate::terminal::{CellMetrics, Selection};
use crate::terminal_painter::Highlight;
use geometry::{box_of, card_column, corner_band, overlaps};

/// What Settings' session-identity preview reads of the source window: the
/// focused pane's identity, the room it leaves, the surfaces that could hold
/// the corner before the style's band filters them, and the corner anchor.
pub(crate) struct Preview {
    /// The anchor's right edge, in logical pixels.
    pub(crate) anchor_right: f32,
    /// The anchor's top edge, in logical pixels.
    pub(crate) anchor_top: f32,
    /// The identity the focused pane holds now.
    pub(crate) commit: Commit,
    /// Every surface that could stand in the corner, unfiltered.
    pub(crate) reserved: Vec<Rect>,
    /// The pane's usable bounds, in logical pixels.
    pub(crate) usable: Rect,
}

/// What this window holds of the identity layer: the slots and suffixes it
/// accepted, the owner the corner last committed, the fold it draws and the
/// gestures a reader makes on it.
///
/// It is this window's alone: one window's fold is not another's, and none of it
/// is a preference (PRD PF-02, LY-02).
pub(crate) struct Identity {
    /// The accepted slots of the panes this window lists.
    allocator: Allocator,
    /// Whether the last drawn claim allowed the art to animate (ID-05, AX-02).
    animates: bool,
    /// The owner the corner last committed its mark to, which a held corner
    /// shows in place of a destination it no longer has.
    bound: Option<Owner>,
    /// What a reader does to the badge: the click that folds it, Peek, Hide, the
    /// timed reveal, the tooltip's dwell and the fold IN-02 keeps (B4).
    control: gesture::Control,
    /// The plate the corner's ladder decided this frame, drawn or covered: what
    /// a release in hand is measured against, so a resize or a change of
    /// destination while the press is down cancels its click (PRD §06).
    current: Option<Placement>,
    /// The rung the ladder drew last frame, which a fold is asked for from.
    drawn: Option<Density>,
    /// Whether the window owes the reader IN-02's sentence about a pane too
    /// small for the size asked for.
    explain: bool,
    /// The rung drawn last frame and how long a larger one has fitted (LY-02).
    fit: Fit,
    /// The travel between the two densities MT-01's handoff is drawing, while
    /// one is.
    handoff: Option<Handoff>,
    /// What the corner's own frames have cost, and what it has shed for it
    /// (MT-02).
    load: Governor,
    /// The motion clock this frame reads, set once a frame so that a reveal, the
    /// tooltip's dwell and the badge itself agree on one instant.
    now: std::time::Instant,
    /// The plate the corner last drew, which a travel starts from and a change
    /// of destination ends (MT-01): a press in hand or Peek blanks the frame,
    /// not what the corner had shown.
    plate: Option<Placement>,
    /// The plate the last frame drew, when it drew one: what the pointer presses
    /// and the tooltip describes.
    shown: Option<Placement>,
    /// Whether the plate's own art runs this frame: the Orrery satellite, which
    /// asks for the corner's frames as a travel does (PRD §28).
    spinning: bool,
    /// The suffixes this window allocated its labels (ID-02).
    suffixes: Suffixes,
    /// Whether a frame of a travelling handoff or a spinning plate is already
    /// asked for on the executor (MT-02).
    waiting: bool,
}

impl Default for Identity {
    /// A window that has allocated nothing, committed nothing and folded
    /// nothing: the first frame takes the starting size where it fits.
    fn default() -> Self {
        Self {
            allocator: Allocator::new(),
            animates: false,
            bound: None,
            control: gesture::Control::default(),
            current: None,
            drawn: None,
            explain: false,
            fit: Fit::default(),
            handoff: None,
            load: Governor::default(),
            now: crate::motion::now(),
            plate: None,
            shown: None,
            spinning: false,
            suffixes: Suffixes::new(),
            waiting: false,
        }
    }
}

impl SpaceportWindow {
    /// The badge over the focused pane's cells, or `None` where the corner
    /// claims nothing: the switch is off, no pane is eligible, the corner's fit
    /// hides it, Zen mode has taken the window's chrome, or B4's gestures have
    /// covered it.
    pub(super) fn render_identity(
        &mut self,
        surface: Option<&PaneSurfaceFrame>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        self.identity.current = None;
        let drawn = self.draw_identity(surface, window, cx);
        self.identity.shown = drawn.as_ref().map(|(placement, _)| placement.clone());
        if let Some((placement, _)) = &drawn {
            self.identity.plate = Some(placement.clone());
        }
        drawn.map(|(_, badge)| badge)
    }

    /// Whether the badge is drawn on this frame, so its region is part of the
    /// chrome the keyboard cycles (AX-01).
    pub(super) fn identity_shown(&self) -> bool {
        self.identity.shown.is_some()
    }

    /// Everything the badge is this frame: the plate the corner decided on, and
    /// the overlay holding it and the one tooltip.
    #[allow(clippy::too_many_lines, reason = "2026-12-19 baseline: 92 lines")]
    fn draw_identity(
        &mut self,
        surface: Option<&PaneSurfaceFrame>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<(Placement, Div)> {
        // Off is the shipped state, and it short-circuits before anything is
        // measured, as the model's own claim does (PRD PF-01).
        if !self.config.session_identity.enabled || self.zen_layout() {
            self.identity.rest();
            return None;
        }
        let surface = surface?;
        let Some(pane) = self.identity_pane(surface) else {
            self.identity.control.stand_down();
            self.identity.rest();
            return None;
        };
        let corner = self.corner(Some(surface));
        // No destination holds the corner now: the gestures that belonged to
        // the one that left stand down, while the explicit fold stays (ID-04).
        let Some(mut commit) = self.prepare_identity(pane) else {
            self.identity.control.stand_down();
            self.identity.rest();
            return None;
        };
        let reduced_motion = self.identity_reduce_motion(cx);
        let claim = self.identity_claim(surface, pane, &commit, corner, reduced_motion);
        // Only a bound owner has a committed identity to draw; ID-03's other
        // shown values are words the app localizes.
        let Shown::Committed(_) = claim.shown else {
            self.identity.animates = false;
            self.identity.control.stand_down();
            self.identity.rest();
            return None;
        };
        self.identity.animates = claim.animates;
        let mut decision =
            self.fit_identity(surface, pane, &commit, corner, window, reduced_motion);
        // AX-02: recheck ID-02's collisions on what elision left visible, and
        // refit with a stable code when two palates would read alike.
        if let Some(placed) = decision.placement.clone()
            && let Some((next, next_placement)) =
                self.identity_recheck_elision(surface, pane, &commit, &placed, corner, window)
        {
            commit = next;
            decision.placement = Some(next_placement);
        }
        // Another destination took the corner: Peek, a press in hand and the
        // tooltip belong to the one that left (ID-04).
        if self.identity.bound.as_ref() != Some(&commit.owner) {
            self.identity.control.stand_down();
        }
        self.identity.bound = Some(commit.owner.clone());
        self.identity.drawn = decision.density();
        // IN-02: the ladder's answer is what an expansion the pane could not
        // hold is measured by. A corner another surface holds answers nothing,
        // because the tab it draws there is LY-03's yield and not a fold.
        if corner == Corner::Free
            && !decision.restoring
            && self.identity.control.observe(decision.density())
        {
            self.identity.explain = true;
            window.request_animation_frame();
        }
        let selector = rung_selector(decision.density()?);
        // A restore is the one thing the corner still waits for, and asking for
        // the next frame is how its window ends. An inactive window never starts
        // one, so it schedules no frames of its own.
        if decision.restoring {
            window.request_animation_frame();
        }
        // Nothing the corner can draw fits this frame, so nothing travels: the
        // travel ends where the badge went (MT-01).
        let Some(placement) = decision.placement else {
            self.identity.rest();
            return None;
        };
        // Hide, Peek, the timed reveal, a press in hand and a selection drag
        // through the corner all take the badge's pixels and hit testing off
        // the frame without changing what the ladder decided (PRD §06). A badge
        // nothing is looking at asks for no frames of its own: a covered corner
        // that still travels a little is never asked to move.
        let covered = self.identity.control.covered(self.selection_dragging());
        // Whether the plate's own art runs this frame: Orrery's satellite moves
        // for a working agent in the active window and asks for the corner's
        // frames as a travel does (ID-05, MT-02, PRD §28).
        let spinning = self.identity.animates
            && !covered
            && Style::of(placement.display.commit.art.treatment) == Style::Orrery;
        // MT-01: the plate the corner draws is the one the ladder measured,
        // unless the handoff is taking it to that one from the size before.
        let drawn = self.step_identity_handoff(
            &placement,
            self.active && !reduced_motion,
            !covered,
            spinning,
            window,
            cx,
        );
        // The rung a release in hand is measured against, which a resize
        // remeasures and a travel does not: the travel cuts the same plate's
        // shape, so a press made during one still lands (PRD §06, MT-01).
        self.identity.current = Some(placement.clone());
        if covered {
            return None;
        }
        let ink = Ink {
            color_mode: self.config.session_identity.color_mode,
            mono: &self.config.terminal,
            project: &self.config.sidebar,
            text_size: self.config.ui.size,
            theme: &self.theme,
            opaque: drawn.level.opaque(),
            tint: self.config.session_identity.tint,
            animates: self.identity.animates && self.identity.load.level().animates(),
        };
        let status = wording::focused_status(self);
        let label = wording::accessible_name(&placement, status.as_deref());
        let expanded = placement.display.density == Density::Expanded;
        let ring = paint::focus_ring(&self.theme, paint::reading(&placement, &ink).ground);
        let toggle = cx.listener(|this: &mut SpaceportWindow, event: &ClickEvent, _, cx| {
            // The pointer's press and release are the window's own gesture
            // (identity_mouse_up); the control's click is the keyboard's
            // Enter or Space (AX-01).
            if matches!(event, ClickEvent::Keyboard(_)) {
                this.toggle_identity_size(cx);
            }
        });
        let badge = paint::badge(&drawn.copy, Some(drawn.clip), &drawn.trail, &ink)
            .role(gpui::Role::Button)
            .aria_label(label)
            .aria_expanded(expanded)
            .on_click(toggle);
        let badge =
            self.chrome_stop_ring(crate::window::chrome_focus::Region::Identity, badge, ring);
        let tooltip = self.identity_tooltip(&placement, self.identity.now);
        Some((
            drawn.plate(),
            div()
                .debug_selector(move || selector.into())
                .absolute()
                .inset_0()
                .child(badge)
                .children(tooltip),
        ))
    }

    /// Whether the last claim allowed the art to animate (AX-02).
    #[cfg(test)]
    pub(crate) fn identity_animates(&self) -> bool {
        self.identity.animates
    }

    /// Whether the corner's travel is still moving this frame (MT-01).
    #[cfg(test)]
    pub(crate) fn identity_moving(&self) -> bool {
        self.identity
            .handoff
            .as_ref()
            .is_some_and(|travel| travel.moving(self.identity.now))
    }

    /// The identity the badge is drawing: the words a reader sees on the frame,
    /// which a tab and a plate both carry.
    #[cfg(test)]
    pub(crate) fn identity_drawn_label(&self) -> Option<(String, Owner)> {
        self.identity.shown.as_ref().map(|plate| {
            (
                plate.display.commit.label.headline.clone(),
                plate.display.commit.owner.clone(),
            )
        })
    }

    /// What the corner's own frames have cost, and what it has shed for it
    /// (MT-02).
    #[cfg(test)]
    pub(crate) fn identity_level(&self) -> crate::identity::degrade::Level {
        self.identity.load.level()
    }

    /// Poses the level MT-02's order reaches, which a test that must observe one
    /// rung reads rather than timing a forced heavy run frame by frame.
    #[cfg(test)]
    pub(crate) fn identity_pose_level(&mut self, level: crate::identity::degrade::Level) {
        self.identity.load.pose(level);
    }

    /// The rung the badge's fold asks the ladder for: this window's own state,
    /// which no preference names (IN-02).
    #[cfg(test)]
    pub(crate) fn identity_size(&self) -> Option<Density> {
        self.identity.control.size()
    }

    /// Whether Peek is holding the plate off the screen.
    #[cfg(test)]
    pub(crate) fn identity_peeking(&self) -> bool {
        self.identity.control.peeking()
    }

    /// Whether a gesture or a selection drag has taken the badge off the
    /// screen this frame.
    #[cfg(test)]
    pub(crate) fn identity_covered(&self) -> bool {
        self.identity.control.covered(self.selection_dragging())
    }

    /// Whether a selection drag is in flight: the badge steps aside while the
    /// pointer selects through it and returns for a selection kept after the
    /// copy, which the reader may still want to see (PRD §06).
    fn selection_dragging(&self) -> bool {
        self.selection.as_ref().is_some_and(Selection::dragging)
    }

    /// The motion clock the badge's gestures last read.
    #[cfg(test)]
    pub(crate) fn identity_now(&self) -> std::time::Instant {
        self.identity.now
    }

    /// Records `key` as the key holding Peek, when a hold is on: only that
    /// key's release ends it. A hold the palette began has no key of its own.
    pub(crate) fn identity_hold_key(&mut self, key: String) {
        self.identity.control.set_hold_key(key);
    }

    /// Moves this window's motion clock to `at`, as a later frame reads it:
    /// the next draw's clock step ticks the gestures at that instant and
    /// keeps its frames requested inside paint.
    #[cfg(test)]
    pub(crate) fn identity_advance_to(&mut self, at: std::time::Instant) {
        self.identity.now = self.identity.now.max(at);
    }

    /// The largest plate the selected treatment draws, which LY-03's corner
    /// band protects: Callsign's 283 × 78, Waybill's 376 × 103 or Orrery's 381 ×
    /// 118, grown when the text scale makes its two lines taller.
    fn identity_plate(&self) -> Metrics {
        let style = Style::of(self.config.session_identity.treatment);
        let mut plate = style.metrics(Density::Expanded);
        plate.height = measure::expanded_height(style, self.config.ui.size);
        plate
    }

    /// The pane the corner anchors in: the focused pane of the frame on screen.
    fn identity_pane<'a>(&self, surface: &'a PaneSurfaceFrame) -> Option<&'a PaneSurfacePane> {
        let focused = self.live.snapshot.as_ref()?.focused_pane_id.clone()?;
        surface.panes.iter().find(|pane| pane.pane_id == focused)
    }

    /// Which surface holds the corner now (LY-03). The recovery UI outranks the
    /// rest because it stands over the whole terminal; a popup covers every pane
    /// under it; the find controls lie over the hit they name; and a composition
    /// holds the cells under the caret. The find bar only holds the corner it
    /// actually covers: one over another pane leaves the focused corner free.
    pub(crate) fn corner(&self, surface: Option<&PaneSurfaceFrame>) -> Corner {
        if self.reconnecting() {
            return Corner::Reconnect;
        }
        if self.menu.page.is_some() || surface.is_some_and(|surface| surface.popup.is_some()) {
            return Corner::Popup;
        }
        let metrics = self.metrics();
        if let (Some(surface), Some(pane)) = (
            surface,
            surface.and_then(|surface| self.identity_pane(surface)),
        ) {
            let band = corner_band(pane.inner_rect, metrics, self.identity_plate());
            if self
                .find_bar_box(surface, metrics)
                .is_some_and(|bar| overlaps(band, bar))
            {
                return Corner::Find;
            }
        }
        if !self.marked.is_empty() {
            return Corner::Composition;
        }
        match surface {
            Some(surface) if self.search_hit(surface) => Corner::SearchHit,
            _ => Corner::Free,
        }
    }

    /// Whether the find bar's answer has a current hit where the corner would
    /// draw: LY-03 reserves the selected hit, and the corner only yields to one
    /// it would cover.
    fn search_hit(&self, surface: &PaneSurfaceFrame) -> bool {
        let (Some(pane), Some(bar)) = (self.identity_pane(surface), self.find.as_ref()) else {
            return false;
        };
        let metrics = self.metrics();
        let band = corner_band(pane.inner_rect, metrics, self.identity_plate());
        bar.current_hit(pane)
            .iter()
            .any(|hit| overlaps(band, hit_box(hit, metrics)))
    }

    /// This window's identity for the focused pane, from the frame it shows: the
    /// owner the pane's agent record names, the label ID-01 reads, the suffix
    /// ID-02 allocated among every agent this window lists, and the slot its key
    /// accepts. `None` where the pane hosts no agent, or where the endpoint is
    /// not this window's to name.
    fn prepare_identity(&mut self, pane: &PaneSurfacePane) -> Option<Commit> {
        let (owner, entries) = self.identity_owner(&pane.pane_id)?;
        let treatment = self.config.session_identity.treatment;
        commit_from(
            owner,
            entries,
            &mut self.identity.suffixes,
            &mut self.identity.allocator,
            treatment,
        )
    }

    /// The owner the focused pane's agent record names and every label this
    /// window lists on its host, before any suffix or slot is allocated.
    /// `None` where the pane hosts no agent, or where the endpoint is not this
    /// window's to name.
    fn identity_owner(&self, pane_id: &str) -> Option<(Owner, Vec<(Owner, Label)>)> {
        let endpoint = self.endpoints.get(self.selected_endpoint)?;
        self.identity_owner_on(endpoint.id.as_str(), pane_id)
    }

    /// The owner the pane `pane_id`'s agent record names on the endpoint
    /// `endpoint_id` and every label this window lists on that host, before any
    /// suffix or slot is allocated. `None` where the endpoint is not among the
    /// window's, the pane hosts no agent, or there is no snapshot.
    fn identity_owner_on(
        &self,
        endpoint_id: &str,
        pane_id: &str,
    ) -> Option<(Owner, Vec<(Owner, Label)>)> {
        let snapshot = self.live.snapshot.as_ref()?;
        let endpoint = self
            .endpoints
            .iter()
            .find(|endpoint| endpoint.id == endpoint_id)?;
        let host = label::Host {
            alias: Some(endpoint.label.as_str()),
            endpoint_id,
            local: endpoint.id == crate::endpoint::LOCAL,
            // A device's own display alias is the host word its rows show, so
            // the machine label below it is only for a device nothing named.
            machine: None,
        };
        let focused = snapshot
            .agents
            .iter()
            .find(|agent| agent.pane_id == pane_id)?;
        let owner = owner::herdr1(endpoint_id, focused).owner().clone();
        let entries = self.labelled(snapshot, host);
        Some((owner, entries))
    }

    /// The identity this window already holds for the pane `pane_id` on the
    /// endpoint `endpoint_id`, read without allocating: the label the pane's
    /// agent record carries, the suffix the window holds for its owner and the
    /// slot its key was accepted into. A toast naming the pane that sent a
    /// notice reads this, so reading changes no code and no slot. `None` where
    /// the endpoint is not this window's or the pane hosts no agent; a pane the
    /// window has not resolved yet comes back with its label and no slot or
    /// suffix, so the caller keeps its static fallback art.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "2026-12-21: the toast slice (S2, #1597) is its first caller"
        )
    )]
    pub(crate) fn identity_commit_for(&self, endpoint_id: &str, pane_id: &str) -> Option<Commit> {
        let (owner, entries) = self.identity_owner_on(endpoint_id, pane_id)?;
        state::held_commit(
            &owner,
            &entries,
            &self.identity.suffixes,
            &self.identity.allocator,
            self.config.session_identity.treatment,
        )
    }

    /// The focused pane's identity as the corner would prepare it, and the
    /// room its pane leaves: what Settings' live preview needs. It allocates
    /// into copies of this window's suffix and slot maps, so previewing
    /// allocates nothing here, binds no owner and writes no preference; `None`
    /// where no presented surface has a focused pane hosting an agent, or the
    /// endpoint is not this window's to name.
    pub(crate) fn identity_preview(&self) -> Option<Preview> {
        let surface = self.live.surface.as_deref()?;
        let pane = self.identity_pane(surface)?;
        let (owner, entries) = self.identity_owner(&pane.pane_id)?;
        let mut suffixes = self.identity.suffixes.clone();
        let mut allocator = self.identity.allocator.clone();
        let commit = commit_from(
            owner,
            entries,
            &mut suffixes,
            &mut allocator,
            self.config.session_identity.treatment,
        )?;
        let metrics = self.metrics();
        let inner = pane.inner_rect;
        // The same corner and obstacles the window's own fit subtracts, so the
        // preview folds or hides where the pane's badge would. Settings has no
        // window text system to shape the composition with, so it measures the
        // cells the grid gives each grapheme. The reserved surfaces go out
        // unfiltered: the preview keeps the corner band of the treatment the
        // draft shows, which may not be the saved one.
        let corner = self.corner(Some(surface));
        let composition =
            |text: &str| unicode_width::UnicodeWidthStr::width(text) as f32 * metrics.width;
        let reserved = self.reserved(surface, pane, corner, metrics, &composition);
        Some(Preview {
            anchor_right: f32::from(inner.x.saturating_add(inner.width)) * metrics.width,
            anchor_top: f32::from(inner.y) * metrics.height,
            commit,
            reserved,
            usable: Rect::new(
                f32::from(inner.x) * metrics.width,
                f32::from(inner.y) * metrics.height,
                f32::from(inner.width) * metrics.width,
                f32::from(inner.height) * metrics.height,
            ),
        })
    }

    #[cfg(test)]
    /// The width the window's text system shapes the marked composition at,
    /// so a test compares the obstacle against the painter's own shaping.
    pub(crate) fn identity_composition_width_for_test(&self, window: &Window) -> f32 {
        composition_width(window, &self.config, &self.marked)
    }

    #[cfg(test)]
    /// The obstacles the window's own fit subtracts this frame, shaped with
    /// `window`'s text system, so a test can pin the boxes the corner yields
    /// to without painting a badge.
    pub(crate) fn identity_obstacles_for_test(&self, window: &Window) -> Vec<Rect> {
        let Some(surface) = self.live.surface.as_deref() else {
            return Vec::new();
        };
        let Some(pane) = self.identity_pane(surface) else {
            return Vec::new();
        };
        let metrics = self.metrics();
        let corner = self.corner(Some(surface));
        let composition = |text: &str| composition_width(window, &self.config, text);
        self.identity_obstacles(surface, pane, corner, metrics, &composition)
    }

    #[cfg(test)]
    /// The owners this window's identity map holds and how many suffixes it
    /// holds, so a test can prove a Settings preview allocates none.
    pub(crate) fn identity_slots_held(&self) -> (usize, usize) {
        (
            self.identity.allocator.save().len(),
            self.identity.suffixes.count(),
        )
    }

    /// Every agent the window lists on `host`, with the label ID-01 reads it, so
    /// ID-02 compares one window's whole set rather than the corner's alone.
    fn labelled(
        &self,
        snapshot: &ClientShellSnapshot,
        host: label::Host<'_>,
    ) -> Vec<(Owner, Label)> {
        let agent_word = fl!("briefing-row-unnamed");
        let local_word = fl!("devices-local-default");
        let unknown_host = fl!("sidebar-rex-unknown");
        let words = Words {
            agent: &agent_word,
            local: &local_word,
            unknown_host: &unknown_host,
        };
        snapshot
            .agents
            .iter()
            .map(|agent| {
                let label = Source {
                    agent,
                    host,
                    // No explicit short alias reaches this window yet, so the
                    // compact name derives its initials (ID-01).
                    short: None,
                    snapshot,
                    words,
                }
                .label();
                (
                    owner::herdr1(host.endpoint_id, agent).owner().clone(),
                    label,
                )
            })
            .collect()
    }

    /// ID-03's one decision, from the state this window holds.
    fn identity_claim<'a>(
        &'a self,
        surface: &'a PaneSurfaceFrame,
        pane: &PaneSurfacePane,
        commit: &'a Commit,
        corner: Corner,
        reduce_motion: bool,
    ) -> Claim<'a> {
        let boot_id = self
            .live
            .snapshot
            .as_ref()
            .map(|snapshot| snapshot.boot_id.as_str());
        state::claim(&Signals {
            active: self.active,
            agent: self
                .live
                .snapshot
                .as_ref()
                .and_then(|snapshot| {
                    snapshot
                        .agents
                        .iter()
                        .find(|agent| agent.pane_id == pane.pane_id)
                })
                .map(|agent| agent.agent_status),
            bound: self.identity.bound.as_ref(),
            connection: Connection {
                boot_id,
                connected: !self.selected_outage(),
                stale: self.presentation.stale(),
            },
            corner,
            enabled: self.config.session_identity.enabled,
            prepared: Some(commit),
            proof: Some(FrameProof {
                boot_id: surface.boot_id.as_str(),
                owner: &commit.owner,
            }),
            reduce_motion,
            requested: Some(&commit.owner),
            // A frame the window has not presented yet is still on its way, so
            // nothing is unresolved until the picture on screen is the current
            // one.
            settled: !self.presentation.stale(),
        })
    }

    /// Whether motion is reduced for the badge: the OS setting or explicit
    /// Still, whichever is stricter (AX-02).
    fn identity_reduce_motion(&self, cx: &Context<Self>) -> bool {
        self.config.session_identity.motion == Motion::Still || cx.reduce_motion()
    }

    /// Whether the selected endpoint's own connection is down, which the
    /// identity reads as a held corner.
    fn selected_outage(&self) -> bool {
        self.endpoints
            .get(self.selected_endpoint)
            .is_some_and(|endpoint| endpoint.outage().is_some())
    }

    /// Where the corner draws the identity this frame (LY-01, LY-02, LY-03).
    fn fit_identity(
        &mut self,
        surface: &PaneSurfaceFrame,
        pane: &PaneSurfacePane,
        commit: &Commit,
        corner: Corner,
        window: &Window,
        reduce_motion: bool,
    ) -> fit::Decision {
        let metrics = self.metrics();
        let inner = pane.inner_rect;
        let composition = |text: &str| composition_width(window, &self.config, text);
        let obstacles = self.identity_obstacles(surface, pane, corner, metrics, &composition);
        let run = |role: Role, text: &str, at: f32| shaped(window, &self.config, role, text, at);
        // AX-02: reduced motion swaps immediately, with no restore window to
        // observe and no frames to request while it waits.
        if reduce_motion {
            self.identity.fit.snap();
        }
        self.identity.fit.observe(
            commit,
            &fit::Inputs {
                active: self.active,
                advance: &run,
                corner,
                manual: self.identity.control.size(),
                requested: self.identity.control.requesting(),
                now: crate::motion::now(),
                obstacles: &obstacles,
                rtl: crate::direction::is_rtl(),
                start: match self.config.session_identity.starting_size {
                    StartingSize::Expanded => Density::Expanded,
                    StartingSize::Tab => Density::Tab,
                },
                text_size: self.config.ui.size,
                usable: Rect::new(
                    f32::from(inner.x) * metrics.width,
                    f32::from(inner.y) * metrics.height,
                    f32::from(inner.width) * metrics.width,
                    f32::from(inner.height) * metrics.height,
                ),
            },
        )
    }

    /// The ground other surfaces hold inside the frame, in its own coordinates:
    /// LY-01's scrollbar and resize handles, and LY-03's caret, composition area
    /// and whichever surface holds the corner.
    fn identity_obstacles(
        &self,
        surface: &PaneSurfaceFrame,
        pane: &PaneSurfacePane,
        corner: Corner,
        metrics: CellMetrics,
        composition: &dyn Fn(&str) -> f32,
    ) -> Vec<Rect> {
        let mut obstacles = self.reserved(surface, pane, corner, metrics, composition);
        // Only what the corner's own box meets is subtracted: a caret at the far
        // end of the pane, a divider between two other panes and a control in
        // the opposite corner do not move the badge, and LY-03's "same anchor"
        // stays one anchor (LY-01).
        let band = corner_band(pane.inner_rect, metrics, self.identity_plate());
        obstacles.retain(|obstacle| overlaps(band, *obstacle));
        obstacles
    }

    /// Every surface that could hold ground under `pane`'s corner, before the
    /// corner's own box decides which of them it meets.
    fn reserved(
        &self,
        surface: &PaneSurfaceFrame,
        pane: &PaneSurfacePane,
        corner: Corner,
        metrics: CellMetrics,
        composition: &dyn Fn(&str) -> f32,
    ) -> Vec<Rect> {
        let mut obstacles = Vec::new();
        if let Some(bar) = pane.scrollbar_rect {
            obstacles.push(box_of(metrics.bounds(bar)));
        }
        for split in &surface.splits {
            obstacles.push(box_of(metrics.bounds(split.hit_rect)));
        }
        // The caret, and the composition under it, are reserved in every corner
        // (LY-03); both come from the live surface, as the painter reads them.
        let live = self.live.surface.as_deref();
        let caret = crate::terminal::input_cursor_bounds(live, point(px(0.), px(0.)), metrics);
        obstacles.push(box_of(caret));
        if self.menu.page.is_none() && !self.marked.is_empty() {
            let width = composition(&self.marked);
            // The painter clamps the composition against the cells box it lays
            // out, which is the last one measured until this frame's layout
            // lands; before a box exists, the frame's own cells are the grid.
            let size = if self.bounds.size.width > px(0.) && self.bounds.size.height > px(0.) {
                self.bounds.size
            } else {
                live.map_or_else(
                    || metrics.extent(0, 0),
                    |live| metrics.extent(live.frame.width, live.frame.height),
                )
            };
            let grid = Bounds::new(point(px(0.), px(0.)), size);
            let origin = crate::terminal_painter::composition_origin(
                caret.origin + point(px(0.), self.ime_shift()),
                px(width),
                crate::terminal::input_area(live, grid, metrics),
            );
            obstacles.push(Rect::new(
                f32::from(origin.x),
                f32::from(origin.y),
                width,
                metrics.height,
            ));
        }
        match corner {
            Corner::Reconnect => obstacles.push(card_column(surface, metrics)),
            Corner::Popup => {
                if let Some(popup) = &surface.popup {
                    let origin =
                        crate::terminal::popup_origin(&surface.frame, &popup.frame, metrics);
                    obstacles.push(Rect::new(
                        f32::from(origin.x),
                        f32::from(origin.y),
                        f32::from(popup.frame.width) * metrics.width,
                        f32::from(popup.frame.height) * metrics.height,
                    ));
                }
            }
            Corner::Find => obstacles.extend(self.find_bar_box(surface, metrics)),
            Corner::SearchHit => {
                if let Some(bar) = &self.find {
                    obstacles.extend(
                        bar.current_hit(pane)
                            .iter()
                            .map(|hit| hit_box(hit, metrics)),
                    );
                }
            }
            Corner::Composition | Corner::Free => {}
        }
        obstacles
    }
}

/// The commit for `owner` from the labels the window already read, allocating
/// its suffix and slot in `suffixes` and `allocator`; `None` where the owner is
/// not among the entries.
fn commit_from(
    owner: Owner,
    mut entries: Vec<(Owner, Label)>,
    suffixes: &mut Suffixes,
    allocator: &mut Allocator,
    treatment: spaceport_settings::Treatment,
) -> Option<Commit> {
    let index = entries.iter().position(|(each, _)| each == &owner)?;
    let suffix = suffixes.resolve(&entries).swap_remove(index);
    let label = entries.swap_remove(index).1;
    let slot = allocator.allocate(&owner);
    Some(Commit {
        art: state::Art::of(&owner, slot, treatment),
        label,
        owner,
        slot,
        suffix,
    })
}

/// The pixels one tinted cell of the frame covers, as the corner's rectangle:
/// columns run across in cell widths, then the row down in cell heights.
pub(super) fn hit_box(hit: &Highlight, metrics: CellMetrics) -> Rect {
    let columns = hit.columns.end.saturating_sub(hit.columns.start);
    Rect::new(
        f32::from(hit.columns.start) * metrics.width,
        f32::from(hit.row) * metrics.height,
        f32::from(columns) * metrics.width,
        metrics.height,
    )
}

/// The debug selector the rung drawn is read back by: a test asks which rung the
/// corner chose, never what it looks like.
fn rung_selector(density: Density) -> &'static str {
    match density {
        Density::Expanded => "identity-full",
        Density::Tab => "identity-tab",
    }
}

/// The font each identity role is drawn in: the project line semibold in the
/// project face, and every part of the list in the terminal face (paint.rs).
pub(super) fn role_font(role: Role, config: &crate::config::Config) -> Font {
    match role {
        Role::Project => {
            let mut font = crate::config::font_for(&config.sidebar);
            font.weight = FontWeight::SEMIBOLD;
            font
        }
        Role::Code | Role::Host | Role::Initials | Role::Ordinal => {
            crate::config::font_for(&config.terminal)
        }
    }
}

/// The width `text` takes when `text_system` shapes it in `font` at `at`.
fn shaped_width(text_system: &WindowTextSystem, font: Font, text: &str, at: f32) -> f32 {
    text_system
        .shape_line(
            SharedString::from(text.to_owned()),
            px(at),
            &[TextRun {
                len: text.len(),
                font,
                color: rgb(0xffffff).into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            }],
            None,
        )
        .width
        .as_f32()
}

/// The width `text` takes as the window shapes it for `role` at `at`, which is
/// what LY-01 measures with: the face is the one the painter draws that role in,
/// so the measure step and the painter read the same metrics.
pub(crate) fn shaped(
    window: &Window,
    config: &crate::config::Config,
    role: Role,
    text: &str,
    at: f32,
) -> f32 {
    shaped_width(window.text_system(), role_font(role, config), text, at)
}

/// The width `text` takes as `paint_composition` shapes it: one raw run in the
/// terminal face at the terminal's size.
fn composition_width(window: &Window, config: &crate::config::Config, text: &str) -> f32 {
    shaped_width(
        window.text_system(),
        crate::config::font_for(&config.terminal),
        text,
        config.terminal.size,
    )
}
