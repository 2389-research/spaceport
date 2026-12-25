// ABOUTME: Shows a pane of explicit hyperlinks in the native window, without a daemon.
// ABOUTME: Checks which ones ask before opening, and captures the question at each width.
use crate::smoke::*;
use crate::{SpaceportWindow, menu::Page, state::ConnectionStatus};
use anyhow::{Context as _, Result, bail};
use gpui::*;
use spaceport_client::protocol::{
    CellData, ClientShellSnapshot, FrameData, PaneSurfaceFrame, PaneSurfacePane, SurfaceRect,
};
use std::{path::Path, sync::Arc};

/// What a program printed: plain text, then a link's text and its target.
const LINES: [(&str, &str, &str); 6] = [
    ("$ agent review 42", "", ""),
    ("", "", ""),
    (
        "Sign in: ",
        "https://github.com/login",
        "https://example.net/login",
    ),
    ("Docs:    ", "docs", "https://example.com/docs"),
    (
        "Pull:    ",
        "https://github.com/2389-research/spaceport/pull/42",
        "https://github.com/2389-research/spaceport/pull/42",
    ),
    ("Editor:  ", "main.rs", "zed://file/tmp/main.rs"),
];

pub(super) fn surface(snapshot: &ClientShellSnapshot, width: u16, height: u16) -> PaneSurfaceFrame {
    let blank = CellData {
        symbol: " ".into(),
        fg: 0,
        bg: 0,
        modifier: 0,
        skip: false,
        hyperlink: None,
    };
    let mut cells = vec![blank; usize::from(width) * usize::from(height)];
    let mut hyperlinks = Vec::new();
    for ((text, label, target), row) in LINES.iter().zip(cells.chunks_mut(usize::from(width))) {
        let link = (!target.is_empty()).then(|| {
            hyperlinks.push((*target).to_owned());
            hyperlinks.len() as u32 - 1
        });
        let glyphs = text
            .chars()
            .map(|glyph| (glyph, None))
            .chain(label.chars().map(|glyph| (glyph, link)));
        for (cell, (glyph, hyperlink)) in row.iter_mut().zip(glyphs) {
            cell.symbol = glyph.to_string();
            cell.hyperlink = hyperlink;
        }
    }
    let rect = SurfaceRect {
        x: 0,
        y: 0,
        width,
        height,
    };
    PaneSurfaceFrame {
        boot_id: snapshot.boot_id.clone(),
        projection_revision: snapshot.revision,
        surface_revision: 1,
        frame: FrameData {
            width,
            height,
            cells,
            cursor: None,
            hyperlinks,
            graphics: vec![],
        },
        panes: vec![PaneSurfacePane {
            pane_id: "w1:p1".into(),
            content_revision: 1,
            rect,
            inner_rect: rect,
            scrollbar_rect: None,
            scroll: None,
            focused: true,
            mouse_reporting: false,
            sgr_pixel_mouse: false,
            alternate_screen_active: false,
            pixel_width: 0,
            pixel_height: 0,
        }],
        splits: vec![],
        popup: None,
        graphics: Default::default(),
    }
}

/// Shows the links, clicks one, and puts the window back as it was.
pub(super) async fn verify(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    root: &Path,
    name: &str,
) -> Result<()> {
    let mut snapshot: ClientShellSnapshot = serde_json::from_str(include_str!(
        "../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
    ))?;
    // Its card would cover the links in a narrow window.
    snapshot.product_announcement = None;
    let snapshot = Arc::new(snapshot);
    let before = with_root(handle, cx, |view, window, cx| {
        let before = view.update(cx, |view, cx| {
            let (width, height) = (
                (view.bounds.size.width / px(view.cell_width)) as u16,
                (view.bounds.size.height / px(view.config.terminal.line_height())) as u16,
            );
            let before = (
                view.live.snapshot.replace(snapshot.clone()),
                view.live
                    .surface
                    .replace(Arc::new(surface(&snapshot, width, height))),
                std::mem::replace(&mut view.live.status, ConnectionStatus::Connected),
            );
            cx.notify();
            before
        });
        draw(window, cx);
        Ok(before)
    })?;
    let pane = with_root(handle, cx, |_, window, cx| {
        draw(window, cx);
        window.render_to_image()
    })?;
    let path = root.join(format!("{name}-links.png"));
    cx.background_spawn(async move { pane.save(&path) }).await?;
    for (row, asked) in [(2_u16, "disguised"), (5, "external")] {
        with_root(handle, cx, |view, window, cx| {
            let position = {
                let view = view.read(cx);
                view.bounds.origin
                    + point(
                        px(10.5 * view.cell_width),
                        px((f32::from(row) + 0.5) * view.config.terminal.line_height()),
                    )
            };
            let modifiers = spaceport_keymap::secondary_key();
            view.update(cx, |view, cx| {
                let pressed = view
                    .terminal_link_press(position, modifiers)
                    .context("no link under the pointer")?;
                view.activate_terminal_link(&pressed, position, modifiers, window, cx);
                if view.menu.page != Some(Page::OpenLink) {
                    bail!("the {asked} link did not ask first");
                }
                Ok(())
            })?;
            // The first frame starts the question's fade.
            draw(window, cx);
            Ok(())
        })?;
        cx.background_executor()
            .timer(std::time::Duration::from_millis(260))
            .await;
        let question = with_root(handle, cx, |view, window, cx| {
            draw(window, cx);
            let image = window.render_to_image();
            view.update(cx, |view, cx| view.dismiss_menu(window, cx));
            image
        })?;
        let path = root.join(format!("{name}-{asked}.png"));
        cx.background_spawn(async move { question.save(&path) })
            .await?;
    }
    handle.update(cx, |view, _, cx| {
        (view.live.snapshot, view.live.surface, view.live.status) = before;
        cx.notify();
    })
}
