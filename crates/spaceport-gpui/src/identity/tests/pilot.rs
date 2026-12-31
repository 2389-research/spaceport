// ABOUTME: Renders the recognition pilot's destination frames: one per trial and condition.
// ABOUTME: Ignored: with HERDR_TEST_IDENTITY_PILOT_PLAN and _DIR set it writes frames/ + manifest.json.

//! g1855: the recognition pilot (#1384) renders its trials from
//! `frames/manifest.json`; this builds that capture set. One frame per trial
//! and condition — 54 trials × 4 conditions = 216 images — because the item
//! pool is shared per seed while the condition rotates across the four
//! participants, and the colour mode is fixed by the trial (`monochrome`).
//!
//! Each frame is a client-like window drawn in one headless GPUI window
//! (`HeadlessAppContext`, GPUI's Linux `WgpuHeadlessRenderer`, the real
//! `CosmicTextSystem`): a 220 px sidebar listing the trial's four candidate
//! rows, the destination (the trial's target) focused, and a terminal pane
//! with the same invented, harmless transcript in every frame. The pane draws
//! the destination's plate at its upper right — expanded Callsign for
//! `expanded`, the folded tab for `compact`, Orrery for `challenger` — and no
//! badge at all for `sidebar`. The study's two-character code (the stand-in
//! for ID-02's suffix) is drawn only in the three candidate conditions, and
//! only where the trial gives the options a suffix (the colliding subsets);
//! the baseline never shows it.
//!
//! The four candidate rows are drawn in a fixed shuffle derived from the
//! trial's id alone ([`row_order`]), independent of the order of
//! `trial.options` the runner's answer buttons keep: the focused row's
//! position never encodes the right answer, so a participant has to read the
//! row and the plate, not count rows.
//!
//! Nothing is written unless both variables name a plan directory (holding
//! `P01.json`) and an output directory.

use super::*;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIXTURES, commit_at};
use gpui::{
    AnyWindowHandle, Context, Entity, HeadlessAppContext, Render, Window, div, prelude::*, px, rgb,
    size,
};
use measure::{Inputs, Placement, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// The frame's logical size: the same pane geometry in every trial and condition.
const FRAME_W: f32 = 1_100.;
const FRAME_H: f32 = 720.;
/// The sidebar column width; the portfolio's candidate rows fill it.
const SIDEBAR_W: f32 = 220.;
/// One candidate row's height.
const ROW_H: f32 = 30.;
/// The terminal pane's width (the rest of the frame).
const PANE_W: f32 = FRAME_W - SIDEBAR_W;
/// The size every part of a plate is measured and drawn at.
const TEXT_SIZE: f32 = 12.;

/// The invented, harmless sample transcript, identical in every frame so the
/// transcript never changes between conditions or trials (PRD §24). It names
/// no host, project or session.
const TRANSCRIPT: [&str; 8] = [
    "session transcript — sample output",
    "",
    "$ ls",
    "notes  drafts  outbox",
    "$ cat status.txt",
    "briefing for thursday: still assembling",
    "$ echo ready",
    "ready",
];

/// The four conditions, in the protocol's order.
const CONDITIONS: [&str; 4] = ["sidebar", "expanded", "compact", "challenger"];

/// One sidebar row: its text in the condition's own rendering, and whether the
/// destination is this row.
struct Row {
    focused: bool,
    text: String,
}

/// The destination's plate: which fixture marks it, its label facts, and the
/// rung and treatment the condition draws.
struct Plate {
    code: Option<String>,
    density: Density,
    headline: String,
    host: String,
    index: usize,
    tab: usize,
    treatment: Treatment,
}

/// One frame's content.
struct PilotFrame {
    config: crate::config::Config,
    mono: bool,
    plate: Option<Plate>,
    rows: Vec<Row>,
    theme: crate::config::Theme,
}

impl PilotFrame {
    /// The plate the corner draws for the destination, measured in the pane
    /// with the window's own text system.
    fn placement(&self, window: &Window) -> Option<Placement> {
        let plate = self.plate.as_ref()?;
        let config = &self.config;
        let commit = commit_at(
            plate.index,
            &plate.headline,
            &plate.host,
            Some(plate.tab),
            plate.code.as_deref(),
            plate.treatment,
        );
        let run = |role: Role, text: &str, at: f32| shaped(window, config, role, text, at);
        Some(
            place(
                &commit,
                &Inputs {
                    advance: &run,
                    obstacles: &[],
                    rtl: false,
                    start: plate.density,
                    text_size: TEXT_SIZE,
                    usable: Rect::new(0., 0., PANE_W, FRAME_H),
                },
            )
            .unwrap_or_else(|| panic!("a {PANE_W} × {FRAME_H} pane fits the destination plate")),
        )
    }
}

impl Render for PilotFrame {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let config = &self.config;
        let ink = Ink {
            color_mode: if self.mono {
                ColorMode::Monochrome
            } else {
                ColorMode::Full
            },
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: TEXT_SIZE,
            theme,
            opaque: false,
            tint: Tint::Theme,
            animates: false,
        };
        let rows = self.rows.iter().map(|row| {
            div()
                .h(px(ROW_H))
                .w_full()
                .px(px(10.))
                .flex()
                .flex_row()
                .items_center()
                .when(row.focused, |el| el.bg(rgb(theme.active)))
                .text_size(px(13.))
                .text_color(rgb(theme.foreground))
                .child(row.text.clone())
        });
        let transcript = TRANSCRIPT
            .iter()
            .map(|line| div().child((*line).to_owned()));
        let pane = div()
            .relative()
            .w(px(PANE_W))
            .h(px(FRAME_H))
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .p(px(14.))
                    .text_size(px(13.))
                    .text_color(rgb(theme.foreground))
                    .children(transcript),
            );
        let pane = match self.placement(window) {
            Some(placement) => pane.child(paint::badge(&placement, None, &[], &ink)),
            None => pane,
        };
        div()
            .flex()
            .flex_row()
            .size_full()
            .bg(rgb(theme.background))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(SIDEBAR_W))
                    .h(px(FRAME_H))
                    .bg(rgb(theme.surface))
                    .children(rows),
            )
            .child(pane)
    }
}

/// The order the trial's four candidate rows are drawn in: a fixed shuffle of
/// their option indices, seeded by the trial's id alone (FNV-1a over the id,
/// then a xorshift Fisher-Yates). It is the same every run, a permutation, and
/// never the options order — so the focused row's position on screen is
/// independent of the option index the runner's button for it carries and
/// cannot answer the trial in place of reading it.
fn row_order(trial: &str) -> [usize; 4] {
    let mut state: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in trial.bytes() {
        state ^= u64::from(byte);
        state = state.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut order = [0, 1, 2, 3];
    for i in (1..4).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        order.swap(i, j);
    }
    if order == [0, 1, 2, 3] {
        // A shuffle that came out as the identity is shuffled once more, so no
        // trial keeps the options order.
        order.swap(0, 1);
    }
    order
}

/// One candidate row's text in `condition`'s own rendering, as the runner's
/// candidate buttons render it: the sidebar's row for the baseline, the
/// folded tab's facts for `compact`, the plate's for the two expanded plates.
/// The study's code appears only in the candidate conditions and only where
/// the trial gave the option a suffix.
fn row_text(option: &serde_json::Value, condition: &str) -> String {
    let host = option["host"].as_str().unwrap_or_default();
    let label = option["label"].as_str().unwrap_or_default();
    let tab = option["tab"].as_u64().unwrap_or_default();
    let initials = option["initials"].as_str().unwrap_or_default();
    let suffix = option["suffix"].as_str();
    let tab_code = match suffix {
        Some(code) if condition != "sidebar" => format!("#{tab} · {code}"),
        _ => format!("#{tab}"),
    };
    match condition {
        "sidebar" => format!("{host}  {label}  #{tab}"),
        "compact" => format!("{initials}  {host}  {tab_code}"),
        _ => format!("{label}  {host} {tab_code}"),
    }
}

/// The destination's plate for `condition`: `None` for `sidebar` (no badge),
/// the folded tab for `compact`, expanded Callsign for `expanded`, Orrery for
/// `challenger`. `index` is the fixture whose mark (dye and sign) the plate
/// wears.
fn plate_for(
    target: &serde_json::Value,
    condition: &str,
    challenger: Treatment,
    index: usize,
) -> Option<Plate> {
    let treatment = match condition {
        "sidebar" => return None,
        "challenger" => challenger,
        _ => Treatment::CALLSIGN,
    };
    let density = if condition == "compact" {
        Density::Tab
    } else {
        Density::Expanded
    };
    Some(Plate {
        code: target["suffix"].as_str().map(str::to_owned),
        density,
        headline: target["label"].as_str().unwrap_or_default().to_owned(),
        host: target["host"].as_str().unwrap_or_default().to_owned(),
        index,
        tab: target["tab"].as_u64().unwrap_or_default() as usize,
        treatment,
    })
}

/// The treatment a plan's `challenger` names: Orrery unless a later plan
/// swapped the challenger for another expressive treatment.
fn challenger_treatment(name: &str) -> Treatment {
    let id = match name {
        "waybill" => 2,
        "orrery" => 3,
        "sprite" => 4,
        "silk" => 5,
        other => panic!("the plan's challenger {other:?} is not an expressive treatment"),
    };
    Treatment::new(id).expect("a shipped treatment id")
}

/// Writes `image` to `directory/name` as a PNG.
fn write_png(image: &image::RgbaImage, directory: &Path, name: &str) -> PathBuf {
    let path = directory.join(name);
    image
        .save(&path)
        .unwrap_or_else(|error| panic!("writing {}: {error}", path.display()));
    path
}

/// Every trial's destination frame in every condition: 216 PNGs under
/// `<dir>/frames/` plus `<dir>/frames/manifest.json` keyed
/// `<condition>:<color|monochrome>:<trial>`.
#[::std::prelude::v1::test]
#[ignore = "renders 216 PNGs: set HERDR_TEST_IDENTITY_PILOT_PLAN and HERDR_TEST_IDENTITY_PILOT_DIR and run with --ignored"]
#[allow(
    clippy::too_many_lines,
    reason = "2026-12-31: the capture loop: read the plan, set each frame, draw, save, write the manifest"
)]
fn the_pilot_frames_render_every_trial_in_every_condition() {
    let plan_dir = PathBuf::from(
        std::env::var("HERDR_TEST_IDENTITY_PILOT_PLAN")
            .expect("HERDR_TEST_IDENTITY_PILOT_PLAN names the plan directory"),
    );
    let out = PathBuf::from(
        std::env::var("HERDR_TEST_IDENTITY_PILOT_DIR")
            .expect("HERDR_TEST_IDENTITY_PILOT_DIR names where frames/ is written"),
    );
    let frames_dir = out.join("frames");
    std::fs::create_dir_all(&frames_dir).expect("the frames directory is created");
    let plan: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(plan_dir.join("P01.json"))
            .expect("the plan directory holds P01.json"),
    )
    .expect("P01.json is a plan");
    let trials = plan["trials"].as_array().expect("the plan carries trials");
    assert_eq!(trials.len(), 54, "the plan carries 54 trials");
    let challenger = challenger_treatment(
        plan["challenger"]
            .as_str()
            .expect("the plan names its challenger"),
    );

    let config = crate::config::Config::default();
    let theme = crate::config::Theme::default();
    let mut context = HeadlessAppContext::with_platform(
        Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("DejaVu Sans")),
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    let view: Entity<PilotFrame> = context.update(|cx| {
        cx.new(|_| PilotFrame {
            config: config.clone(),
            mono: false,
            plate: None,
            rows: Vec::new(),
            theme: theme.clone(),
        })
    });
    let root = view.clone();
    let handle = context
        .open_window(size(px(FRAME_W), px(FRAME_H)), move |_, _| root)
        .expect("a headless window opens");
    let any = AnyWindowHandle::from(handle);
    // 2× DPR (2200 × 1440) so the text stays crisp when the runner page shows
    // the frame downscaled in its column; the size is the same in every frame.
    context.simulate_window_scale_factor_change(any, 2.0);
    let mut manifest: BTreeMap<String, String> = BTreeMap::new();
    for (ordinal, trial) in trials.iter().enumerate() {
        let id = trial["trial"].as_str().expect("a trial names itself");
        let mono = trial["monochrome"]
            .as_bool()
            .expect("a trial states its colour mode");
        let correct = trial["correct"].as_u64().expect("a trial names its target") as usize;
        let options = trial["options"]
            .as_array()
            .expect("a trial lists its options");
        assert_eq!(options.len(), 4, "{id}: four candidate rows");
        let target = &options[correct];
        let mode = if mono { "monochrome" } else { "color" };
        let order = row_order(id);
        for condition in CONDITIONS {
            let rows = order
                .iter()
                .map(|&index| Row {
                    focused: index == correct,
                    text: row_text(&options[index], condition),
                })
                .collect();
            // The destination wears one of the §12 fixtures' marks, picked
            // deterministically from the trial and its target: the plate's dye
            // and sign are not a variable this study measures.
            let index = (ordinal * 4 + correct) % FIXTURES.len();
            let plate = plate_for(target, condition, challenger, index);
            context.update_entity(&view, |frame, cx| {
                frame.mono = mono;
                frame.plate = plate;
                frame.rows = rows;
                cx.notify();
            });
            for _ in 0..2 {
                context
                    .update_window(any, |_, window, cx| {
                        window.draw(cx).clear(cx);
                    })
                    .expect("the frame draws");
                context.run_until_parked();
            }
            let image = context
                .capture_screenshot(any)
                .expect("the headless renderer captures the frame");
            let (width, height) = image.dimensions();
            assert_eq!(
                (width, height),
                ((FRAME_W * 2.) as u32, (FRAME_H * 2.) as u32),
                "{condition} {id}: the frame is {width}×{height}"
            );
            let name = format!("{condition}-{mode}-{id}.png");
            write_png(&image, &frames_dir, &name);
            manifest.insert(format!("{condition}:{mode}:{id}"), name);
        }
    }
    assert_eq!(
        manifest.len(),
        trials.len() * CONDITIONS.len(),
        "216 frames"
    );
    let document = serde_json::json!({ "frames": manifest });
    std::fs::write(
        frames_dir.join("manifest.json"),
        serde_json::to_string_pretty(&document).expect("the manifest is JSON") + "\n",
    )
    .expect("the manifest is written");
    context
        .update_window(any, |_, window, _| window.remove_window())
        .expect("the window closes");
}

/// The rows are drawn in a fixed shuffle derived from the trial id alone: a
/// permutation, deterministic, never the options order, and the focused row's
/// position differs from the option index on most (trial, target) pairs — so
/// position cannot stand in for reading the row and the plate. The runner's
/// answer buttons keep the plan's options order.
#[::std::prelude::v1::test]
fn the_candidate_rows_are_drawn_off_the_option_order() {
    let ids: Vec<String> = (1..=6)
        .map(|n| format!("PR{n:02}"))
        .chain((1..=48).map(|n| format!("S{n:02}")))
        .collect();
    assert_eq!(ids.len(), 54);
    let mut same = 0usize;
    let mut total = 0usize;
    for id in &ids {
        let order = row_order(id);
        let mut sorted = order;
        sorted.sort_unstable();
        assert_eq!(sorted, [0, 1, 2, 3], "{id}: not a permutation");
        assert_eq!(order, row_order(id), "{id}: not deterministic");
        assert_ne!(
            order,
            [0, 1, 2, 3],
            "{id}: the rows are drawn in the options order"
        );
        for correct in 0..4 {
            let focused = order
                .iter()
                .position(|&index| index == correct)
                .expect("a permutation names every index");
            total += 1;
            if focused == correct {
                same += 1;
            }
        }
    }
    assert_eq!(total, 216);
    assert!(
        same > 0,
        "the shuffle always moved the focused row off the option index; that is a fixed offset, not a shuffle"
    );
    assert!(
        same * 2 < total,
        "the focused row kept the option index on {same} of {total} (trial, target) pairs"
    );
}
