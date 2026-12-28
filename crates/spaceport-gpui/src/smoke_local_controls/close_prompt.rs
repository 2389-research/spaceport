// ABOUTME: Closes a pane with a working agent in the native window, without a daemon.
// ABOUTME: Checks that it asks first, and captures the question at each width.
use super::links::surface;
use crate::smoke::*;
use crate::{Command, SpaceportWindow, menu::Page, state::ConnectionStatus};
use anyhow::{Context as _, Result, bail};
use gpui::*;
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};
use std::{path::Path, sync::Arc};

/// Asks about the pane in use, then puts the window back as it was.
pub(super) async fn verify(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    capture: Option<(&Path, &str)>,
) -> Result<()> {
    let mut snapshot: ClientShellSnapshot = serde_json::from_str(include_str!(
        "../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
    ))?;
    snapshot.product_announcement = None;
    let pane = snapshot.focused_pane_id.clone();
    let agent = snapshot.agents.first_mut().context("no agent")?;
    agent.pane_id = pane.context("no pane in use")?;
    agent.agent_status = AgentStatus::Working;
    let snapshot = Arc::new(snapshot);
    let before = with_root(handle, cx, |view, window, cx| {
        let before = view.update(cx, |view, _| {
            let (width, height) = (
                (view.bounds.size.width / px(view.cell_width)) as u16,
                (view.bounds.size.height / px(view.config.terminal.line_height())) as u16,
            );
            (
                view.live.snapshot.replace(snapshot.clone()),
                view.live
                    .surface
                    .replace(Arc::new(surface(&snapshot, width, height))),
                std::mem::replace(&mut view.live.status, ConnectionStatus::Connected),
            )
        });
        view.update(cx, |view, cx| view.command(Command::ClosePane, window, cx));
        if view.read(cx).menu.page != Some(Page::ConfirmClose) {
            bail!("closing a busy pane did not ask first");
        }
        // The first frame starts the question's fade.
        draw(window, cx);
        Ok(before)
    })?;
    if capture.is_some() {
        cx.background_executor()
            .timer(std::time::Duration::from_millis(260))
            .await;
    }
    let (question, checkbox) = with_root(handle, cx, |view, window, cx| {
        draw(window, cx);
        let question = capture.map(|_| window.render_to_image()).transpose()?;
        for key in ["tab", "space", "enter"] {
            window.dispatch_keystroke(spaceport_keymap::parse_keystroke(key)?, cx);
        }
        let Some(close) = &view.read(cx).menu.close else {
            bail!("Enter while the close checkbox had focus dismissed the dialog");
        };
        if close.confirming() {
            bail!("Enter while the close checkbox had focus submitted the dialog");
        }
        if !close.only_when_busy_checked() {
            bail!("Tab and Space did not check the close checkbox");
        }
        draw(window, cx);
        let checkbox = capture.map(|_| window.render_to_image()).transpose()?;
        view.update(cx, |view, cx| view.dismiss_menu(window, cx));
        Ok((question, checkbox))
    })?;
    if let Some(((root, name), (question, checkbox))) = capture.zip(question.zip(checkbox)) {
        let question_path = root.join(format!("{name}-close-pane.png"));
        let checkbox_path = root.join(format!("{name}-close-pane-checkbox.png"));
        cx.background_spawn(async move {
            question.save(question_path)?;
            checkbox.save(checkbox_path)
        })
        .await?;
    }
    handle.update(cx, |view, _, cx| {
        (view.live.snapshot, view.live.surface, view.live.status) = before;
        cx.notify();
    })
}
