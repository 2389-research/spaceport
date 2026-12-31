// ABOUTME: QA-20's contact sheet: one treatment's twenty §12 fixtures at 1×, 2× and fractional Mono.
// ABOUTME: Ignored by default: with HERDR_TEST_IDENTITY_SHEET_DIR set, writes one PNG per scale.

//! QA-20 asks for the twenty distinct forms each treatment gives the PRD's §12
//! fixtures, at 1× and 2× display scale and at fractional scale in Mono, at
//! rest — as a human-readable sheet rather than only pinned GPUI tests.
//!
//! The sheet is drawn through the real badge painter (`paint::badge`) in a
//! GPUI headless window (`HeadlessAppContext` with the Linux `WgpuHeadlessRenderer`
//! and the real `CosmicTextSystem`), one column of twenty labelled fixtures per
//! capture, and written to `HERDR_TEST_IDENTITY_SHEET_DIR` only when that
//! variable names a directory. Nothing is written or dialled otherwise.

use super::*;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIXTURES, commit_at};
use gpui::{
    AnyWindowHandle, Context, HeadlessAppContext, Render, Window, div, prelude::*, px, rgb, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// The size every part is measured and drawn at.
const TEXT_SIZE: f32 = 12.;
/// The width of the pane each fixture's plate is measured as the corner of:
/// big enough that LY-01's height and area ceilings hold the expanded plate
/// (a 405 × 118 Silk plate needs 295 px of height and 398,250 px² of area).
const CELL_WIDTH: f32 = 1_400.;
/// The height of that pane.
const CELL_HEIGHT: f32 = 320.;
/// The width of the label column beside each plate.
const LABEL_WIDTH: f32 = 340.;
/// The gap between a cell's label and its plate, between columns and rows.
const GAP: f32 = 12.;
/// The padding around the whole sheet.
const PAD: f32 = 16.;
/// The fixtures per sheet row: two columns of ten rows keep a 2× capture (about
/// 7,100 × 6,700 px) under the headless renderer's 8,192 px texture limit.
const COLUMNS: usize = 2;

/// What each fixture's plate reads: the label example the sheets print for
/// row 01, with the row's own ordinal so twenty rows are told apart by more
/// than their mark.
fn words(
    index: usize,
) -> (
    &'static str,
    &'static str,
    Option<usize>,
    Option<&'static str>,
) {
    ("Sidebar rewrite", "tinyboi", Some(index + 1), None)
}

/// The label column's text for fixture `index` (counted from zero): the
/// fixture's identity as the §12 table states it.
fn row_label(index: usize) -> String {
    let fixture = &FIXTURES[index];
    format!(
        "{:02}  dye {}  sign {}  slot {}  H {}",
        index + 1,
        fixture.dye,
        fixture.sign,
        fixture.slot,
        fixture.hash
    )
}

/// One treatment's twenty fixtures at one capture.
struct Sheet {
    color_mode: ColorMode,
    config: crate::config::Config,
    rows: Vec<measure::Placement>,
    theme: crate::config::Theme,
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ink = Ink {
            color_mode: self.color_mode,
            mono: &self.config.terminal,
            project: &self.config.sidebar,
            text_size: TEXT_SIZE,
            theme: &self.theme,
            opaque: false,
            tint: Tint::Theme,
            animates: false,
        };
        let cell = |index: usize, placement: &measure::Placement| {
            div()
                .flex()
                .flex_row()
                .gap(px(GAP))
                .child(
                    div()
                        .w(px(LABEL_WIDTH))
                        .text_size(px(13.))
                        .text_color(rgb(self.theme.foreground))
                        .child(row_label(index)),
                )
                .child(
                    div()
                        .relative()
                        .w(px(CELL_WIDTH))
                        .h(px(CELL_HEIGHT))
                        .child(paint::badge(placement, None, &[], &ink)),
                )
        };
        let rows = self.rows.chunks(COLUMNS).enumerate().map(|(row, chunk)| {
            let cells = chunk
                .iter()
                .enumerate()
                .map(|(column, placement)| cell(row * COLUMNS + column, placement));
            div().flex().flex_row().gap(px(GAP)).children(cells)
        });
        div()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .p(px(PAD))
            .w(px(sheet_width()))
            .bg(rgb(self.theme.background))
            .children(rows)
    }
}

/// One capture: the scale factor and the colour mode the sheet is drawn at.
fn scales() -> [(f32, ColorMode); 3] {
    [
        (1.0, ColorMode::Full),
        (2.0, ColorMode::Full),
        (1.5, ColorMode::Monochrome),
    ]
}

/// The width of the whole sheet: two columns of label + cell.
fn sheet_width() -> f32 {
    let columns = COLUMNS as f32;
    PAD * 2. + columns * (LABEL_WIDTH + GAP + CELL_WIDTH) + (columns - 1.) * GAP
}

/// The height of the whole sheet: ten rows of cells.
fn sheet_height() -> f32 {
    let rows = FIXTURES.len().div_ceil(COLUMNS) as f32;
    PAD * 2. + rows * CELL_HEIGHT + (rows - 1.) * GAP
}

/// A treatment's short name for the capture file names: its ID and the name
/// [`shipped::SHIPPED`] gives it, or a bare treatment name for one the list does
/// not carry.
fn treatment_slug(treatment: Treatment) -> String {
    match shipped::SHIPPED
        .iter()
        .find(|(id, _)| *id == treatment.id())
    {
        Some((id, name)) => format!("{id:02}-{name}"),
        None => format!("treatment-{:02}", treatment.id()),
    }
}

/// Writes `image` to `directory/name` as a PNG.
fn write_png(image: &image::RgbaImage, directory: &Path, name: &str) -> PathBuf {
    let path = directory.join(name);
    image
        .save(&path)
        .unwrap_or_else(|error| panic!("writing {}: {error}", path.display()));
    path
}

/// The contact sheet for one treatment at one scale, captured and written to
/// `directory`.
fn capture(
    context: &mut HeadlessAppContext,
    config: &crate::config::Config,
    theme: &crate::config::Theme,
    treatment: Treatment,
    scale: f32,
    color_mode: ColorMode,
    directory: &Path,
) -> (PathBuf, image::RgbaImage) {
    let height = sheet_height();
    let width = sheet_width();
    let usable = Rect::new(0., 0., CELL_WIDTH, CELL_HEIGHT);
    let (config_for_build, theme_for_build) = (config.clone(), theme.clone());
    let handle = context
        .open_window(size(px(width), px(height)), move |window, cx| {
            let mut rows = Vec::with_capacity(FIXTURES.len());
            for index in 0..FIXTURES.len() {
                let (headline, host, tab, code) = words(index);
                let identity = commit_at(index, headline, host, tab, code, treatment);
                let run = |role: Role, text: &str, at: f32| {
                    shaped(window, &config_for_build, role, text, at)
                };
                let placement = place(
                    &identity,
                    &Inputs {
                        advance: &run,
                        obstacles: &[],
                        rtl: false,
                        start: Density::Expanded,
                        text_size: TEXT_SIZE,
                        usable,
                    },
                )
                .unwrap_or_else(|| {
                    panic!(
                        "fixture {:02} fits a {CELL_WIDTH} × {CELL_HEIGHT} cell at {treatment:?}",
                        index + 1
                    )
                });
                assert_eq!(
                    placement.display.density,
                    Density::Expanded,
                    "fixture {:02} folds at {treatment:?}",
                    index + 1
                );
                rows.push(placement);
            }
            cx.new(|_| Sheet {
                color_mode,
                config: config_for_build.clone(),
                rows,
                theme: theme_for_build.clone(),
            })
        })
        .expect("a headless window opens");
    let any = AnyWindowHandle::from(handle);
    context.simulate_window_scale_factor_change(any, scale);
    // Two draws: the first lays the composition out, the second paints it.
    for _ in 0..2 {
        context
            .update_window(any, |_, window, cx| {
                window.draw(cx).clear(cx);
            })
            .expect("the sheet window draws");
        context.run_until_parked();
    }
    let image = context
        .capture_screenshot(any)
        .expect("the headless renderer captures the sheet");
    context
        .update_window(any, |_, window, _| window.remove_window())
        .expect("the sheet window closes");
    let path = write_png(
        &image,
        directory,
        &format!(
            "{}-{}.png",
            treatment_slug(treatment),
            scale_name(scale, color_mode)
        ),
    );
    (path, image)
}

/// The file-name label for one scale and colour mode: `1x-full`, `2x-full`,
/// `1.5x-mono`.
fn scale_name(scale: f32, color_mode: ColorMode) -> String {
    let mode = match color_mode {
        ColorMode::Full => "full",
        ColorMode::Monochrome => "mono",
        ColorMode::Tinted => "tinted",
    };
    format!("{scale}x-{mode}")
}

/// The contact sheet for every shipped treatment: twenty fixtures per column,
/// labelled with their fixtures, at 1×, 2× and 1.5× Mono. The treatments it
/// draws are the one declared list [`shipped::SHIPPED`], so a treatment that
/// lands is captured without editing this test.
#[::std::prelude::v1::test]
#[ignore = "renders PNGs: set HERDR_TEST_IDENTITY_SHEET_DIR and run with --ignored"]
fn the_contact_sheet_renders_twenty_fixtures_at_both_scales_and_fractional_mono() {
    let root = PathBuf::from(
        std::env::var("HERDR_TEST_IDENTITY_SHEET_DIR")
            .expect("HERDR_TEST_IDENTITY_SHEET_DIR names where the sheets are written"),
    );
    std::fs::create_dir_all(&root).expect("the sheet directory is created");
    let config = crate::config::Config::default();
    let theme = crate::config::Theme::default();
    let mut context = HeadlessAppContext::with_platform(
        Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("DejaVu Sans")),
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    for (id, _) in shipped::SHIPPED {
        let treatment = Treatment::new(*id).expect("a shipped treatment id");
        for (scale, color_mode) in scales() {
            let (path, image) = capture(
                &mut context,
                &config,
                &theme,
                treatment,
                scale,
                color_mode,
                &root,
            );
            let (width, height) = image.dimensions();
            assert!(
                width > 100 && height > 1000,
                "{}: the sheet drew nothing ({width}×{height})",
                path.display()
            );
        }
    }
}
