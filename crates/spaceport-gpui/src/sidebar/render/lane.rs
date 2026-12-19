//! The locked ambient lane at the panel's foot: its height, the grip dragged to
//! set it, and the panel it is measured against.
//!
//! When the user locks a lane, the sections above it share the rest of the
//! panel by the split and scroll inside their share; the lane keeps the height
//! the user dragged. A lane is never shorter than the quiet room a study fades
//! to its floor alone at, and never so tall that either section loses its
//! heading and one row.

use super::super::{DEVICE_FOOTER_HEIGHT, layout::SidebarLook, line_height};
use crate::SpaceportWindow;
use crate::config::FontConfig;
use spaceport_sidebar::ambient::stage::QUIET_ROOM;

/// The narrowest a locked lane is drawn: the quiet room a study fades to its
/// floor alone at.
pub(super) const MIN: f32 = QUIET_ROOM;
/// How far one keyboard arrow steps a locked lane.
pub(super) const STEP: f32 = 16.;
/// The thickness of the lane's grip, and of the split edge above the lane.
pub(super) const GRIP: f32 = 6.;

/// `chosen` held between [`MIN`] and the most that leaves both sections their
/// heading and one row in a `panel`-tall panel above the device footer. A panel
/// not measured yet (`INFINITY`) caps nothing but the minimum.
pub(super) fn clamped(chosen: f32, panel: f32, font: &FontConfig, look: SidebarLook) -> f32 {
    if !panel.is_finite() {
        return chosen.max(MIN);
    }
    let heading = line_height(font) + 2. * look.density.header_padding();
    let footer = line_height(font) + 2. * look.density.footer_padding();
    let row = look.row_height(line_height(font));
    // The split edge, both headings, the spaces footer, and one row in each
    // section: what the two lists keep however tall the lane is.
    let ceiling = (panel - GRIP - 2. * heading - footer - 2. * row).max(MIN);
    chosen.clamp(MIN, ceiling)
}

impl SpaceportWindow {
    /// The space the sections and the lane share: the sidebar's last laid-out
    /// height less the device footer, or `INFINITY` before a frame has measured
    /// it, so a stored lane is not clamped against an invented panel. The
    /// footer is only drawn outside a Rex standalone sidebar, so the panel
    /// subtracts it on the same condition the draw and the drag both use.
    pub(super) fn ambient_lane_panel(&self, rex: bool) -> f32 {
        let height = self.sidebar_height_px.get();
        if height <= 0. {
            return f32::INFINITY;
        }
        let footer = if !rex && self.device_footer_shown() {
            DEVICE_FOOTER_HEIGHT
        } else {
            0.
        };
        (height - footer).max(1.)
    }

    /// Steps the locked lane by `delta` pixels, held to the panel's bounds, and
    /// saves it as a drag does. `rex` is whether this window shows the Rex
    /// standalone sidebar, whose foot has no device footer to subtract.
    pub(super) fn adjust_ambient_lane(&mut self, delta: f32, rex: bool) {
        let look = super::super::layout::for_config(&self.config, self.fill().mark());
        let current = self.sidebar_ambient_lane.unwrap_or(MIN);
        let next = clamped(
            current + delta,
            self.ambient_lane_panel(rex),
            &self.config.sidebar,
            look,
        );
        if self.sidebar_ambient_lane == Some(next) {
            return;
        }
        self.sidebar_ambient_lane = Some(next);
        self.sidebar_ambient_lane_modified = true;
        self.save_chrome();
    }
}

#[cfg(test)]
mod tests;
