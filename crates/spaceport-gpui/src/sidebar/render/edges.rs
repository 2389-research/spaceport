//! The sidebar's resizable edges: its width on the end edge, the split between
//! the spaces and agents sections, and the ambient lane at the panel's foot.
use super::super::{
    AMBIENT_LANE_MAX, AMBIENT_LANE_MIN, AMBIENT_LANE_PAGE, AMBIENT_LANE_STEP, SidebarDrag,
};
use crate::{SpaceportWindow, config::Theme, direction::Logical, i18n::fl, panel_resize::Grip};
use gpui::{prelude::*, *};

impl SpaceportWindow {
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

    /// The ambient lane's upper edge, dragged to lock the scene's height at the
    /// panel's foot; the arrows move the edge when the grip holds the keyboard,
    /// and a double-click returns the lane to the dynamic one. A `lane` is
    /// `None` while the lane is dynamic, where the grip floats over the panel's
    /// foot instead of taking a row of it, so the rows lay out as they do with
    /// no lane at all.
    pub(super) fn sidebar_ambient_lane_edge(
        &self,
        theme: &Theme,
        lane: Option<f32>,
        footer: f32,
        cx: &mut Context<Self>,
    ) -> Grip {
        let dragging = matches!(self.sidebar_drag, Some(SidebarDrag::Lane));
        Grip::new(
            Axis::Vertical,
            div()
                .id("sidebar-ambient-lane-resize")
                .debug_selector(|| "sidebar-ambient-lane-resize".into())
                .h(px(6.))
                .cursor(CursorStyle::ResizeUpDown)
                .track_focus(&self.sidebar_lane_focus)
                // The lane is a separator the keyboard adjusts, and accesskit
                // has no separator role: a slider oriented down the panel is
                // what a reader hears it as, with the height it stands at.
                .role(Role::Slider)
                .aria_label(fl!("sidebar-ambient-lane-label"))
                .aria_orientation(Orientation::Vertical)
                .aria_min_numeric_value(f64::from(AMBIENT_LANE_MIN))
                .aria_max_numeric_value(f64::from(AMBIENT_LANE_MAX))
                // A dynamic lane has no height of its own to announce.
                .when_some(lane, |band, lane| band.aria_numeric_value(f64::from(lane)))
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                    let step = match event.keystroke.key.as_str() {
                        "up" => AMBIENT_LANE_STEP,
                        "down" => -AMBIENT_LANE_STEP,
                        "pageup" => AMBIENT_LANE_PAGE,
                        "pagedown" => -AMBIENT_LANE_PAGE,
                        _ => return,
                    };
                    cx.stop_propagation();
                    this.step_ambient_lane(step);
                    this.save_chrome();
                    cx.notify();
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        window.focus(&this.sidebar_lane_focus, cx);
                        this.sidebar_ambient_lane_modified = true;
                        if event.click_count == 2 {
                            this.sidebar_drag = None;
                            this.sidebar_ambient_lane = None;
                            this.save_chrome();
                        } else {
                            this.sidebar_drag = Some(SidebarDrag::Lane);
                        }
                        cx.notify();
                    }),
                )
                // A locked lane takes its row between the agents section and
                // the lane, and gives way on a panel too short for it rather
                // than pushing the footer off.
                .when(lane.is_some(), |band| {
                    band.flex_shrink_1()
                        .border_t_1()
                        .border_color(rgb(theme.active))
                })
                .when(lane.is_none(), |band| {
                    band.absolute().bottom(px(footer)).left_0().right_0()
                }),
        )
        .dragging(dragging)
    }

    /// Moves the ambient lane's upper edge by `step` pixels, with the keyboard:
    /// a step up locks a dynamic lane at its floor, a step down leaves it
    /// dynamic, and a locked lane holds between the room a scene goes quiet at
    /// and the mocks' own cap.
    pub(super) fn step_ambient_lane(&mut self, step: f32) {
        self.sidebar_ambient_lane_modified = true;
        self.sidebar_ambient_lane = match self.sidebar_ambient_lane {
            None => (step > 0.).then_some(AMBIENT_LANE_MIN),
            Some(lane) => Some((lane + step).clamp(AMBIENT_LANE_MIN, AMBIENT_LANE_MAX)),
        };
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
