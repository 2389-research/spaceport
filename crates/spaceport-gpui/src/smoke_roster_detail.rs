// ABOUTME: Saves the real Briefing roster with one chosen session's detail.
// ABOUTME: Draws the roster frame's own reading and the detail prepared from it.
//! Opt-in native roster detail frame, reached only through `--sidebar-test`.
//!
//! #945's roster frame draws the list alone; this is its sibling frame, what a
//! person sees once they pick a row: the same prepared list with the same chosen
//! row, and the real [`detail`](crate::briefing::detail) of that exact session
//! under it. Both frames are built from [`synthetic_roster`], the roster frame's
//! own reading, so the two cannot disagree about the rows, the titles or which
//! pane is the person's, and neither frame replaces the other: each route saves
//! its own file and nothing else.
//!
//! The detail is opened the way a window opens one (#946). The records observe
//! the frame's one reading, [`Visit::open`] keeps the selected session's record
//! from those records and [`Visit::prepare`] prepares its detail, so the list and
//! the detail are drawn over one reading rather than two. Nothing is displayed or
//! reviewed: drawing a detail is not reading it, and the frame checks before it
//! paints that a review it reached would acknowledge nothing.
//!
//! Nothing here connects to a daemon, starts an observer, SSH or shell, or opens a
//! terminal: every host, pane, title and time is invented, and the harness that
//! asks for the frame runs it in a disposable sandbox whose sockets nothing
//! binds. The capture is fail-closed like the roster frame's: the run must name an
//! absolute directory, and a relative value saves nothing and fails.
use super::roster::{DRAWN_AT_MS, SELECTED_PANE, key_of, name, synthetic_roster};
use crate::{
    SpaceportWindow,
    briefing::{
        Roster,
        detail::{DetailLook, render as draw_detail},
        history::{Detail, Records},
        list::{Chosen, Link, List},
        roster_list::{RosterList, RosterLook},
        selection::Selection,
        visit::{Refusal, Visit},
    },
    config::{Config, FontConfig, Theme},
    smoke::*,
};
use anyhow::{Context as _, Result, anyhow, bail};
use gpui::*;
use std::{rc::Rc, sync::Arc};

#[cfg(test)]
#[path = "smoke_roster_detail/tests/frame.rs"]
mod frame_tests;

/// The frame's file name, which the harness that asked for it asserts.
const FRAME: &str = "briefing-roster-detail.png";

/// Entry: draw the roster list and the chosen session's detail in this run's own
/// window and save its frame.
pub(crate) fn start(_handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| {
        conclude(
            "ROSTER DETAIL native",
            "one real roster list and the real detail of its chosen row",
            shoot(cx).await,
        );
    })
    .detach();
}

/// Prepares the frame, draws it once and saves it where the run asked.
async fn shoot(cx: &mut AsyncApp) -> Result<()> {
    let root = capture_root()?;
    let view = RosterDetailShot::new()?;
    let shot = cx
        .update(|cx| {
            let bounds = Bounds::centered(None, shot_size(), cx);
            cx.open_window(
                WindowOptions {
                    focus: false,
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..WindowOptions::default()
                },
                |_, cx| cx.new(|_| view),
            )
        })
        .await
        .context("opening the roster detail frame window")?;
    let frame = AnyWindowHandle::from(shot)
        .update(cx, |_, window, cx| {
            draw(window, cx);
            window.render_to_image()
        })
        .context("painting the roster detail frame")??;
    let (width, height) = (frame.width(), frame.height());
    if width == 0 || height == 0 {
        bail!("the roster detail frame window painted nothing");
    }
    let Some(root) = root else {
        return Ok(());
    };
    let path = root.join(FRAME);
    let saved = path.display().to_string();
    cx.background_spawn(async move { frame.save(&path) })
        .await
        .with_context(|| format!("saving native roster detail frame {saved}"))?;
    eprintln!("ROSTER DETAIL baseline saved: {saved} ({width}x{height})");
    Ok(())
}

/// The frame's viewport: wide enough for a row's three columns, tall enough for
/// the retained statement, the three rows and the chosen row's detail over any
/// titlebar the platform draws.
fn shot_size() -> Size<Pixels> {
    size(px(420.), px(440.))
}

/// The one window the frame paints: the real roster list over the roster frame's
/// reading, and the real detail of the row it draws as the person's.
struct RosterDetailShot {
    /// The detail of the frame's chosen row, prepared from its own reading.
    detail: Rc<Detail>,
    /// The time the frame states its ages at, from the test's own clock.
    now_ms: u64,
    /// The records the detail was prepared from, kept so the frame can show that
    /// drawing it acknowledged nothing.
    records: Records,
    /// The one reading both the list and the detail are drawn over.
    roster: Roster,
    /// The rows and the element each session keeps between frames.
    roster_list: RosterList,
    /// The person's selection in that reading.
    selection: Selection,
    /// The app's default theme, so the frame draws the colors a window ships with.
    theme: Theme,
    /// The app's default UI face, so the frame measures text as a window does.
    ui: FontConfig,
    /// The visit that opened and prepared the chosen session's detail.
    visit: Visit,
}

impl RosterDetailShot {
    /// The frame's synthetic reading with the detail of its chosen row, held to
    /// the states the frame must show before anything is painted.
    fn new() -> Result<Self> {
        let roster = synthetic_roster()?;
        let key = key_of(&roster, SELECTED_PANE)
            .context("the frame's selected pane is not in its reading")?;
        let selection = Selection::new(key);
        // The records observe the frame's one reading, and the visit opens the
        // selected session in those records, as a window does for a picked row.
        let mut records = Records::default();
        records.observe(roster.held());
        let endpoint = Arc::new(());
        let mut visit = Visit::open(&roster, &mut records, &selection, &endpoint)
            .map_err(|why| anyhow!("the frame's visit opens on its own reading: {why:?}"))?;
        let detail = visit
            .prepare(&roster, &records)
            .map_err(|why| anyhow!("the frame's detail prepares from its own reading: {why:?}"))?;
        let mut shot = Self {
            detail,
            now_ms: DRAWN_AT_MS,
            records,
            roster,
            roster_list: RosterList::default(),
            selection,
            theme: Theme::default(),
            ui: Config::default().ui,
            visit,
        };
        shot.verify()?;
        Ok(shot)
    }

    /// The list this frame draws: the roster frame's one prepared reading,
    /// retained, at the frame's own time.
    fn prepared(&self) -> List {
        List::prepare(
            &self.roster,
            Some(&self.selection),
            Link::Retained,
            self.now_ms,
        )
    }

    /// Holds the frame to what it claims, so the fixture fails instead of saving
    /// a frame that says something else: one chosen row of a retained reading,
    /// that row being the exact session the detail was prepared for, and the
    /// detail stating that session's own label at that reading's own time.
    ///
    /// Each check states what the frame drew, so a failure names the state that
    /// arrived instead of restating the state the frame wanted.
    fn verify(&mut self) -> Result<()> {
        let list = self.prepared();
        let List::Read {
            chosen,
            entries,
            link,
            ..
        } = list
        else {
            bail!("the roster detail frame draws an unread list, not a retained reading");
        };
        if link != Link::Retained {
            bail!("the roster detail frame draws a current link, not a retained reading");
        }
        if chosen != Chosen::Row {
            bail!("the roster detail frame draws no chosen row of its reading: {chosen:?}");
        }
        let drawn = entries
            .iter()
            .filter(|entry| entry.chosen())
            .collect::<Vec<_>>();
        let [selected] = drawn.as_slice() else {
            bail!(
                "the roster detail frame marks {} rows as the person's, not one",
                drawn.len()
            );
        };
        if selected.key() != self.selection.key() {
            bail!("the roster detail frame marks a row that is not the session it selected");
        }
        let row = self.selection.resolve(&self.roster).map_err(|why| {
            anyhow!("the frame's selection resolves no row of its reading: {why:?}")
        })?;
        if row.session() != self.selection.key() {
            bail!("the frame's selection is not the exact session its row names");
        }
        let catchup = self.detail.catchup();
        if catchup.label() != selected.label() || catchup.observed_at_ms() != row.observed_at_ms() {
            bail!("the frame's detail is not its chosen row's, on its own reading");
        }
        // Drawing a detail is not reading it: nothing here has acknowledged the
        // detail, so a review this frame reached would mark nothing.
        match self.visit.review(&self.roster, &mut self.records) {
            Err(Refusal::Undisplayed) => Ok(()),
            other => {
                bail!("the roster detail frame's review is not refused as undisplayed: {other:?}")
            }
        }
    }
}

impl Render for RosterDetailShot {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = self.prepared();
        let look = RosterLook {
            theme: &self.theme,
            ui: &self.ui,
        };
        // The list states a retained link, so the detail drawn under it states
        // the same: every fact below is what the device last reported.
        let detail_look = DetailLook {
            link: Link::Retained,
            theme: &self.theme,
            ui: &self.ui,
        };
        let named = name(self.selection.key());
        div()
            .size_full()
            .bg(rgb(self.theme.background))
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                self.roster_list
                    .render(&list, &look, name, |_, _, _, _| {}, |_, _, _, _| {}, cx),
            )
            .child(draw_detail(&self.detail, &detail_look, &named, self.now_ms, None))
    }
}
