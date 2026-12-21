// ABOUTME: Paints the real Briefing roster list as one daemon-free review frame.
// ABOUTME: Draws a retained link, duplicate titles and a chosen row from synthetic data.
//! Opt-in native roster frame, reached only through `--sidebar-test`.
//!
//! The GPUI window draws the roster since #752; this fixture still keeps the
//! isolated component frame it has captured since #942, preparing one in-memory
//! roster, drawing the real [`RosterList`] in a window this process owns, and
//! saving that window as a PNG. Nothing here connects to a daemon, starts an
//! observer, SSH or shell, or opens a terminal: every host, pane, title and time
//! below is invented, and the roster is built without a connection. The harness
//! that asks for the frame runs it in a disposable sandbox, so the app's
//! fixture startup reads only that sandbox.
//!
//! The frame keeps the three states #942 asked for: the list's link is down, so
//! the list states that its rows are what the device last reported; two rows
//! share a title; and one row is the person's selection. A Herdr snapshot
//! reading always reports a status, so no row here is the roster's offline
//! attention label: the offline state a prepared roster can draw is the list's
//! own retained link.
//!
//! The capture is fail-closed: the run must name an absolute directory, as
//! #901's baseline frames do, and a relative value saves nothing and fails the
//! fixture.
//!
//! This frame is the list alone. `smoke_roster_detail` draws the same reading with
//! its chosen row's detail under it, so the two are one frame each rather than one
//! frame of both, and both draw the reading below.
use crate::{
    SpaceportWindow,
    briefing::{
        Roster,
        list::{Chosen, Link, List},
        roster_list::{RosterList, RosterLook},
        selection::{Key, Selection},
    },
    config::{Config, FontConfig, Theme},
    smoke::*,
};
use anyhow::{Context as _, Result, bail};
use gpui::*;
use spaceport_client::{ConnectTarget, protocol::AgentStatus, session_key::Place};

#[cfg(test)]
#[path = "smoke_roster/tests/roster.rs"]
mod roster_tests;

/// The frame's file name, which the harness that asked for it asserts.
const FRAME: &str = "briefing-roster.png";

/// The session the frame draws as the person's selection, which the roster
/// detail frame opens its detail of.
pub(super) const SELECTED_PANE: &str = "w1:p2";

/// The time the frame's one reading was taken, so no row reads a real clock.
const OBSERVED_MS: u64 = 1_766_016_000_000;

/// The time the frame is drawn at: a minute and a half after that reading, which
/// the roster detail frame draws at too.
pub(super) const DRAWN_AT_MS: u64 = OBSERVED_MS + 90_000;

/// The rows the frame draws: two sessions whose caller names collide, and a
/// third the person can tell apart.
const ROWS: [(&str, AgentStatus, u64); 3] = [
    ("w1:p1", AgentStatus::Working, 4),
    ("w1:p2", AgentStatus::Blocked, 11),
    ("w1:p3", AgentStatus::Idle, 2),
];

/// Both of the frame's first two rows are called this, so the frame shows that
/// a title does not tell two sessions apart.
const DUPLICATE_TITLE: &str = "Review the roster";

/// The third row's own title, so the frame is not only a collision.
const THIRD_TITLE: &str = "Trim release notes";

/// Entry: draw the roster list in this run's own window and save its frame.
pub(crate) fn start(_handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| {
        conclude(
            "ROSTER native",
            "one real roster list: a retained link, duplicate titles and a chosen row",
            shoot(cx).await,
        );
    })
    .detach();
}

/// Prepares the frame, draws it once and saves it where the run asked.
async fn shoot(cx: &mut AsyncApp) -> Result<()> {
    let root = capture_root()?;
    let view = RosterShot::new()?;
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
        .context("opening the roster frame window")?;
    let frame = AnyWindowHandle::from(shot)
        .update(cx, |_, window, cx| {
            draw(window, cx);
            window.render_to_image()
        })
        .context("painting the roster frame")??;
    let (width, height) = (frame.width(), frame.height());
    if width == 0 || height == 0 {
        bail!("the roster frame window painted nothing");
    }
    let Some(root) = root else {
        return Ok(());
    };
    let path = root.join(FRAME);
    let saved = path.display().to_string();
    cx.background_spawn(async move { frame.save(&path) })
        .await
        .with_context(|| format!("saving native roster frame {saved}"))?;
    eprintln!("ROSTER baseline saved: {saved} ({width}x{height})");
    Ok(())
}

/// The frame's viewport: wide enough for a row's three columns, tall enough for
/// the retained statement and three rows over any titlebar the platform draws.
fn shot_size() -> Size<Pixels> {
    size(px(420.), px(240.))
}

/// The one window the frame paints: the real roster list over one prepared
/// reading, and nothing else.
struct RosterShot {
    /// The time the frame states its ages at, from the test's own clock.
    now_ms: u64,
    /// The one reading the frame draws, held by no connection.
    roster: Roster,
    /// The rows and the element each session keeps between frames.
    roster_list: RosterList,
    /// The person's selection in that reading.
    selection: Option<Selection>,
    /// The app's default theme, so the frame draws the colors a window ships with.
    theme: Theme,
    /// The app's default UI face, so the frame measures text as a window does.
    ui: FontConfig,
}

impl RosterShot {
    /// The frame's synthetic reading, with the selection it draws, held to the
    /// states the frame must show before anything is painted.
    fn new() -> Result<Self> {
        let roster = synthetic_roster()?;
        let selection = key_of(&roster, SELECTED_PANE)
            .map(Selection::new)
            .context("the frame's selected pane is not in its reading")?;
        let shot = Self {
            now_ms: DRAWN_AT_MS,
            roster,
            roster_list: RosterList::default(),
            selection: Some(selection),
            theme: Theme::default(),
            ui: Config::default().ui,
        };
        shot.verify()?;
        Ok(shot)
    }

    /// The list this frame draws: the one prepared reading, retained, at the
    /// frame's own time.
    fn prepared(&self) -> List {
        List::prepare(
            &self.roster,
            self.selection.as_ref(),
            Link::Retained,
            self.now_ms,
        )
    }

    /// Holds the frame to the states #942 asked it to show, so the fixture fails
    /// instead of saving a frame that claims something else.
    fn verify(&self) -> Result<()> {
        let List::Read {
            ambiguous: 0,
            chosen: Chosen::Row,
            entries,
            host: _,
            link: Link::Retained,
            unidentified: 0,
        } = self.prepared()
        else {
            bail!("the roster frame must draw a retained reading with one chosen row");
        };
        if entries.len() != ROWS.len() {
            bail!(
                "the roster frame draws {} rows, not {}",
                entries.len(),
                ROWS.len()
            );
        }
        let titles = entries
            .iter()
            .map(|entry| name(entry.key()))
            .collect::<Vec<_>>();
        if titles.iter().any(String::is_empty) {
            bail!("every row of the roster frame has a title: {titles:?}");
        }
        if titles
            .iter()
            .filter(|title| title.as_str() == DUPLICATE_TITLE)
            .count()
            != 2
        {
            bail!("the roster frame shows two rows with one title: {titles:?}");
        }
        if entries.iter().filter(|entry| entry.chosen()).count() != 1 {
            bail!("the roster frame marks exactly one row as the person's");
        }
        Ok(())
    }
}

impl Render for RosterShot {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = self.prepared();
        let look = RosterLook {
            theme: &self.theme,
            ui: &self.ui,
        };
        div()
            .size_full()
            .bg(rgb(self.theme.background))
            .p(px(12.))
            .child(
                self.roster_list
                    .render(&list, &look, name, |_, _, _, _| {}, |_, _, _, _| {}, cx),
            )
    }
}

/// The one in-memory reading both frames draw: no connection, no daemon and no
/// terminal, in the daemon's own order.
pub(super) fn synthetic_roster() -> Result<Roster> {
    let target = ConnectTarget::Local;
    let mut snapshot = crate::sidebar::layout_tests::snapshot(1);
    snapshot.boot_id = "roster-frame-boot".to_owned();
    snapshot.revision = 7;
    let Some(template) = snapshot.agents.first().cloned() else {
        bail!("the shared layout fixture listed no agent to take an agent's shape from");
    };
    snapshot.agents = ROWS
        .into_iter()
        .map(|(pane, status, sequence)| {
            let mut agent = template.clone();
            agent.pane_id = pane.to_owned();
            agent.agent_status = status;
            agent.state_change_seq = sequence;
            agent
        })
        .collect();
    let mut roster = Roster::new(target.clone(), 3);
    roster.read(&target, 3, Some(&snapshot), OBSERVED_MS);
    Ok(roster)
}

/// The key of the row naming `pane`, as the frame's selection records it.
pub(super) fn key_of(roster: &Roster, pane: &str) -> Option<Key> {
    roster.held()?.rows().iter().find_map(|row| {
        let Some(Place::Herdr { pane: listed, .. }) = row.session().location().place() else {
            return None;
        };
        (listed.as_str() == pane).then(|| row.session().clone())
    })
}

/// The caller's own word for a session. Two of the frame's rows share one, so
/// the frame shows that a title does not tell them apart.
pub(super) fn name(key: &Key) -> String {
    let Some(Place::Herdr { pane, .. }) = key.location().place() else {
        return String::new();
    };
    match pane.as_str() {
        "w1:p1" | "w1:p2" => DUPLICATE_TITLE.to_owned(),
        "w1:p3" => THIRD_TITLE.to_owned(),
        _ => String::new(),
    }
}
