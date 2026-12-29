// ABOUTME: Shares paint probes and private window fixtures for layout verification.
// ABOUTME: Keeps Core-enabled fixtures explicit and ordinary fixtures disabled by default.
//! Paint-phase probes shared by the headless layout and native full-window tests.
//! Headless NoopTextSystem ignores font-run lengths, so only the native smoke
//! test can catch GPUI's stale truncation runs. Keep headless checks for geometry.
#![allow(clippy::unwrap_used)]
use crate::SpaceportWindow;
#[cfg(test)]
use crate::{LiveState, WheelAccumulator};
use anyhow::{Context as _, Result, ensure};
use gpui::{
    App, Bounds, ElementId, Global, GlobalElementId, InspectorElementId, LayoutId, Pixels,
    SharedString, TextLayout, Window, prelude::*, px,
};
#[cfg(test)]
use gpui::{ArenaClearNeeded, Context, Entity, Modifiers, Task, point, size};
use spaceport_client::protocol::*;
#[cfg(test)]
use spaceport_client::{ConnectOptions, ConnectTarget};
#[cfg(test)]
use std::sync::Arc;

#[cfg(test)]
mod agent_entry;
#[cfg(test)]
mod agent_menu;
#[cfg(test)]
mod agent_rows;
#[cfg(test)]
mod agent_sections;
#[cfg(test)]
mod agents_header;
#[cfg(test)]
mod ambient_lane;
#[cfg(test)]
mod ambient_lane_sizing;
#[cfg(test)]
mod compact_agent_names;
#[cfg(test)]
mod compact_status;
#[cfg(test)]
mod configured_rows;
#[cfg(test)]
mod core_groups;
#[cfg(test)]
mod device_footer;
#[cfg(test)]
mod device_footer_setting;
#[cfg(test)]
mod device_multi_select;
#[cfg(test)]
mod device_sessions_unfold;
#[cfg(test)]
mod device_tag_groups;
#[cfg(test)]
mod devices_layout;
#[cfg(test)]
mod group_folds;
#[cfg(test)]
#[cfg(test)]
mod host_agents;
#[cfg(test)]
mod host_groups;
#[cfg(test)]
mod host_load;
#[cfg(test)]
mod host_nesting;
#[cfg(test)]
mod host_origin;
#[cfg(test)]
mod host_wash;
#[cfg(test)]
mod idle_age;
#[cfg(test)]
mod idle_row_labels;
#[cfg(test)]
mod layouts;
#[cfg(test)]
mod listening_ports;
#[cfg(test)]
#[cfg(test)]
mod mark_sizes;
#[cfg(test)]
#[cfg(test)]
mod mutes;
#[cfg(test)]
mod nested_agents;
#[cfg(test)]
#[cfg(test)]
mod palette;
#[cfg(test)]
mod palette_header;
#[cfg(test)]
mod pane_names;
#[cfg(test)]
mod picker_scroll;
#[cfg(test)]
mod plain_folder_icon;
#[cfg(test)]
mod probe_bar;
#[cfg(test)]
mod probe_failure;
#[cfg(test)]
mod probe_resized;
#[cfg(test)]
mod probe_scale;
#[cfg(test)]
mod probes;
#[cfg(test)]
mod quiet_agents;
#[cfg(test)]
mod repository_icons;
#[cfg(test)]
mod resize_grip;
#[cfg(test)]
mod rex;
#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
mod rex_inbox;
#[cfg(test)]
mod row_drag;
#[cfg(test)]
mod rtl_layouts;
#[cfg(test)]
mod search;
#[cfg(test)]
mod selection_scroll;
#[cfg(test)]
mod short_list_scroll;
#[cfg(test)]
mod sidebar_cache;
#[cfg(test)]
mod spacing_overrides;
#[cfg(test)]
mod split_pane;
#[cfg(test)]
mod status_bar;
#[cfg(test)]
mod status_icons;
#[cfg(test)]
mod sticky_hosts;
#[cfg(test)]
mod superset_badges;
#[cfg(test)]
mod superset_dots;
#[cfg(test)]
mod text_width;
#[cfg(test)]
mod workspace_click_hover;
#[cfg(test)]
mod workspace_disclosure;
#[cfg(test)]
mod workspace_double_click;
#[cfg(test)]
mod workspace_menu;
#[cfg(test)]
mod workspace_menu_name;
#[cfg(test)]
mod worktree_identity;
#[cfg(test)]
mod worktree_note_trunk;
#[cfg(test)]
mod worktree_notes;
#[cfg(test)]
mod worktree_rows;

#[derive(Default)]
struct TextProbes(std::collections::BTreeMap<String, (Bounds<Pixels>, String, Pixels)>);
impl Global for TextProbes {}

#[derive(Default)]
pub(crate) struct PaintedProbes(
    pub std::collections::BTreeMap<String, PaintedText>,
    Option<anyhow::Error>,
);
impl Global for PaintedProbes {}

impl PaintedProbes {
    fn record(&mut self, text: String, result: Result<PaintedText>) {
        match result {
            Ok(probe) => {
                self.0.entry(text).or_insert(probe);
            }
            Err(error) if self.1.is_none() => {
                let error = error.context(format!("native paint probe {text:?}"));
                eprintln!("SIDEBAR native paint FAIL: {error:#}");
                self.1 = Some(error);
            }
            Err(_) => {}
        }
    }

    // Retain the first failure even when a later frame clears the paint cache.
    // The smoke driver consumes it before reporting success, outside paint/FFI.
    pub(crate) fn check(&mut self) -> Result<()> {
        self.1.take().map_or(Ok(()), Err)
    }
}

#[derive(Default)]
pub(crate) struct VerifyChildGeometry(pub bool);
impl Global for VerifyChildGeometry {}

/// Holds the child rows to the default sidebar's column however wide the frame
/// laid them out, so a correctly painted child row fails the probe. Only the
/// native probe-failure fixture sets it: that run exists to prove a failed probe
/// reports and exits nonzero instead of aborting, and it needs a failure it can
/// ask for — a legitimately narrow sidebar is painted correctly, so the failing
/// frame has to come from the expectation. [`VerifyChildGeometry`] alone cannot
/// provide one now that the probe reads the width each frame measured.
#[derive(Default)]
pub(crate) struct ExpectDefaultChildColumn(pub bool);
impl Global for ExpectDefaultChildColumn {}

#[derive(Debug)]
#[cfg_attr(not(feature = "integration-test"), allow(dead_code))]
pub(crate) struct PaintedText {
    pub bounds: Bounds<Pixels>,
    pub mask: Bounds<Pixels>,
    pub cached: String,
    pub glyph_text: String,
    pub width: Pixels,
    pub clipped: bool,
}

// Delegate every phase to the production SharedString element. Native checks
// inspect the glyph stream used by paint, not just the cached backing string.
pub(crate) struct ProbeText(pub SharedString);

impl Element for ProbeText {
    type RequestLayoutState = TextLayout;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, TextLayout) {
        self.0.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut TextLayout,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.prepaint(id, inspector_id, bounds, state, window, cx);
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut TextLayout,
        prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0
            .paint(id, inspector_id, bounds, state, prepaint, window, cx);
        let Some(line) = state.line_layout_for_index(0) else {
            if cx.has_global::<PaintedProbes>() {
                cx.default_global::<PaintedProbes>().record(
                    self.0.to_string(),
                    Err(anyhow::anyhow!("missing first text line")),
                );
            }
            return;
        };
        let width = line.unwrapped_layout.width;
        cx.default_global::<TextProbes>().0.insert(
            self.0.to_string(),
            (state.bounds(), state.wrapped_text(), width),
        );
        if !cx.has_global::<PaintedProbes>() {
            return;
        }
        let result = self.inspect(bounds, state, window, cx);
        cx.default_global::<PaintedProbes>()
            .record(self.0.to_string(), result);
    }
}

impl ProbeText {
    fn inspect(
        &self,
        bounds: Bounds<Pixels>,
        state: &TextLayout,
        window: &mut Window,
        cx: &mut App,
    ) -> Result<PaintedText> {
        // Inspect the actual native glyph stream consumed by WrappedLine::paint.
        // Its backing string can be longer than the shaped font runs (GPUI 0.2.2).
        let line = state
            .line_layout_for_index(0)
            .context("missing first text line")?;
        let layout = &line.unwrapped_layout;
        let text = state.text();
        let mask = window.content_mask().bounds;
        let mut glyph_text = String::new();
        let mut clipped = !line.wrap_boundaries.is_empty();
        let baseline = bounds.origin.y
            + (state.line_height() - layout.ascent - layout.descent) / 2.
            + layout.ascent;
        for run in &layout.runs {
            for glyph in &run.glyphs {
                let ch = text
                    .get(glyph.index..)
                    .and_then(|text| text.chars().next())
                    .with_context(|| format!("invalid glyph source index {}", glyph.index))?;
                // Fluent isolation marks have no ink or independently shaped glyph.
                // Keep them in the source text; inspect only visible glyphs here.
                if matches!(ch, '\u{2068}' | '\u{2069}') {
                    continue;
                }
                let ink = cx
                    .text_system()
                    .typographic_bounds(run.font_id, layout.font_size, ch)?;
                let left = bounds.origin.x + glyph.position.x + ink.origin.x;
                let right = left + ink.size.width;
                let top = baseline + glyph.position.y - ink.bottom();
                let bottom = top + ink.size.height;
                if ink.size.width > px(0.) && ink.size.height > px(0.) {
                    clipped |= left < mask.left()
                        || right > mask.right()
                        || top < mask.top()
                        || bottom > mask.bottom();
                }
                // A second fontconfig query can name a different face than the
                // painted run's cascade resolved (Linux font config is not
                // deterministic between queries), so demanding two queries name
                // the same glyph ID tested the host font config, not the paint.
                // The painted run's own ink stays checkable: whitespace is
                // legitimately inkless, but an ink box a million pixels wide is
                // a shaped-not-painted defect.
                let ink = cx
                    .text_system()
                    .typographic_bounds(run.font_id, layout.font_size, ch)?;
                ensure!(
                    ink.size.width < px(1e6),
                    "painted glyph for {ch:?} has out-of-range ink: {ink:?}"
                );
                glyph_text.push(ch);
            }
        }
        let probe = PaintedText {
            bounds,
            mask,
            cached: state.wrapped_text(),
            glyph_text,
            width: layout.width,
            clipped,
        };
        // These extra fixture rows leave the original smoke/performance labels
        // untouched. Check their native glyphs whenever the whole row is visible.
        if cx.default_global::<VerifyChildGeometry>().0
            && matches!(
                self.0.as_ref(),
                "sidebar-child" | "sidebar-child-with-a-long-readable-branch-name"
            )
            && bounds.top() >= mask.top()
            && bounds.bottom() <= mask.bottom()
        {
            // The column the row was laid out at comes from this frame's own
            // panel width, so a frame painted while the sidebar is resized, or
            // at a width the user chose, is held to what it measured. The
            // probe-failure fixture asks for the default column instead.
            let fixed = cx.default_global::<ExpectDefaultChildColumn>().0;
            let Some((mode, panel, bar)) = window.root::<SpaceportWindow>().flatten().map(|view| {
                let view = view.read(cx);
                let measured = super::sidebar_width(
                    view.sidebar_width,
                    f32::from(window.viewport_size().width),
                );
                let panel = if fixed {
                    super::SIDEBAR_WIDTH
                } else {
                    measured
                };
                // The activity bar, when shown, puts the sidebar beside it.
                let bar = if view.activity_bar_shown() {
                    super::activity::BAR_WIDTH
                } else {
                    0.
                };
                (view.config.layout.mode, panel, bar)
            }) else {
                // No window view to measure the panel with, so nothing to hold
                // the row to.
                return Ok(probe);
            };
            probe.verify_child(&self.0, mode, panel, bar, window.scale_factor())?;
            eprintln!("SIDEBAR child verified: {}", probe.glyph_text);
        }
        Ok(probe)
    }
}

/// Whether a painted edge or width is within one device pixel of its logical
/// value. Layout snaps edges to device pixels (`scale` per logical pixel), so
/// at a fractional scale such as Windows' default 150% a column may land a
/// fraction of a logical pixel from where it was laid out.
pub(crate) fn within_device_pixel(actual: Pixels, expected: Pixels, scale: f32) -> bool {
    (actual - expected).abs() < px(1. / scale.max(1.))
}

impl PaintedText {
    /// `panel` is the sidebar's width in the frame that painted the row, `bar`
    /// the width of the activity bar left of it, if any, and `scale` the
    /// window's device pixels per logical pixel; see [`within_device_pixel`].
    fn verify_child(
        &self,
        input: &str,
        mode: crate::config::LayoutMode,
        panel: f32,
        bar: f32,
        scale: f32,
    ) -> Result<()> {
        let near = |actual, expected| within_device_pixel(actual, expected, scale);
        let look = super::layout::for_mode(mode);
        let layout = look.density;
        // Menu labels share text keys, and retained paint probes can still
        // describe the previous layout. Compute the sidebar column directly.
        // The child row draws no fold chevron, so its label also takes the
        // chevron's column.
        let left =
            px(bar + look.content_x() + layout.child_indent() + super::STATUS_WIDTH + layout.gap());
        // A worktree group's member draws no chevron, so its name also
        // takes the arrow column.
        let width = px(look.content_width(panel)
            - super::STATUS_WIDTH
            - layout.gap()
            - layout.child_indent());
        ensure!(
            near(self.bounds.left(), left),
            "child label left: actual {:?}, expected {left:?}",
            self.bounds.left()
        );
        ensure!(
            near(self.bounds.size.width, width),
            "child label width: actual {:?}, expected {width:?}",
            self.bounds.size.width
        );
        ensure!(
            within_device_pixel(self.mask.size.width, self.bounds.size.width, scale,),
            "child mask width: actual {:?}, expected {:?}",
            self.mask.size.width,
            self.bounds.size.width
        );
        ensure!(
            self.glyph_text == self.cached,
            "child glyphs {:?} differ from cached text {:?}",
            self.glyph_text,
            self.cached
        );
        ensure!(!self.clipped, "child glyphs clipped: {}", self.glyph_text);
        // A panel narrower than the label keeps the longest prefix that fits,
        // ending in an ellipsis; a wide one paints the whole label.
        let painted = self.glyph_text.trim_end_matches('\u{2026}');
        ensure!(
            input.starts_with(painted)
                && (painted == input || self.glyph_text.ends_with('\u{2026}')),
            "child label {input:?} painted as {:?}",
            self.glyph_text
        );
        if painted != input {
            // GPUI keeps the longest prefix that fits beside the ellipsis
            // and drops the glyph that would not, so a correct truncation
            // can fall one glyph plus the ellipsis short. Segoe UI on Windows
            // leaves 13px where macOS's system font left under 12.
            ensure!(
                self.width > self.bounds.size.width - px(16.),
                "child glyph width {:?} did not fill label width {:?}",
                self.width,
                self.bounds.size.width
            );
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) struct SidebarFixture(pub(crate) Entity<SpaceportWindow>);

#[cfg(test)]
impl Render for SidebarFixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

pub(crate) const REPO_KEY: &str = if cfg!(windows) {
    "C:/fixture/agent-launcher/.git"
} else {
    "/fixture/agent-launcher/.git"
};

/// One host a layout test's window lists beside the fixture's own: `id` keys
/// it, `label` is what its rows say, and `target` names the daemon it would
/// dial, which no test opens. Every host these tests add is made here, so what
/// a host is made of is written once.
#[cfg(test)]
pub(crate) fn layout_host(
    id: impl Into<String>,
    label: impl Into<String>,
    target: ConnectTarget,
) -> crate::endpoint::Endpoint {
    crate::endpoint::Endpoint::new(id.into(), label.into(), target, true)
}

/// The target a layout test's host dials when the test is about the sidebar and
/// not about where the host is.
#[cfg(test)]
pub(crate) fn ssh(host: &str) -> ConnectTarget {
    ConnectTarget::Ssh {
        target: host.into(),
        session: "default".into(),
    }
}

pub(crate) fn snapshot(workspace_count: usize) -> ClientShellSnapshot {
    snapshot_with_repo_key(workspace_count, REPO_KEY)
}

fn snapshot_with_repo_key(workspace_count: usize, repo_key: &str) -> ClientShellSnapshot {
    serde_json::from_value(serde_json::json!({
        "boot_id": "layout-test", "revision": 1,
        "update_install_command": "", "latest_release_notes_available": false,
        "integration_updates_available": false, "worktree_directory": "",
        "tab_bar_right": [], "tab_bar_right_separator": "", "agent_order": [],
        // A workspace always has at least one tab; two here so the agents panel
        // has a tab label to show, as it does against a live daemon.
        "tabs": (0..2).map(|i| serde_json::json!({
            "tab_id": format!("t{i}"), "workspace_id": "w0", "number": i + 1,
            "label": format!("tab {}", i + 1), "custom_label": false,
            "zoomed": false, "focused": i == 0, "agent_status": "working"
        })).collect::<Vec<_>>(),
        "panes": [], "commands": [],
        "workspaces": (0..workspace_count).map(|i| serde_json::json!({
            "workspace_id": format!("w{i}"), "active_tab_id": "t0",
            // The main checkout's shell stands in its repository, as Herdr opens it.
            "new_workspace_cwd": if i == 3 { repo_key.trim_end_matches("/.git") } else { "/tmp" },
            "number": i + 1,
            "label": match i { 0 => "herdr", 1 => "herdr-gpui-sidebar-rendering-regression-investigation", 3..=5 => "agent-launcher", _ => "another workspace" },
            "custom_label": false,
            "branch": match i { 0 => "main", 2 => "1256789", 3 => "develop", 4 => "worktree/sidebar-child", 5 => "worktree/sidebar-child-with-a-long-readable-branch-name", _ => "fix/sidebar-label-width-and-overflow-regression" },
            "worktree": if (3..=5).contains(&i) { serde_json::json!({
                "key": repo_key, "label": "agent-launcher", "is_linked_worktree": i != 3
            }) } else { serde_json::Value::Null },
            "tokens": [], "focused": i == 0, "agent_status": "working"
        })).collect::<Vec<_>>(),
        "agents": (["review", "Investigate sidebar rendering and verify long agent labels"].into_iter().enumerate().map(|(i, name)| serde_json::json!({
            "pane_id": format!("p{i}"), "workspace_id": if i == 0 { "w0" } else { "w1" },
            "tab_id": if i == 0 { "t0" } else { "none" },
            "name": name, "display_agent": if i == 0 { "Claude Code" } else { "agent" }, "agent": "claude",
            "agent_status": "working", "state_change_seq": 0, "state_labels": [],
            "tokens": [], "focused": false
        })).collect::<Vec<_>>())
    })).unwrap()
}

/// A frame that renders every view. The sidebar is a cached view, which GPUI
/// replays without recording debug bounds; these tests measure layout, so each
/// of their frames is a full one, as every frame was before the cache.
#[cfg(test)]
pub(crate) fn full_draw(window: &mut Window, cx: &mut App) -> ArenaClearNeeded {
    window.refresh();
    window.draw(cx)
}

/// Lets `frames` display frames pass, `step` apart: each advances the clock,
/// runs the frame callbacks a moving mark waits on, and draws what they
/// invalidated, as the platform would.
#[cfg(test)]
pub(crate) fn run_frames(
    cx: &mut gpui::VisualTestContext,
    frames: usize,
    step: std::time::Duration,
) {
    for _ in 0..frames {
        cx.executor().advance_clock(step);
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
}

#[cfg(test)]
#[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 194 lines")]
pub(crate) fn fixture_window(
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) -> SpaceportWindow {
    let ambient_view = {
        let weak = cx.weak_entity();
        cx.new(|_| crate::sidebar::AmbientView::new(weak))
    };
    let sidebar_view = {
        let weak = cx.weak_entity();
        cx.new(|_| {
            crate::sidebar::SidebarView::new(
                weak,
                ambient_view.downgrade(),
                super::agents::Indicators::new(
                    None,
                    crate::config::StatusIcons::default(),
                    false,
                    false,
                    &crate::config::Theme::default(),
                ),
            )
        })
    };
    let hosts = vec![cx.entity_id(), sidebar_view.entity_id()];
    let mark_layer = cx.new(|cx| crate::mark_layer::MarkLayer::new(window, hosts, cx));
    let window_id = window.window_handle().window_id();
    // A device no window draws is drawn by this one, as a window opening
    // claims it; see `SpaceportWindow::new`.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    if crate::rex::Monitor::present(cx) {
        crate::rex::Monitor::current_mut(cx).claim_unheld(window_id);
    }
    let focus = cx.focus_handle();
    let terminal_focus = SpaceportWindow::leave_region_with_terminal(&focus, window, cx);
    SpaceportWindow {
        _terminal_focus: terminal_focus,
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        _rex_give_back: SpaceportWindow::give_back_moved_rex(window_id, cx),
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        _rex_surface: SpaceportWindow::release_rex_surface(cx),
        about: Default::default(),
        about_frame: cx.new(|_| crate::about::FrameView::new()),
        about_since: None,
        chrome_region: None,
        chats: Default::default(),
        sound: Default::default(),
        speech: Default::default(),
        speech_wait: None,
        bell: Default::default(),
        blink_asked: Default::default(),
        briefing_draft: Default::default(),
        briefing_return: Default::default(),
        briefing_surface: None,
        daemon_text: Default::default(),
        #[cfg(feature = "integration-test")]
        navigations: Default::default(),
        window_id,
        wsl_paste: None,
        selection: None,
        selection_follow: Default::default(),
        find: None,
        copy_mode: None,
        core_fallback: None,
        core_terminals: crate::core_terminals::CoreTerminals::new(crate::core_feature::enabled(cx)),
        find_memory: Default::default(),
        flash: None,
        flash_motion: Default::default(),
        configured_terminal_size: crate::config::Config::default().terminal.size,
        group_pictures: Default::default(),
        group_terminals: Default::default(),
        gui_config_diagnostic: Default::default(),
        host_load: Default::default(),
        icon_font_notice: Default::default(),
        // Keep the original geometry fixture explicit; density-switching tests
        // above exercise all three modes independently of the default.
        config: crate::config::Config {
            layout: spaceport_settings::Layout {
                mode: crate::config::LayoutMode::from(crate::config::Density::Comfortable),
            },
            // The plain sidebar, at the window's edge; the activity bar's
            // tests turn the bar on.
            sidebar_style: spaceport_settings::SidebarStyle {
                activity_bar: false,
                ..Default::default()
            },
            // Disable window controls so the menu bar's movable handler doesn't
            // consume mouse events that tests expect to bubble.
            show_window_controls: false,
            ..Default::default()
        },
        theme: Default::default(),
        theme_light: crate::app::light_appearance(cx),
        config_load: None,
        config_watch: None,
        config_load_revision: 0,
        pending_preference: None,
        notice_overflow: Default::default(),
        overview: Default::default(),
        viewport_width: 0.,
        network_quality_seen: 0,
        devices_overview: Default::default(),
        port_forwards: Default::default(),
        preference_overrides: None,
        listening_ports: Default::default(),
        sidebar_visible: true,
        sidebar_start_pending: true,
        status_bar_visible: true,
        zen: Default::default(),
        device_filter: Default::default(),
        device_tag_filter: None,
        device_tag_folds: Default::default(),
        device_tags: Default::default(),
        endpoints: vec![crate::endpoint::Endpoint::new(
            crate::endpoint::LOCAL.into(),
            "Local".into(),
            ConnectTarget::Socket("/unused-layout-test.sock".into()),
            true,
        )],
        selected_endpoint: 0,
        selection_epoch: 0,
        catalog: crate::endpoint::Catalog::new(&ConnectTarget::Socket(
            "/unused-layout-test.sock".into(),
        )),
        sessions: Default::default(),
        sessions_anchor: Default::default(),
        pending_navigation: None,
        arrival: None,
        strip_navigation_fits: true,
        pending_toast: None,
        toast_motion: Default::default(),
        toasts_hidden: false,
        pending_releases: Vec::new(),
        selected_generation: 0,
        live: LiveState {
            snapshot: Some(Arc::new(snapshot(40))),
            ..LiveState::default()
        },
        focus,
        options: ConnectOptions::default(),
        last_queued_options: None,
        pending_resize: None,
        last_input: None,
        last_pointer: None,
        active: false,
        activity: Default::default(),
        sent_focus: None,
        bounds: Bounds::default(),
        title: crate::WINDOW_TITLE.to_owned(),
        cell_width: 9.,
        hovered_terminal_link: false,
        pressed_terminal_link: None,
        links: Default::default(),
        terminal_mouse: None,
        scrollbar_drag: None,
        split_drag: None,
        split_cursor: None,
        pending_images: Vec::new(),
        pending_input: Default::default(),
        held_keys: Default::default(),
        // No AppKit event to read; a test that needs one supplies its own.
        key_press: || None,
        key_layout: |_| None,
        keymap: Default::default(),
        file_transfer: Default::default(),
        presentation: Default::default(),
        wake: crate::endpoint::WakeClock::new(
            std::time::Instant::now(),
            std::time::SystemTime::now(),
            Default::default(),
        ),
        painter: Default::default(),
        backdrop: Default::default(),
        device_themes: Default::default(),
        regions: Vec::new(),
        mark_layer,
        marked: String::new(),
        marked_selection: None,
        hover: None,
        hover_scrolled: None,
        hover_menu: None,
        notices: Default::default(),
        menu: crate::menu::MenuState::new(cx),
        settings: Default::default(),
        integrations: Default::default(),
        version_notice_shown: false,
        wheel: WheelAccumulator::default(),
        sidebar_width: None,
        sidebar_workspaces_expanded: true,
        sidebar_ambient_lane: None,
        sidebar_ambient_lane_modified: false,
        sidebar_drag: None,
        sidebar_height_px: Default::default(),
        workspace_drag: None,
        device_drag: None,
        device_order: Vec::new(),
        tab_cards: Default::default(),
        tab_drag: None,
        sidebar_split: None,
        sidebar_split_modified: false,
        sidebar_preferences: None,
        sidebar_modified: false,
        agent_section_folds: [super::AgentSection::Quiet].into(),
        agent_sort: Default::default(),
        agent_sort_modified: false,
        ambient_occupancy: spaceport_sidebar::ambient::Occupancy::new(),
        ambient_lane_focus: cx.focus_handle(),
        ambient_view,
        identity: Default::default(),
        #[cfg(feature = "integration-test")]
        input_probe: crate::smoke::InputProbe::default(),
        sidebar_scroll: Default::default(),
        sidebar_revealed: Default::default(),
        sidebar_pin_reveal: Default::default(),
        sidebar_nested_reveal: Default::default(),
        sidebar_folded: Default::default(),
        sidebar_search: crate::sidebar::SidebarSearch::new(cx),
        sidebar_slide: Default::default(),
        _poll: Task::ready(()),
        _activation: cx.observe_window_activation(window, |_, _, _| {}),
        _window_closed: SpaceportWindow::give_back_torn_tabs(cx),
        _appearance: cx.observe_window_appearance(window, |this, _, cx| {
            this.apply_shared_theme(cx);
            cx.notify();
        }),
        sidebar_view,
        surface_signal: cx.new(|_| crate::window::SurfaceSignal),
        _sidebar_invalidation: SpaceportWindow::invalidate_sidebar(cx),
        _host_theme: SpaceportWindow::observe_host_theme(cx),
        _notification_mutes: SpaceportWindow::observe_notification_mutes(cx),
        _about_music: SpaceportWindow::observe_about_music(cx),
        about_music: crate::about::Music::new(),
        browser: crate::browser::new_browser(cx),
        _browser_tabs: cx.observe_global::<crate::browser::Store>(|_, cx| cx.notify()),
        _device_tags: cx.observe_global::<crate::device_tags::DeviceTags>(|_, cx| cx.notify()),
        _worktree_notes: SpaceportWindow::observe_worktree_notes(window, cx),
        prefix_armed: false,
        resize_mode: false,
        rex_enabled: crate::rex_feature::enabled(cx),
        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
        rex_terminal: None,
        server_keys: None,
        shift_taps: Default::default(),
        _prefix_interceptor: SpaceportWindow::intercept_prefix(window, cx),
        _identity_keys: SpaceportWindow::observe_identity_keys(window, cx),
    }
}

#[cfg(test)]
pub(crate) fn fixture_core_window(
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) -> SpaceportWindow {
    crate::core_feature::install(true, cx);
    fixture_window(window, cx)
}

/// Gives a Core-enabled fixture a fresh Core document holding `workspaces`, so
/// its sidebar draws the Core groups section. An empty list draws the section
/// with nothing in it yet.
#[cfg(test)]
pub(crate) fn fixture_core_groups(cx: &mut App, workspaces: serde_json::Value) {
    crate::core_terminals::set_document_for_test_as(
        cx,
        "core-test",
        spaceport_core_client::wire::Doc {
            value: serde_json::json!({"schema_version": 1, "workspaces": workspaces}),
            version: 1,
        },
    );
}
