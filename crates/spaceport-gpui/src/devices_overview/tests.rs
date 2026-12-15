// ABOUTME: Shares headless Devices overview fixtures and drawing helpers.
// ABOUTME: Registers focused checks for device actions and responsive overview layout.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod add_device;
mod clock;
#[cfg(all(test, unix))]
mod core_agents;
mod core_flag;
mod en_xa;
mod history;
mod metric;
mod model;
mod narrow_layout;
mod page;
mod saved_state;

use crate::{
    SpaceportWindow,
    controls::Command,
    sidebar::layout_tests::{fixture_window, full_draw, snapshot},
    state::ConnectionStatus,
};
use gpui::{Entity, VisualTestContext};
use std::sync::Arc;

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

/// Connected fixture showing workspace `w0` with two working agents.
fn window(cx: &mut gpui::TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut shown = snapshot(40);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        view.live.snapshot = Some(Arc::new(shown));
        view.live.status = ConnectionStatus::Connected;
        *view.endpoints[0].live_mut() = view.live.clone();
        view.endpoints[0].sync_live();
        view
    })
}

fn open(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::DevicesOverview, window, cx);
        })
    });
    draw(cx);
}
