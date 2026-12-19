//! The sidebar's resizable edges: its width on the end edge, the split between
//! the spaces and agents sections, and the locked ambient lane's upper edge.
use super::super::SidebarDrag;
use super::lane;
use crate::i18n::fl;
use crate::{
    SpaceportWindow, config::Theme, direction::Logical, panel_resize::Grip,
    window::chrome_focus::Region,
};
use gpui::{prelude::*, *};

impl SpaceportWindow {
    /// The ambient lane's upper edge: dragged to fix the lane's height, a
    /// double-click to return it to the dynamic gap, and arrows to step it.
    pub(super) fn sidebar_ambient_lane_edge(
        &self,
        theme: &Theme,
        height: f32,
        cx: &mut Context<Self>,
    ) -> Grip {
        let mut band = div()
            .id("sidebar-ambient-lane-resize")
            .debug_selector(|| "sidebar-ambient-lane-resize".into())
            // The band sits on the lane's upper edge, above its own height, so
            // a dynamic lane's zero height still offers a handle above the
            // footer rather than over it.
            .absolute()
            .top(px(-lane::GRIP))
            .left_0()
            .right_0()
            .h(px(lane::GRIP))
            .cursor(CursorStyle::ResizeUpDown)
            .border_b_1()
            .border_color(rgb(theme.active))
            .role(Role::Slider)
            .aria_label(fl!("sidebar-ambient-lane-label"))
            .aria_value(fl!("sidebar-ambient-lane-value", height = height as i64))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.sidebar_ambient_lane_modified = true;
                    if event.click_count == 2 {
                        this.sidebar_drag = None;
                        this.sidebar_ambient_lane = None;
                        this.save_chrome();
                    } else {
                        // The grip is drawn while the lane is dynamic too, so
                        // pressing it locks the lane at the gap the scene is
                        // filling now — the roomiest run the rows leave, what
                        // a locked lane would have been — rather than at the
                        // quiet room, which would read as the press losing the
                        // scene.
                        let measured = this.ambient_occupancy.occupied();
                        let (top, bottom) = measured
                            .map(|seen| {
                                spaceport_sidebar::ambient::roomiest_gap(&seen.bands, seen.height)
                            })
                            .unwrap_or((0., 0.));
                        let locked = (bottom - top).max(height);
                        this.sidebar_ambient_lane = Some(locked.max(lane::MIN));
                        this.sidebar_drag = Some(SidebarDrag::Lane);
                    }
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let delta = match event.keystroke.key.as_str() {
                    "up" => lane::STEP,
                    "down" => -lane::STEP,
                    _ => return,
                };
                #[cfg(any(target_os = "macos", target_os = "linux", test))]
                let rex = cx
                    .try_global::<crate::rex::Monitor>()
                    .is_some_and(crate::rex::Monitor::standalone);
                #[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
                let rex = false;
                this.adjust_ambient_lane(delta, rex);
                cx.stop_propagation();
                cx.notify();
            }));
        // Only the region's own keyboard makes the grip focusable, as it makes
        // every other control a tab stop; a click in the terminal never hands
        // the keyboard here.
        if self.chrome_region == Some(Region::Sidebar) {
            band = band.track_focus(&self.ambient_lane_focus);
        }
        Grip::new(Axis::Vertical, self.chrome_stop(Region::Sidebar, band))
            .dragging(matches!(self.sidebar_drag, Some(SidebarDrag::Lane)))
    }

    /// The line between the spaces and agents sections, dragged to share the
    /// height between them; a double-click shares it evenly again.
    pub(super) fn sidebar_split_edge(&self, theme: &Theme, cx: &mut Context<Self>) -> Grip {
        Grip::new(
            Axis::Vertical,
            div()
                .id("sidebar-split-resize")
                .debug_selector(|| "sidebar-split-resize".into())
                .h(px(6.))
                .flex_none()
                .cursor(CursorStyle::ResizeUpDown)
                .border_t_1()
                .border_color(rgb(theme.active))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.sidebar_split_modified = true;
                        if event.click_count == 2 {
                            this.sidebar_drag = None;
                            this.sidebar_split = None;
                            this.save_chrome();
                        } else {
                            this.sidebar_drag = Some(SidebarDrag::Split);
                        }
                        cx.notify();
                    }),
                ),
        )
        .dragging(matches!(self.sidebar_drag, Some(SidebarDrag::Split)))
    }

    /// The sidebar's end edge, dragged from `width` to resize it; a
    /// double-click returns it to its default width.
    pub(super) fn sidebar_width_edge(&self, width: f32, cx: &mut Context<Self>) -> Grip {
        Grip::new(
            Axis::Horizontal,
            div()
                .id("sidebar-resize")
                .debug_selector(|| "sidebar-resize".into())
                .absolute()
                .inset_e(px(0.))
                .top_0()
                .h_full()
                .w(px(6.))
                .cursor(CursorStyle::ResizeLeftRight)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.sidebar_modified = true;
                        if event.click_count == 2 {
                            this.sidebar_drag = None;
                            this.sidebar_width = None;
                            this.save_sidebar_width();
                        } else {
                            this.sidebar_drag = Some(SidebarDrag::Width {
                                start: f32::from(event.position.x),
                                width,
                            });
                        }
                        cx.notify();
                    }),
                ),
        )
        .dragging(matches!(self.sidebar_drag, Some(SidebarDrag::Width { .. })))
    }
}
