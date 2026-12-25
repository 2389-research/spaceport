// ABOUTME: Shows tabs of several panes in the native window, without a daemon.
// ABOUTME: Captures the strip and two open cards at each width, then puts the window back.
use crate::smoke::*;
use crate::{SpaceportWindow, state::ConnectionStatus, window::tab_card::CardTab};
use anyhow::{Context as _, Result, bail};
use gpui::*;
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};
use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

/// One pane of the sample: its tab, what runs in it, where, how it stands and
/// the title its program set.
struct Sample {
    agent: Option<(&'static str, AgentStatus)>,
    folder: &'static str,
    tab: usize,
    title: &'static str,
}

const TABS: [&str; 4] = [
    "Sign-in fix",
    "Docs",
    "Release",
    "Move every saved device to the new catalog format",
];

const PANES: [Sample; 8] = [
    Sample {
        agent: Some(("Codex", AgentStatus::Working)),
        folder: "/work/app/server",
        tab: 0,
        title: "Running the session tests",
    },
    Sample {
        agent: None,
        folder: "/work/app",
        tab: 0,
        title: "",
    },
    Sample {
        agent: Some(("Claude", AgentStatus::Blocked)),
        folder: "/work/app/web",
        tab: 0,
        title: "Allow edits to login.ts?",
    },
    Sample {
        agent: Some(("Claude", AgentStatus::Done)),
        folder: "/work/app/web",
        tab: 0,
        title: "Reviewed the redirect",
    },
    Sample {
        agent: None,
        folder: "/work/docs",
        tab: 1,
        title: "",
    },
    Sample {
        agent: Some(("Claude", AgentStatus::Idle)),
        folder: "/work/release",
        tab: 2,
        title: "Release notes",
    },
    Sample {
        agent: Some(("Claude", AgentStatus::Working)),
        folder: "/work/app/crates/device-catalog/migrations/from-the-first-saved-format",
        tab: 3,
        title: "Checking every saved device against the new format before it is written back",
    },
    Sample {
        agent: Some(("Codex", AgentStatus::Blocked)),
        folder: "/work/app/crates/device-catalog",
        tab: 3,
        title: "Approve deleting the old file once every device has been copied across?",
    },
];

/// The recorded snapshot with the sample's tabs and panes in place of its own.
fn snapshot() -> Result<ClientShellSnapshot> {
    let mut snapshot: ClientShellSnapshot = serde_json::from_str(include_str!(
        "../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
    ))?;
    snapshot.product_announcement = None;
    snapshot.agent_view_label = None;
    let tab = snapshot.tabs.first().context("no sample tab")?.clone();
    let pane = snapshot.panes.first().context("no sample pane")?.clone();
    let agent = snapshot.agents.first().context("no sample agent")?.clone();
    snapshot.tabs = TABS
        .iter()
        .enumerate()
        .map(|(index, label)| {
            let mut tab = tab.clone();
            tab.tab_id = format!("w1:t{}", index + 1);
            tab.number = index + 1;
            tab.label = (*label).into();
            tab.custom_label = true;
            tab.focused = index == 0;
            tab.agent_status = PANES
                .iter()
                .filter(|pane| pane.tab == index)
                .filter_map(|pane| pane.agent.map(|(_, status)| status))
                .max_by_key(|status| spaceport_sidebar::order::status_priority(*status))
                .unwrap_or(AgentStatus::Unknown);
            tab
        })
        .collect();
    snapshot.panes.clear();
    snapshot.agents.clear();
    for (index, sample) in PANES.iter().enumerate() {
        let mut pane = pane.clone();
        pane.pane_id = format!("w1:p{}", index + 1);
        pane.tab_id = format!("w1:t{}", sample.tab + 1);
        pane.label = None;
        pane.cwd = Some(sample.folder.into());
        pane.foreground_cwd = Some(sample.folder.into());
        pane.focused = index == 0;
        if let Some((name, status)) = sample.agent {
            let mut agent = agent.clone();
            agent.pane_id = pane.pane_id.clone();
            agent.tab_id = pane.tab_id.clone();
            agent.name = None;
            agent.display_agent = Some(name.into());
            agent.agent = Some(name.to_lowercase());
            agent.title = None;
            agent.terminal_title = Some(sample.title.into());
            agent.terminal_title_stripped = Some(sample.title.into());
            agent.agent_status = status;
            agent.state_labels.clear();
            agent.tokens.clear();
            agent.focused = pane.focused;
            snapshot.agents.push(agent);
        }
        snapshot.panes.push(pane);
    }
    snapshot.agent_order = snapshot
        .agents
        .iter()
        .map(|agent| agent.pane_id.clone())
        .collect();
    Ok(snapshot)
}

/// Shows the sample tabs, captures them, and puts the window back as it was.
pub(super) async fn verify(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    root: &Path,
    name: &str,
) -> Result<()> {
    let snapshot = Arc::new(snapshot()?);
    let before = with_root(handle, cx, |view, window, cx| {
        let before = view.update(cx, |view, cx| {
            let before = (
                view.live.snapshot.replace(snapshot),
                std::mem::replace(&mut view.live.status, ConnectionStatus::Connected),
            );
            cx.notify();
            before
        });
        draw(window, cx);
        Ok(before)
    })?;
    let strip = with_root(handle, cx, |_, window, cx| {
        draw(window, cx);
        window.render_to_image()
    })?;
    let path = root.join(format!("{name}-tabs.png"));
    cx.background_spawn(async move { strip.save(&path) })
        .await?;
    for (tab, shown) in [("w1:t1", "card"), ("w1:t4", "card-long")] {
        let image = card(handle, cx, tab).await?;
        let path = root.join(format!("{name}-tabs-{shown}.png"));
        cx.background_spawn(async move { image.save(&path) })
            .await?;
    }
    handle.update(cx, |view, _, cx| {
        (view.live.snapshot, view.live.status) = before;
        cx.notify();
    })
}

/// Rests the pointer on `tab` through the window's own events, and captures
/// the card that opens. A strip too narrow to show the tab has
/// nothing to rest on, so it is captured as it is.
async fn card(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    tab: &'static str,
) -> Result<image::RgbaImage> {
    let tab = CardTab::Herdr(tab.into());
    with_root(handle, cx, |view, window, cx| {
        let away = point(px(5.), window.viewport_size().height - px(5.));
        let spot = view.read(cx).tab_cards.spots.center_of(&tab);
        view.update(cx, |view, _| view.active = true);
        let now = Instant::now();
        for (at, later) in [
            (away, Duration::ZERO),
            (spot.unwrap_or(away), Duration::ZERO),
            (spot.unwrap_or(away), Duration::from_secs(5)),
        ] {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position: at,
                    pressed_button: None,
                    modifiers: Modifiers::default(),
                }),
                cx,
            );
            view.update(cx, |view, cx| view.poll_tab_card(now + later, window, cx));
        }
        if spot.is_some() && !view.read(cx).tab_cards.is_open() {
            bail!("resting on {tab:?} opened no card");
        }
        draw(window, cx);
        Ok(())
    })?;
    // Let the card finish fading in.
    cx.background_executor()
        .timer(Duration::from_millis(260))
        .await;
    with_root(handle, cx, |view, window, cx| {
        draw(window, cx);
        let image = window.render_to_image();
        view.update(cx, |view, cx| view.dismiss_tab_card(cx));
        image
    })
}
