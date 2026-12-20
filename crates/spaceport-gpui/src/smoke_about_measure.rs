// ABOUTME: Measures the About box's stage in a real native window for issue #1408.
// ABOUTME: Records first art, motion, memory, inactive states and the compact raster.
//! The release-mode review harness for the About box: one real window on the
//! machine's own display, driven by the app's own `poll_on_frame` display
//! callback and draw, with the numbers the issue's acceptance checks ask for
//! written as `ABOUT MEASURE` lines.
//!
//! Everything here is measured, not modelled: the box opens through its own
//! command, every frame is requested by the window's own About loop, painted by
//! the window's own draw, and resident memory is the process's own via
//! `sysinfo`. The counters are the build's `about::measure` hooks, which record
//! only while a harness begins a run.
//!
//! The run needs an awake display: the window's `CADisplayLink` does not tick
//! while the display sleeps, so the review command holds the display awake with
//! `caffeinate -u` (the session itself may stay locked).
//!
//! The legs are selected by the environment so a trial can run short:
//! `HERDR_ABOUT_MEASURE_SECONDS` (default 60), `HERDR_ABOUT_MEASURE_VIEWPORTS`
//! (default `505x627,1600x1000`) and `HERDR_ABOUT_MEASURE_SCENES` (default all
//! ten, or a comma-separated count). The release `about_review` test launches
//! this fixture; the method is written beside the numbers in
//! `docs/spaceport/evidence/about-review/README.md`.

use crate::about::{Palette, Scene, Style};
use crate::menu::Page;
use crate::sidebar::layout_tests::PaintedProbes;
use crate::smoke::*;
use crate::SpaceportWindow;
use anyhow::{Result, bail};
use gpui::*;
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Entry: the review measurements in one real window.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| {
        conclude(
            "ABOUT MEASURE native",
            "first art, motion, memory and the inactive states",
            verify(handle, cx).await,
        );
    })
    .detach();
}

/// How long one motion leg runs, in whole seconds.
fn motion_seconds() -> u64 {
    std::env::var("HERDR_ABOUT_MEASURE_SECONDS")
        .ok()
        .and_then(|value| value.parse().ok())
        .filter(|seconds| *seconds > 0)
        .unwrap_or(60)
}

/// The viewports the motion legs run at: the reference box and the largest
/// stage this app's panel gives.
fn viewports() -> Vec<(&'static str, f32, f32)> {
    let asked = std::env::var("HERDR_ABOUT_MEASURE_VIEWPORTS").unwrap_or_default();
    if asked.trim().is_empty() {
        return vec![("reference", 505., 627.), ("large", 1600., 1000.)];
    }
    asked
        .split(',')
        .filter_map(|one| {
            let (width, height) = one.trim().split_once('x')?;
            Some((
                "asked",
                width.trim().parse().ok()?,
                height.trim().parse().ok()?,
            ))
        })
        .collect()
}

/// The scenes the motion legs run, in display order.
fn scenes() -> Vec<Scene> {
    let asked = std::env::var("HERDR_ABOUT_MEASURE_SCENES").ok();
    match asked.as_deref().map(str::trim) {
        None | Some("") | Some("all") => Scene::ALL.to_vec(),
        Some(count) => {
            let count: usize = count.parse().unwrap_or(Scene::ALL.len());
            Scene::ALL.into_iter().take(count).collect()
        }
    }
}

/// One timer, on the executor's own time.
async fn wait(cx: &mut AsyncApp, duration: Duration) {
    cx.background_executor().timer(duration).await;
}

/// The process's resident set in KiB, read on a thread of its own: sampling on
/// the background executor would queue behind the stage's draw job and show up
/// in the worker's own tail.
async fn rss_kib(_cx: &mut AsyncApp) -> u64 {
    let pid = sysinfo::Pid::from_u32(std::process::id());
    let (sender, receiver) = futures_channel::oneshot::channel();
    std::thread::spawn(move || {
        let mut system = sysinfo::System::new();
        system.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::Some(&[pid]),
            true,
            sysinfo::ProcessRefreshKind::nothing().with_memory(),
        );
        let rss = system.process(pid).map_or(0, |process| process.memory() / 1024);
        let _ = sender.send(rss);
    });
    receiver.await.unwrap_or(0)
}

/// The nearest-rank percentile of `samples`, as the evidence table reports it.
fn percentile(samples: &[f64], p: usize) -> f64 {
    crate::about::measure::percentile(samples, p).unwrap_or(f64::NAN)
}

fn max(samples: &[f64]) -> f64 {
    samples.iter().copied().fold(f64::NAN, f64::max)
}

/// The stage's logical and device boxes at the window's current viewport.
fn stage_boxes(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
) -> Result<((u32, u32), (u32, u32))> {
    let boxes = handle.update(cx, |view, window, _| {
        let stage = view.about_stage_box(window.viewport_size());
        let scale = window.scale_factor();
        let logical = (
            f32::from(stage.width).round() as u32,
            f32::from(stage.height).round() as u32,
        );
        let device = (
            (f32::from(stage.width) * scale).round() as u32,
            (f32::from(stage.height) * scale).round() as u32,
        );
        (logical, device)
    })?;
    Ok(boxes)
}

/// Resizes the window's viewport and lets the platform settle.
async fn resize(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    width: f32,
    height: f32,
) -> Result<()> {
    handle.update(cx, |_, window, _| window.resize(size(px(width), px(height))))?;
    wait(cx, Duration::from_millis(250)).await;
    Ok(())
}

/// Makes the harness window the active one and waits until the platform says
/// it is. The inactive states measure a window the platform can deactivate: if
/// another window takes focus during the long run, the box is already hidden
/// before its own hide and the state read is the wrong one.
async fn activate(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    if handle.update(cx, |_, window, _| window.is_window_active())? {
        return Ok(());
    }
    // The window alone cannot become key while the app is not frontmost.
    cx.update(|cx| cx.activate(true));
    handle.update(cx, |_, window, _| window.activate_window())?;
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if handle.update(cx, |_, window, _| window.is_window_active())? {
            // The activation handler notifies the window on its own turn: let
            // that land before a quiet stretch starts counting.
            wait(cx, Duration::from_millis(100)).await;
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!("the window never became active; the run needs an awake display");
        }
        wait(cx, Duration::from_millis(20)).await;
    }
}

/// Opens the box on the ordinary route with `scene` and `style` posed, and
/// waits until that look's picture is on the stage.
async fn show_stage(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    scene: Scene,
    style: Style,
) -> Result<()> {
    handle.update(cx, |view, window, cx| -> Result<()> {
        if view.menu.page != Some(Page::About) {
            view.open_about(window, cx);
        }
        view.about.route = crate::about::Route::Document;
        view.about.scene = scene;
        view.about.style = style;
        view.about.palette = Palette::FullColor;
        view.about.paused = false;
        view.about.music_off = true;
        cx.notify();
        Ok(())
    })??;
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let shown = handle.update(cx, |view, _, cx| view.about_frame.read(cx).showing())?;
        if shown.is_some_and(|(now_scene, now_style, _)| now_scene == scene && now_style == style) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!("{scene:?} {style:?} never reached the stage");
        }
        wait(cx, Duration::from_millis(5)).await;
    }
}

/// Closes the box by its own command and waits until the page is gone.
async fn close_box(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |view, window, cx| -> Result<()> {
        if view.menu.page == Some(Page::About) {
            view.dismiss_menu(window, cx);
        }
        Ok(())
    })??;
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let open = handle.update(cx, |view, _, _| view.menu.page == Some(Page::About))?;
        if !open {
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!("the box did not close");
        }
        wait(cx, Duration::from_millis(5)).await;
    }
}

/// What one quiet stretch recorded. The host window keeps drawing its own
/// display-driven frames while About is open (`poll_on_frame` asks for one
/// every display frame); `host_renders` counts those, and `requested`,
/// `presented`, `worker` and `notifies` are what the About box itself did.
/// `lost_activation` marks a stretch the window stopped being active in: the
/// box correctly hides when that happens, so the stretch measured the desktop,
/// not the box.
#[derive(Debug, Default)]
struct Quiet {
    host_renders: usize,
    lost_activation: bool,
    notifies: u64,
    presented: u64,
    requested: u64,
    worker: usize,
}

impl Quiet {
    /// Whether the box itself asked for nothing, presented nothing, drew
    /// nothing and notified nothing.
    fn idle(&self) -> bool {
        self.requested == 0 && self.presented == 0 && self.worker == 0 && self.notifies == 0
    }
}

/// Watches `duration` of the running window with the counters cleared.
async fn quiet_for(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    notifies: &Rc<Cell<u64>>,
    duration: Duration,
) -> Result<Quiet> {
    let was_active = handle.update(cx, |_, window, _| window.is_window_active())?;
    crate::about::measure::begin();
    let before = notifies.get();
    wait(cx, duration).await;
    let snapshot = crate::about::measure::snapshot();
    crate::about::measure::end();
    let lost_activation =
        was_active && !handle.update(cx, |_, window, _| window.is_window_active())?;
    Ok(Quiet {
        host_renders: snapshot.render.len(),
        lost_activation,
        notifies: notifies.get().saturating_sub(before),
        presented: snapshot.presented,
        requested: snapshot.requested,
        worker: snapshot.worker.len(),
    })
}

/// Measures one quiet stretch with the window held active, retrying a stretch
/// another window took focus away in: the box hides itself when the window
/// stops being active, so that stretch measured the desktop, not the box.
async fn quiet_while_active(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    notifies: &Rc<Cell<u64>>,
    duration: Duration,
) -> Result<Quiet> {
    let mut attempt = 0;
    loop {
        activate(handle, cx).await?;
        let quiet = quiet_for(handle, cx, notifies, duration).await?;
        attempt += 1;
        if !quiet.lost_activation || attempt == 3 {
            return Ok(quiet);
        }
    }
}

/// Installs the About display callback the window's own `poll_on_frame` runs:
/// on every display frame while the box is open, hand its clocks the time and
/// let the stage ask for the picture it wants. The fixture runs with
/// `--sidebar-test`, whose window skips the app's general poll loop (it
/// reconnects daemons and polls terminals); the About callback itself is the
/// same `advance_about` call.
fn install_display_loop(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
) -> Result<()> {
    fn frame(this: WeakEntity<SpaceportWindow>, window: &mut Window, cx: &mut App) {
        let alive = this.update(cx, |view, cx| {
            if view.menu.page == Some(Page::About) {
                view.advance_about(window, cx);
            }
        });
        if alive.is_ok() {
            window.on_next_frame(move |window, cx| frame(this, window, cx));
        }
    }
    with_root(handle, cx, |view, window, _| -> Result<()> {
        let this = view.downgrade();
        window.on_next_frame(move |window, cx| frame(this, window, cx));
        Ok(())
    })?;
    Ok(())
}

/// The measurements, start to finish.
async fn verify(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    activate(handle, cx).await?;
    wait(cx, Duration::from_millis(400)).await;
    let (scale, active, viewport) = handle.update(cx, |_, window, _| {
        (
            window.scale_factor(),
            window.is_window_active(),
            window.viewport_size(),
        )
    })?;
    eprintln!(
        "ABOUT MEASURE build version={} profile={} os={} arch={} scale={scale} active={active} viewport={}x{}",
        crate::APP_VERSION,
        env!("SPACEPORT_BUILD_PROFILE"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        f32::from(viewport.width),
        f32::from(viewport.height),
    );
    if !active {
        bail!("the window never became active on this display; the run needs an awake display");
    }
    let notifies = Rc::new(Cell::new(0u64));
    let counted = notifies.clone();
    with_root(handle, cx, |view, _, cx| -> Result<()> {
        cx.observe(view, move |_, _| counted.set(counted.get() + 1))
            .detach();
        Ok(())
    })?;

    install_display_loop(handle, cx)?;
    let mut exceeded = Vec::new();
    first_art(handle, cx, &mut exceeded).await?;
    for (name, width, height) in viewports() {
        resize(handle, cx, width, height).await?;
        for style in [Style::Vector, Style::Pixel] {
            for scene in scenes() {
                motion_leg(handle, cx, name, scene, style, &mut exceeded).await?;
            }
        }
    }
    memory(handle, cx, &mut exceeded).await?;
    inactive(handle, cx, &notifies, &mut exceeded).await?;
    if exceeded.is_empty() {
        return Ok(());
    }
    bail!(
        "{} review target(s) exceeded: {}",
        exceeded.len(),
        exceeded.join(" | ")
    )
}

/// Thirty opens at the reference box: when first art reaches the stage with the
/// NFO already painted, and that nothing was decoded or played to open.
async fn first_art(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    exceeded: &mut Vec<String>,
) -> Result<()> {
    resize(handle, cx, 505., 627.).await?;
    crate::about::measure::begin();
    let publisher = crate::i18n::fl!(
        "about-publisher",
        name = crate::constants::WINDOW_TITLE,
        publisher = crate::about::PUBLISHER
    );
    let mut samples = Vec::new();
    let mut nfo_without_art = 0usize;
    let mut silent_opens = 0usize;
    for _ in 0..30 {
        crate::about::measure::opening();
        let opened = with_root(handle, cx, |view, window, cx| -> Result<bool> {
            view.update(cx, |view, cx| view.open_about(window, cx));
            // The first paint after the open: the NFO is already on the panel
            // and the stage has no picture yet.
            cx.default_global::<PaintedProbes>().0.clear();
            window.draw(cx).clear(cx);

            let painted = cx.global::<PaintedProbes>().0.contains_key(&publisher);
            let without_art = view.read(cx).about_frame.read(cx).showing().is_none();
            Ok(painted && without_art)
        })?;
        if opened {
            nfo_without_art += 1;
        }
        let quiet = handle.update(cx, |view, _, _| {
            view.about.music_off && view.about_music.heard().is_none()
        })?;
        if quiet {
            silent_opens += 1;
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        let art = loop {
            if let Some(milliseconds) = crate::about::measure::art_ms() {
                break milliseconds;
            }
            if Instant::now() >= deadline {
                bail!("no first art within 2 s of an open");
            }
            wait(cx, Duration::from_millis(1)).await;
        };
        samples.push(art);
        close_box(handle, cx).await?;
        wait(cx, Duration::from_millis(10)).await;
    }
    crate::about::measure::end();
    eprintln!(
        "ABOUT MEASURE first_art scale={scale} n={} p50_ms={:.2} p95_ms={:.2} max_ms={:.2} nfo_without_art={nfo_without_art} silent_opens={silent_opens}",
        samples.len(),
        percentile(&samples, 50),
        percentile(&samples, 95),
        max(&samples),
        scale = handle.update(cx, |_, window, _| window.scale_factor())?,
    );
    if nfo_without_art != samples.len() {
        exceeded.push(format!(
            "the NFO waited for art on {} of {} opens",
            samples.len() - nfo_without_art,
            samples.len()
        ));
    }
    if silent_opens != samples.len() {
        exceeded.push(format!(
            "{} opens decoded or played sound",
            samples.len() - silent_opens
        ));
    }
    let p95 = percentile(&samples, 95);
    if p95 > 150. {
        exceeded.push(format!("first art p95 {p95:.2} ms over 150 ms"));
    }
    Ok(())
}

/// One motion leg: the box runs at its own 30 fps rate for `seconds`, driven by
/// the window's display callback, and every request is compared with what
/// reached the stage before the next request could replace it.
async fn motion_leg(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    viewport: &str,
    scene: Scene,
    style: Style,
    exceeded: &mut Vec<String>,
) -> Result<()> {
    let seconds = motion_seconds();
    show_stage(handle, cx, scene, style).await?;
    let (logical, device) = stage_boxes(handle, cx)?;
    let scale = handle.update(cx, |_, window, _| window.scale_factor())?;
    crate::about::measure::begin();
    // The leg only watches the window's own loop: nothing of the harness runs
    // on the box's threads while the worker's time is being measured.
    wait(cx, Duration::from_secs(seconds)).await;
    // Let the last request asked for before the end land, so a picture still
    // in flight is not counted as a missed deadline.
    let drain = Instant::now() + Duration::from_millis(200);
    while Instant::now() < drain {
        let snapshot = crate::about::measure::snapshot();
        if snapshot.requested <= snapshot.presented {
            break;
        }
        wait(cx, Duration::from_millis(5)).await;
    }
    let snapshot = crate::about::measure::snapshot();
    crate::about::measure::end();
    let missed = snapshot.requested.saturating_sub(snapshot.presented);
    let missed_pct = if snapshot.requested == 0 {
        100.
    } else {
        missed as f64 * 100. / snapshot.requested as f64
    };
    let ui_p95 = percentile(&snapshot.advance, 95)
        + percentile(&snapshot.finish, 95)
        + percentile(&snapshot.render, 95)
        + percentile(&snapshot.paint, 95);
    eprintln!(
        "ABOUT MEASURE motion viewport={viewport} stage={}x{} device={}x{} scale={scale} style={style:?} scene={scene:?} seconds={seconds} requested={} presented={} missed={missed} missed_pct={missed_pct:.2} worker_n={} worker_p50_ms={:.2} worker_p95_ms={:.2} worker_max_ms={:.2} advance_p95_ms={:.2} finish_p95_ms={:.2} render_p95_ms={:.2} paint_p50_ms={:.2} paint_p95_ms={:.2} ui_p95_ms={ui_p95:.2}",
        logical.0,
        logical.1,
        device.0,
        device.1,
        snapshot.requested,
        snapshot.presented,
        snapshot.worker.len(),
        percentile(&snapshot.worker, 50),
        percentile(&snapshot.worker, 95),
        max(&snapshot.worker),
        percentile(&snapshot.advance, 95),
        percentile(&snapshot.finish, 95),
        percentile(&snapshot.render, 95),
        percentile(&snapshot.paint, 50),
        percentile(&snapshot.paint, 95),
    );
    if snapshot.requested == 0 {
        bail!("no frame was asked for in a motion leg");
    }
    if missed_pct >= 2. {
        exceeded.push(format!(
            "{viewport} {scene:?} {style:?}: {missed_pct:.2}% missed deadlines"
        ));
    }
    let worker_p95 = percentile(&snapshot.worker, 95);
    if worker_p95 > 22. {
        exceeded.push(format!(
            "{viewport} {scene:?} {style:?}: worker p95 {worker_p95:.2} ms over 22 ms"
        ));
    }
    if ui_p95 > 4. {
        exceeded.push(format!(
            "{viewport} {scene:?} {style:?}: UI presentation p95 {ui_p95:.2} ms over 4 ms"
        ));
    }
    Ok(())
}

/// Memory: the incremental cost of one visible session against the window's
/// own baseline, and whether 100 switches and 50 open/close cycles climb.
async fn memory(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    exceeded: &mut Vec<String>,
) -> Result<()> {
    close_box(handle, cx).await?;
    resize(handle, cx, 1600., 1000.).await?;
    wait(cx, Duration::from_millis(500)).await;
    let baseline = rss_kib(cx).await;
    crate::about::measure::begin();
    show_stage(handle, cx, Scene::OuterTrack, Style::Vector).await?;
    let mut session_peak = 0u64;
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(6) {
        wait(cx, Duration::from_millis(250)).await;
        session_peak = session_peak.max(rss_kib(cx).await);
    }
    let session_end = rss_kib(cx).await;
    // A hundred looks: each changes the scene, treatment or palette, and the
    // window's own loop asks for, lands and retires a picture for it.
    for at in 0..100usize {
        handle.update(cx, |view, _, cx| {
            view.about.scene = Scene::ALL[at % Scene::ALL.len()];
            view.about.style = if at % 2 == 0 {
                Style::Vector
            } else {
                Style::Pixel
            };
            view.about.palette = Palette::ALL[at % Palette::ALL.len()];
            cx.notify();
        })?;
        wait(cx, Duration::from_millis(80)).await;
    }
    wait(cx, Duration::from_millis(300)).await;
    let switched = rss_kib(cx).await;
    let dropped = handle.update(cx, |view, _, cx| view.about_frame.read(cx).dropped())?;
    // Fifty open/close cycles: each opens long enough for the stage to ask for,
    // land and paint a picture, and closes by the box's own route.
    let mut cycles = Vec::new();
    for at in 0..50usize {
        with_root(handle, cx, |view, window, cx| -> Result<()> {
            view.update(cx, |view, cx| view.open_about(window, cx));
            Ok(())
        })?;
        wait(cx, Duration::from_millis(80)).await;
        close_box(handle, cx).await?;
        wait(cx, Duration::from_millis(10)).await;
        if at == 24 || at == 49 {
            cycles.push(rss_kib(cx).await);
        }
    }
    wait(cx, Duration::from_millis(500)).await;
    let final_rss = rss_kib(cx).await;
    crate::about::measure::end();
    let incremental = session_peak.saturating_sub(baseline);
    eprintln!(
        "ABOUT MEASURE memory baseline_kib={baseline} session_peak_kib={session_peak} session_end_kib={session_end} incremental_kib={incremental} switched_100_kib={switched} cycles_25_kib={} cycles_50_kib={} final_kib={final_rss} final_incremental_kib={} dropped_textures={dropped}",
        cycles.first().copied().unwrap_or(0),
        cycles.last().copied().unwrap_or(0),
        final_rss.saturating_sub(baseline),
    );
    if incremental > 48 * 1024 {
        exceeded.push(format!(
            "one visible session cost {incremental} KiB over 48 MiB"
        ));
    }
    if final_rss.saturating_sub(baseline) > 48 * 1024 {
        exceeded.push(format!(
            "after fifty cycles the box held {} KiB over baseline",
            final_rss.saturating_sub(baseline)
        ));
    }
    if dropped < 100 {
        exceeded.push(format!(
            "a hundred switches dropped only {dropped} textures"
        ));
    }
    Ok(())
}

/// The inactive states: a paused, reduced-motion, hidden or closed box asks
/// nothing of the stage, presents nothing and notifies nothing; a still answers
/// a direct state or size change; and a hidden or closed box makes no sound.
async fn inactive(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    notifies: &Rc<Cell<u64>>,
    exceeded: &mut Vec<String>,
) -> Result<()> {
    resize(handle, cx, 505., 627.).await?;
    activate(handle, cx).await?;
    show_stage(handle, cx, Scene::OuterTrack, Style::Vector).await?;

    // Paused: the picture holds and nothing of the box moves.
    handle.update(cx, |view, _, cx| {
        view.about.toggle_motion();
        cx.notify();
    })?;
    wait(cx, Duration::from_millis(200)).await;
    let quiet = quiet_while_active(handle, cx, notifies, Duration::from_secs(2)).await?;
    eprintln!(
        "ABOUT MEASURE inactive state=paused requested={} presented={} worker={} notifies={} host_renders={}",
        quiet.requested, quiet.presented, quiet.worker, quiet.notifies, quiet.host_renders
    );
    if !quiet.idle() {
        exceeded.push(format!("a paused box did work of its own: {quiet:?}"));
    }
    // A direct state change still draws one picture.
    crate::about::measure::begin();
    handle.update(cx, |view, _, cx| {
        view.about.toggle_style();
        cx.notify();
    })?;
    wait(cx, Duration::from_millis(300)).await;
    let changed = crate::about::measure::snapshot();
    crate::about::measure::end();
    if changed.presented == 0 {
        exceeded.push("a style change while paused drew no picture".into());
    }
    // So does a size change.
    crate::about::measure::begin();
    resize(handle, cx, 800., 600.).await?;
    wait(cx, Duration::from_millis(300)).await;
    let resized = crate::about::measure::snapshot();
    crate::about::measure::end();
    if resized.presented == 0 {
        exceeded.push("a resize while paused drew no picture".into());
    }

    // Reduced motion: the picture is a composed still, and a state change is
    // the only thing that draws.
    cx.update(|cx| cx.set_reduce_motion(true));
    handle.update(cx, |view, _, cx| {
        view.about.paused = false;
        view.about.toggle_style();
        cx.notify();
    })?;
    wait(cx, Duration::from_millis(400)).await;
    let quiet = quiet_while_active(handle, cx, notifies, Duration::from_secs(2)).await?;
    eprintln!(
        "ABOUT MEASURE inactive state=reduced requested={} presented={} worker={} notifies={} host_renders={}",
        quiet.requested, quiet.presented, quiet.worker, quiet.notifies, quiet.host_renders
    );
    if !quiet.idle() {
        exceeded.push(format!(
            "a reduced-motion box did work of its own: {quiet:?}"
        ));
    }
    crate::about::measure::begin();
    handle.update(cx, |view, _, cx| {
        view.about.toggle_style();
        cx.notify();
    })?;
    wait(cx, Duration::from_millis(300)).await;
    let changed = crate::about::measure::snapshot();
    crate::about::measure::end();
    if changed.presented == 0 {
        exceeded.push("a style change under reduced motion drew no picture".into());
    }
    cx.update(|cx| cx.set_reduce_motion(false));

    // Closed: nothing moves, and the box holds no song.
    close_box(handle, cx).await?;
    wait(cx, Duration::from_millis(200)).await;
    let quiet = quiet_while_active(handle, cx, notifies, Duration::from_millis(1500)).await?;
    let silent = handle.update(cx, |view, _, _| {
        view.about_music.heard().is_none() && view.about.music_off
    })?;
    eprintln!(
        "ABOUT MEASURE inactive state=closed requested={} presented={} worker={} notifies={} host_renders={} silent={silent}",
        quiet.requested, quiet.presented, quiet.worker, quiet.notifies, quiet.host_renders
    );
    if !quiet.idle() || !silent {
        exceeded.push(format!(
            "a closed box did work or held sound: {quiet:?} silent={silent}"
        ));
    }

    hidden(handle, cx, notifies, exceeded).await
}

/// Hidden last: the box gives the song back when the window goes away, asks
/// nothing while hidden, and resumes the song when the window comes back.
async fn hidden(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    notifies: &Rc<Cell<u64>>,
    exceeded: &mut Vec<String>,
) -> Result<()> {
    activate(handle, cx).await?;
    show_stage(handle, cx, Scene::OuterTrack, Style::Vector).await?;
    // Ask for sound at zero volume, so the device opens and the song runs while
    // the machine stays quiet.
    handle.update(cx, |view, _, cx| {
        view.about.set_volume(0);
        view.about.start_music();
        cx.notify();
    })?;
    let deadline = Instant::now() + Duration::from_secs(4);
    loop {
        let (heard, stopped) = handle.update(cx, |view, _, _| {
            (
                view.about_music.heard().is_some(),
                view.about.stopped.is_some(),
            )
        })?;
        if heard || stopped {
            break;
        }
        if Instant::now() >= deadline {
            bail!("the box asked for its song and neither played nor stopped");
        }
        wait(cx, Duration::from_millis(20)).await;
    }
    let (heard, stopped) = handle.update(cx, |view, _, _| {
        (view.about_music.heard().is_some(), view.about.stopped)
    })?;
    if !heard {
        eprintln!("ABOUT MEASURE inactive state=hidden sound=unavailable stopped={stopped:?}");
        return Ok(());
    }
    let frozen = handle.update(cx, |view, _, _| view.about.scene_time.seconds())?;
    // The window goes away: the app hides, the platform reports the window
    // inactive, and the box's own visibility handler runs. (Minimizing did not
    // change the window's active state on this locked session.)
    activate(handle, cx).await?;
    cx.update(|cx| cx.hide());
    // The visibility handler runs on the platform's own notification, not the
    // hide call: wait for the box to say it hid instead of a fixed pause.
    let hide_deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if handle.update(cx, |view, _, _| view.about.hidden)? {
            break;
        }
        if Instant::now() >= hide_deadline {
            break;
        }
        wait(cx, Duration::from_millis(20)).await;
    }
    let hidden = handle.update(cx, |view, window, _| {
        (
            view.about.hidden,
            window.is_window_active(),
            view.about_music.heard().is_none(),
            !view.about.music_off,
        )
    })?;
    let quiet = quiet_for(handle, cx, notifies, Duration::from_secs(2)).await?;
    eprintln!(
        "ABOUT MEASURE inactive state=hidden hidden={} active={} song_stopped={} consent_kept={} requested={} presented={} worker={} notifies={} host_renders={}",
        hidden.0,
        hidden.1,
        hidden.2,
        hidden.3,
        quiet.requested,
        quiet.presented,
        quiet.worker,
        quiet.notifies,
        quiet.host_renders
    );
    if !hidden.0 {
        exceeded.push("hiding the app did not hide the box".into());
    }
    if !hidden.2 {
        exceeded.push("a hidden box kept playing its song".into());
    }
    if !quiet.idle() {
        exceeded.push(format!("a hidden box did work of its own: {quiet:?}"));
    }
    // The window comes back: the song is asked for again at the frozen phase.
    cx.update(|cx| cx.activate(true));
    activate(handle, cx).await?;
    wait(cx, Duration::from_millis(500)).await;
    let deadline = Instant::now() + Duration::from_secs(4);
    let resumed = loop {
        let (hidden, heard) = handle.update(cx, |view, _, _| {
            (view.about.hidden, view.about_music.heard().is_some())
        })?;
        if !hidden && heard {
            break true;
        }
        if Instant::now() >= deadline {
            break false;
        }
        wait(cx, Duration::from_millis(20)).await;
    };
    let after = handle.update(cx, |view, _, _| view.about.scene_time.seconds())?;
    eprintln!(
        "ABOUT MEASURE inactive state=shown resumed={resumed} frozen_scene={frozen:.3} shown_scene={after:.3}"
    );
    if !resumed {
        exceeded.push("the box did not resume its song when the window came back".into());
    }
    close_box(handle, cx).await?;
    Ok(())
}
