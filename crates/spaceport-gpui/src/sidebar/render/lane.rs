//! The locked ambient lane at the panel's foot: its height, the grip dragged to
//! set it, and the panel it is measured against.
//!
//! When the user locks a lane, the sections above it share the rest of the
//! panel by the split and scroll inside their share; the lane keeps the height
//! the user dragged. A lane is never shorter than the quiet room a study fades
//! to its floor alone at, never taller than [`MAX`], and never so tall that either
//! section loses its heading and one row. It takes no height while no scene draws.

use super::super::{DEVICE_FOOTER_HEIGHT, SidebarDrag, layout::SidebarLook, line_height};
use crate::SpaceportWindow;
use crate::config::FontConfig;
use gpui::{prelude::*, *};
use spaceport_sidebar::ambient::stage::QUIET_ROOM;

/// The narrowest a locked lane is drawn: the quiet room a study fades to its
/// floor alone at.
pub(super) const MIN: f32 = QUIET_ROOM;
/// The tallest a locked lane is drawn, however tall the panel: past this the
/// scene takes room the lists need more.
pub(super) const MAX: f32 = 400.;
/// How far the pointer moves with the grip pressed before the press is a drag.
const SLOP: f32 = 4.;
/// How far one keyboard arrow steps a locked lane.
pub(super) const STEP: f32 = 16.;
/// The thickness of the lane's grip, and of the split edge above the lane.
pub(super) const GRIP: f32 = 6.;

/// `chosen` held between [`MIN`] and [`MAX`], or less where a `panel`-tall panel
/// above the device footer needs it to leave both sections their heading and one
/// row. A panel not measured yet is `INFINITY`.
pub(super) fn clamped(chosen: f32, panel: f32, font: &FontConfig, look: SidebarLook) -> f32 {
    let heading = line_height(font) + 2. * look.density.header_padding();
    let footer = line_height(font) + 2. * look.density.footer_padding();
    let row = look.row_height(line_height(font));
    // The split edge, both headings, the spaces footer, and one row in each
    // section: what the two lists keep however tall the lane is.
    let ceiling = (panel - GRIP - 2. * heading - footer - 2. * row).clamp(MIN, MAX);
    chosen.clamp(MIN, ceiling)
}

impl SpaceportWindow {
    /// The height the locked lane takes from the sections this frame: `None`
    /// while it is dynamic, and while no scene draws to fill it.
    fn ambient_lane_height(&self, rex: bool) -> Option<f32> {
        let chosen = self
            .sidebar_ambient_lane
            .filter(|_| self.ambient_layer_shown())?;
        Some(self.fitted_lane(chosen, rex))
    }

    /// `chosen` held to what this window's panel and rows allow.
    fn fitted_lane(&self, chosen: f32, rex: bool) -> f32 {
        let look = super::super::layout::for_config(&self.config, self.fill().mark());
        clamped(
            chosen,
            self.ambient_lane_panel(rex),
            &self.config.sidebar,
            look,
        )
    }

    /// The lane under the sections with the grip on its upper edge, or nothing
    /// while no scene draws. A dynamic lane is its grip alone.
    pub(super) fn sidebar_ambient_lane_body(
        &self,
        rex: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.ambient_layer_shown() {
            return None;
        }
        let lane = self.ambient_lane_height(rex);
        let body = div()
            .debug_selector(|| "sidebar-ambient-lane".into())
            .relative()
            .flex_none()
            .w_full()
            .h(px(lane.unwrap_or(0.)))
            .child(self.sidebar_ambient_lane_edge(&self.theme, lane.unwrap_or(MIN), cx));
        Some(match lane {
            Some(_) => self.measured_lane(body).into_any_element(),
            None => body.into_any_element(),
        })
    }

    /// Puts the divider between the sections under the pointer at `y`, in the
    /// room the footer and the locked lane leave them inside `bounds`.
    pub(super) fn drag_sidebar_split(&mut self, y: Pixels, bounds: Bounds<Pixels>, rex: bool) {
        let lane = self.ambient_lane_height(rex).unwrap_or(0.);
        let shared = (self.above_footer(bounds.size.height.into(), rex) - GRIP - lane).max(1.);
        let top = f32::from(y - bounds.origin.y) - GRIP / 2.;
        self.sidebar_split = Some((top / shared).clamp(0.1, 0.9));
    }

    /// Puts the middle of the lane's grip under the pointer at `y`, once it has
    /// left where it was `pressed`. The lane's foot is the panel's foot, so its
    /// height is what lies below the grip. A lane that was dynamic starts at
    /// [`MIN`] and waits there until the pointer is above it.
    pub(super) fn drag_ambient_lane(
        &mut self,
        pressed: Option<f32>,
        y: Pixels,
        bounds: Bounds<Pixels>,
        rex: bool,
    ) {
        if pressed.is_some_and(|from| (f32::from(y) - from).abs() < SLOP) {
            return;
        }
        self.sidebar_drag = Some(SidebarDrag::Lane { pressed: None });
        let panel = self.above_footer(bounds.size.height.into(), rex);
        let chosen = panel - f32::from(y - bounds.origin.y) - GRIP / 2.;
        self.sidebar_ambient_lane = Some(self.fitted_lane(chosen, rex));
        self.sidebar_ambient_lane_modified = true;
    }

    /// The space the sections and the lane share: the sidebar's last laid-out
    /// height less the device footer, or `INFINITY` before a frame has measured
    /// it, so a stored lane is not clamped against an invented panel.
    fn ambient_lane_panel(&self, rex: bool) -> f32 {
        let height = self.sidebar_height_px.get();
        if height <= 0. {
            return f32::INFINITY;
        }
        self.above_footer(height, rex)
    }

    /// What a `height`-tall sidebar holds above its device footer, which a Rex
    /// standalone sidebar does not draw.
    fn above_footer(&self, height: f32, rex: bool) -> f32 {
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
    pub(in crate::sidebar) fn adjust_ambient_lane(&mut self, delta: f32, rex: bool) {
        // A stored height may be past what is drawn, so the step starts from the
        // height on screen.
        let current = self.fitted_lane(self.sidebar_ambient_lane.unwrap_or(MIN), rex);
        let next = self.fitted_lane(current + delta, rex);
        if self.sidebar_ambient_lane.is_some() && next == current {
            return;
        }
        self.sidebar_ambient_lane = Some(next);
        self.sidebar_ambient_lane_modified = true;
        self.save_chrome();
    }
}

#[cfg(test)]
mod tests;
