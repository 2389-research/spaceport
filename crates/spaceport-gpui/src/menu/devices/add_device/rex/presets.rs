// ABOUTME: Show the saved Rex presets beside the saved devices, with the resolved preview.
// ABOUTME: Offer Launch only for a preview this client can create, on the preset launch path.
//! The Presets section of the Devices picker. A saved preset is read-only
//! here: one row names its binding, directory and steps, and opening a row
//! draws the preview `Preset::preview` resolves — the answer
//! `spaceport rex preset show` prints, from the one function. Launch is drawn
//! only for a preview that resolved to one saved device and asks for no step
//! this client cannot create, and it calls the launch the control request
//! `RexOp::LaunchPreset` answers, so neither path sends more than one default
//! shell.

use super::{CatalogAction, Devices, device_lines};
use crate::menu::devices::core_catalog::short;
use crate::rex::presets::{self, DeviceRef, Direction, Layout, Machine, Preview, Problem};
use crate::window::Flash;
use crate::{SpaceportWindow, i18n::fl};
use gpui::{prelude::*, *};
use spaceport_widgets::accessibility;

/// One saved preset as the panel shows it: the binding its file names and the
/// preview that resolves it against the saved devices and this machine.
pub(super) struct Entry {
    /// The device binding the preset file names, which the row keeps showing
    /// when the preview resolved it to no saved device.
    pub(super) binding: String,
    pub(super) preview: Preview,
}

/// Why one read of the presets could not be shown: the preset file or the
/// saved catalog, kept whole so the panel words the refusal by variant.
#[derive(Debug, thiserror::Error)]
pub(super) enum ReadError {
    #[error(transparent)]
    Presets(#[from] presets::Error),
    /// The read went away before any answer came (a test never answering).
    #[cfg(test)]
    #[error("the preset read did not answer")]
    Abandoned,
}

/// What one read of the presets answers: the rows to show, or the reason the
/// read was refused.
pub(super) type Read = Result<Vec<Entry>, ReadError>;

#[derive(Default)]
pub(super) struct Panel {
    /// The newest read an answer was applied from, so a read that resumes
    /// after a later one has nothing to say.
    applied: Option<u64>,
    /// The presets the last read answered, in file order. Absent until a read
    /// has answered.
    pub(super) entries: Option<Vec<Entry>>,
    /// The words a failed read is shown with.
    error: Option<String>,
    /// What the last launch of the open preset answered, in the window's own
    /// notice words.
    pub(super) notice: Option<Flash>,
    /// The preset whose resolved preview is drawn beneath the list, by name.
    pub(super) open: Option<String>,
    /// The preset reads a panel has started, which an answer is numbered by.
    pub(super) reads: u64,
}

impl Panel {
    /// The preset `name` as the last read answered it.
    fn shown(&self, name: &str) -> Option<&Entry> {
        self.entries
            .as_ref()?
            .iter()
            .find(|entry| entry.preview.name == name)
    }

    /// The preview drawn beneath the list, when the list still holds the
    /// preset it was opened for.
    pub(super) fn opened(&self) -> Option<&Entry> {
        self.shown(self.open.as_deref()?)
    }

    /// Opens one preset's preview beneath the list. A name the list does not
    /// hold closes the preview rather than drawing nothing under a selection.
    pub(super) fn show(&mut self, name: &str) {
        self.open = self.shown(name).map(|_| name.to_owned());
        self.notice = None;
    }

    /// Applies the answer to read `read`. A later answer is the list, so a
    /// slow read cannot put back what a newer one replaced; a preview whose
    /// preset left the list closes with it.
    pub(super) fn loaded(&mut self, read: u64, answer: Read) {
        if self.applied.is_some_and(|applied| read <= applied) {
            return;
        }
        self.applied = Some(read);
        match answer {
            Ok(entries) => {
                let still_listed = self
                    .open
                    .as_ref()
                    .is_none_or(|open| entries.iter().any(|entry| entry.preview.name == *open));
                if !still_listed {
                    self.open = None;
                    self.notice = None;
                }
                self.entries = Some(entries);
                self.error = None;
            }
            Err(error) => self.error = Some(read_failure(&error)),
        }
    }

    /// Shows what a settled launch answered under the preset it was for, when
    /// that preset is the one whose preview is open.
    fn report(&mut self, preset: &str, flash: Flash) {
        if self.open.as_deref() == Some(preset) {
            self.notice = Some(flash);
        }
    }
}

/// Reads every saved preset and resolves its preview against the saved
/// devices. Run on the background executor: it reads the state directory, the
/// saved catalog and what this machine holds at each directory and agent.
pub(super) fn read() -> Read {
    read_entries().map_err(ReadError::Presets)
}

fn read_entries() -> Result<Vec<Entry>, presets::Error> {
    let hosts = crate::rex::hosts::load()?;
    let saved = presets::load()?;
    let devices: Vec<DeviceRef<'_>> = hosts
        .iter()
        .map(|host| DeviceRef {
            label: &host.label,
            target: &host.target,
        })
        .collect();
    let local = Machine::here();
    Ok(saved
        .iter()
        .map(|preset| Entry {
            binding: preset.device.clone(),
            preview: preset.preview(&devices, &local),
        })
        .collect())
}

/// Why a read of the preset file was refused, in the panel's words. Matched
/// by variant, never by its message: the log's sentence is not the panel's.
fn read_failure(error: &ReadError) -> String {
    match error {
        ReadError::Presets(presets::Error::Hosts(_)) => fl!("add-device-rex-load"),
        ReadError::Presets(presets::Error::Schema { .. }) => {
            fl!("add-device-rex-presets-schema")
        }
        ReadError::Presets(_) => fl!("add-device-rex-presets-load"),
        #[cfg(test)]
        ReadError::Abandoned => fl!("add-device-rex-presets-load"),
    }
}

impl Devices {
    /// Reads the saved presets and resolves every preview off the UI thread.
    /// The answer replaces the list the panel shows, unless a newer read has
    /// already answered.
    pub(in crate::menu) fn refresh_presets(&mut self, cx: &mut App) {
        self.presets.reads += 1;
        let number = self.presets.reads;
        let job = self.start_preset_job(async { read() }, cx);
        cx.spawn(async move |cx| {
            let answer = job.await;
            cx.update(|cx| {
                if cx.has_global::<Self>() {
                    cx.global_mut::<Self>().presets.loaded(number, answer);
                }
            });
        })
        .detach();
    }
}

impl SpaceportWindow {
    /// Reads the presets again, which the picker asks when it opens and a
    /// catalog write asks when the saved devices change: a preview resolves
    /// against those devices, so its binding can go stale while the app runs.
    pub(in crate::menu) fn refresh_rex_presets(&mut self, cx: &mut Context<Self>) {
        if cx.has_global::<Devices>() {
            cx.update_global::<Devices, _>(|devices, cx| devices.refresh_presets(cx));
        }
    }

    /// Opens one preset's resolved preview beneath the list, which is what a
    /// click or Enter on its row asks for.
    pub(in crate::menu::devices) fn open_rex_preset(&mut self, name: &str, cx: &mut Context<Self>) {
        if !cx.has_global::<Devices>() {
            return;
        }
        cx.global_mut::<Devices>().presets.show(name);
        cx.notify();
    }

    /// Launches the open preset's one workspace. A preview that names a step
    /// this client cannot create, or a device its binding did not resolve to,
    /// is refused here before anything is asked of Rex; a launch that is sent
    /// is the control request's own, and its receipt is shown in the panel.
    pub(in crate::menu::devices) fn launch_rex_preset_from_panel(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prepared = match cx
            .try_global::<Devices>()
            .and_then(|d| d.presets.shown(name))
        {
            Some(entry) => {
                let preview = &entry.preview;
                match preview
                    .target
                    .clone()
                    .filter(|_| preview.every_step_supported())
                {
                    Some(target) => Ok((target, preview.name.clone())),
                    None => Err(launch_off(preview)),
                }
            }
            None => return,
        };
        let notice = match prepared {
            Ok((target, name)) => match self.launch_rex_preset(Some(&target), &name, window, cx) {
                Ok(()) => Flash::hint(fl!("sidebar-rex-workspace-pending")),
                Err(error) => Flash::warning(presets::launch_message(&error)),
            },
            Err(reason) => Flash::warning(reason),
        };
        if cx.has_global::<Devices>() {
            cx.global_mut::<Devices>().presets.notice = Some(notice);
        }
        cx.notify();
    }

    /// Shows what a launch that settled answered under the preset it was for.
    /// The control request reports the same words as a flash.
    pub(crate) fn report_rex_preset_launch(
        &mut self,
        preset: &str,
        flash: Flash,
        cx: &mut Context<Self>,
    ) {
        if !cx.has_global::<Devices>() {
            return;
        }
        cx.global_mut::<Devices>().presets.report(preset, flash);
        cx.notify();
    }

    /// The Presets section: one row per saved preset in the saved-device rows'
    /// language, then the resolved preview of the open one.
    pub(in crate::menu::devices) fn render_rex_presets(&self, cx: &Context<Self>) -> Div {
        let Some(devices) = cx.try_global::<Devices>() else {
            return div();
        };
        let panel = &devices.presets;
        let theme = &self.theme;
        let mut section = div()
            .debug_selector(|| "rex-presets".into())
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .border_t_1()
            .border_color(rgb(theme.active))
            .pt_2()
            .child(self.runtime_heading(fl!("add-device-rex-presets")));
        if let Some(error) = panel.error.clone() {
            section = section.child(
                div()
                    .debug_selector(|| "rex-presets-error".into())
                    .text_color(crate::menu::danger(theme))
                    .child(error),
            );
        }
        let Some(entries) = &panel.entries else {
            if panel.error.is_none() {
                section = section.child(
                    div()
                        .debug_selector(|| "rex-presets-reading".into())
                        .text_color(rgb(theme.muted))
                        .child(fl!("add-device-rex-presets-reading")),
                );
            }
            return section;
        };
        if entries.is_empty() {
            return section.child(
                div()
                    .debug_selector(|| "rex-presets-empty".into())
                    .text_color(rgb(theme.muted))
                    .child(fl!("add-device-rex-presets-empty")),
            );
        }
        for (index, entry) in entries.iter().enumerate() {
            section = section.child(self.preset_row(index, entry, cx));
        }
        match panel.opened() {
            Some(entry) => section.child(self.preset_preview(entry, panel.notice.clone(), cx)),
            None => section,
        }
    }

    /// One saved preset's row: its name, how much of it this client can
    /// create, and the binding, directory, layout and steps beneath it.
    fn preset_row(&self, index: usize, entry: &Entry, cx: &Context<Self>) -> Div {
        let preview = &entry.preview;
        let detail = row_detail(entry);
        let summary = summary(preview);
        let theme = &self.theme;
        let tone = rgb(if preview.every_step_supported() {
            theme.ink(theme.palette[2])
        } else {
            theme.ink(theme.palette[3])
        });
        let small = px(self.config.ui.size * 0.85);
        let row = div()
            .id(("rex-preset", index))
            .debug_selector(move || format!("rex-preset-{index}"))
            .role(Role::Button)
            .aria_label(format!("{} · {detail}", preview.name))
            .flex()
            .flex_col()
            .min_w_0()
            .py_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .min_w_0()
                    .child(div().min_w_0().truncate().child(preview.name.clone()))
                    .child(
                        div()
                            .flex_none()
                            .text_size(small)
                            .text_color(tone)
                            .child(summary),
                    ),
            )
            .child(
                div()
                    .truncate()
                    .text_size(small)
                    .text_color(rgb(theme.muted))
                    .child(detail),
            );
        self.catalog_row(row, CatalogAction::RexPreset(preview.name.clone()), cx)
    }

    /// The resolved preview of the one open preset: its fields, every step
    /// with its support, the problems a step does not name, and Launch.
    fn preset_preview(
        &self,
        entry: &Entry,
        notice: Option<Flash>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let preview = &entry.preview;
        let theme = &self.theme;
        let small = px(self.config.ui.size * 0.85);
        let warn = rgb(theme.ink(theme.palette[3]));
        let mut block = div()
            .id("rex-preset-preview")
            .debug_selector(|| "rex-preset-preview".into())
            .flex()
            .flex_col()
            .gap_1()
            .mt_1()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(preview.name.clone()),
            );
        for (selector, label, value) in preview_fields(preview) {
            block = block.child(field_row(self, selector, label, value));
        }
        for (index, problem) in other_problems(preview).into_iter().enumerate() {
            block = block.child(
                div()
                    .debug_selector(move || format!("rex-preset-problem-{index}"))
                    .text_size(small)
                    .text_color(warn)
                    .child(problem.to_string()),
            );
        }
        for (index, step) in preview.steps.iter().enumerate() {
            block = block.child(
                div()
                    .debug_selector(move || format!("rex-preset-step-{index}"))
                    .flex()
                    .items_start()
                    .gap_1()
                    .min_w_0()
                    .text_size(small)
                    .text_color(if step.supported {
                        rgb(theme.muted)
                    } else {
                        warn
                    })
                    .child(
                        div()
                            .flex_none()
                            .child(if step.supported { "✓" } else { "✗" }),
                    )
                    .child(div().min_w_0().child(step_text(
                        step.name,
                        step.supported,
                        &preview.problems,
                    ))),
            );
        }
        let ready = preview.target.is_some() && preview.every_step_supported();
        block = block.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .pt_1()
                .child(self.preset_launch(preview, ready, cx))
                .child(
                    div()
                        .min_w_0()
                        .text_size(small)
                        .text_color(rgb(theme.muted))
                        .child(fl!("add-device-rex-presets-launch-note")),
                ),
        );
        if !ready {
            block = block.child(
                div()
                    .debug_selector(|| "rex-preset-launch-off".into())
                    .text_size(small)
                    .text_color(warn)
                    .child(launch_off(preview)),
            );
        }
        if let Some(notice) = notice {
            block = block.child(
                div()
                    .debug_selector(|| "rex-preset-notice".into())
                    .text_size(small)
                    .text_color(rgb(notice.accent(theme)))
                    .child(notice.text.clone()),
            );
        }
        block
    }

    /// The Launch control. A preview this client can create offers a button
    /// the keys reach; any other keeps it visible, says why beneath it, and
    /// leaves it out of the keys' stops.
    fn preset_launch(&self, preview: &Preview, ready: bool, cx: &Context<Self>) -> Div {
        let theme = &self.theme;
        let launch = fl!("add-device-rex-presets-launch");
        let button = div()
            .id("rex-preset-launch")
            .debug_selector(|| "rex-preset-launch".into())
            .role(Role::Button)
            .aria_label(launch.clone())
            .px(px(12.))
            .py(px(6.))
            .rounded(px(crate::config::corners::CONTROL))
            .border_1()
            .border_color(rgb(theme.active))
            .when(ready, |button| {
                button
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(theme.active)))
                    .child(launch.clone())
            })
            .when(!ready, |button| {
                accessibility::disabled(button, true)
                    .text_color(rgb(theme.muted))
                    .child(launch.clone())
            });
        if ready {
            self.catalog_row(
                button,
                CatalogAction::RexPresetLaunch(preview.name.clone()),
                cx,
            )
        } else {
            div().child(button)
        }
    }
}

/// One field of the resolved preview: its label, and what it holds.
fn field_row(
    window: &SpaceportWindow,
    selector: &'static str,
    label: String,
    value: String,
) -> Div {
    div()
        .debug_selector(move || selector.to_owned())
        .flex()
        .items_start()
        .gap_2()
        .min_w_0()
        .text_size(px(window.config.ui.size * 0.85))
        .child(
            div()
                .flex_none()
                .w(px(74.))
                .text_color(rgb(window.theme.muted))
                .child(label),
        )
        .child(div().min_w_0().truncate().child(value))
}

/// A preset row's dim detail: the device binding, the directory it names, its
/// panes and how many steps it asks for. The binding the file names stands in
/// while the preview resolved it to no saved device.
pub(super) fn row_detail(entry: &Entry) -> String {
    let preview = &entry.preview;
    fl!(
        "add-device-rex-presets-detail",
        device = preview.device.as_deref().unwrap_or(entry.binding.as_str()),
        directory = preview
            .directory
            .clone()
            .unwrap_or_else(|| fl!("add-device-rex-presets-none")),
        layout = layout_word(preview.layout),
        steps = preview.steps.len(),
    )
}

/// A preset row's short count: the steps this client cannot create, or the
/// first problem that stops it when it names no such step.
pub(super) fn summary(preview: &Preview) -> String {
    let unsupported = preview.steps.iter().filter(|step| !step.supported).count();
    if unsupported > 0 {
        return fl!("add-device-rex-presets-unsupported", count = unsupported);
    }
    match preview.problems.first() {
        Some(problem) => fl!("add-device-rex-presets-problem", problem = short(problem)),
        None => fl!("add-device-rex-presets-supported"),
    }
}

fn layout_word(layout: Layout) -> String {
    match layout {
        Layout::Single => fl!("add-device-rex-presets-layout-single"),
        Layout::Split { direction, panes } => match direction {
            Direction::Columns => fl!("add-device-rex-presets-layout-columns", panes = panes),
            Direction::Rows => fl!("add-device-rex-presets-layout-rows", panes = panes),
        },
    }
}

/// Every field of the resolved preview in the order it draws them: a selector
/// the preview names it by, its label and what it holds. Arguments stay a
/// count and the environment stays names, never their values.
pub(super) fn preview_fields(preview: &Preview) -> Vec<(&'static str, String, String)> {
    let none = || fl!("add-device-rex-presets-none");
    let device = match (&preview.device, &preview.target) {
        (Some(label), Some(target)) => {
            let (title, detail) = device_lines(target, label);
            fl!(
                "add-device-rex-presets-preview-device",
                device = title,
                target = detail
            )
        }
        _ => fl!("add-device-rex-presets-preview-unresolved"),
    };
    let mut fields = vec![
        (
            "rex-preset-device",
            fl!("add-device-rex-presets-field-device"),
            device,
        ),
        (
            "rex-preset-directory",
            fl!("add-device-rex-presets-field-directory"),
            preview.directory.clone().unwrap_or_else(none),
        ),
        (
            "rex-preset-agent",
            fl!("add-device-rex-presets-field-agent"),
            preview.agent.clone().unwrap_or_else(none),
        ),
    ];
    if preview.arguments > 0 {
        fields.push((
            "rex-preset-arguments",
            fl!("add-device-rex-presets-field-arguments"),
            fl!(
                "add-device-rex-presets-preview-arguments",
                count = preview.arguments
            ),
        ));
    }
    if !preview.environment.is_empty() {
        fields.push((
            "rex-preset-environment",
            fl!("add-device-rex-presets-field-environment"),
            fl!(
                "add-device-rex-presets-preview-environment",
                names = preview.environment.join(", ")
            ),
        ));
    }
    fields.push((
        "rex-preset-layout",
        fl!("add-device-rex-presets-field-layout"),
        layout_word(preview.layout),
    ));
    fields
}

/// The words a step of the plan draws with: a name this client has a word
/// for, then the reason it cannot create that step when it cannot.
pub(super) fn step_text(name: &str, supported: bool, problems: &[Problem]) -> String {
    let label = match name {
        "workspace" => fl!("add-device-rex-presets-step-workspace"),
        "directory" => fl!("add-device-rex-presets-step-directory"),
        "agent" => fl!("add-device-rex-presets-step-agent"),
        "arguments" => fl!("add-device-rex-presets-step-arguments"),
        "environment" => fl!("add-device-rex-presets-step-environment"),
        "layout" => fl!("add-device-rex-presets-step-layout"),
        // A step this client has no word for shows as the preview names it.
        other => other.to_owned(), // i18n: data
    };
    match supported {
        true => label,
        false => match step_problem(name, problems) {
            Some(problem) => fl!(
                "add-device-rex-presets-step-reason",
                step = label,
                reason = problem.to_string()
            ),
            None => label,
        },
    }
}

/// The problem that stops one step, which the preview lists among its own.
fn step_problem<'a>(name: &str, problems: &'a [Problem]) -> Option<&'a Problem> {
    problems.iter().find(|problem| {
        matches!(
            (problem, name),
            (Problem::UnsupportedDirectory, "directory")
                | (Problem::UnsupportedAgent, "agent")
                | (Problem::UnsupportedArguments, "arguments")
                | (Problem::UnsupportedEnvironment, "environment")
                | (Problem::UnsupportedLayout, "layout")
        )
    })
}

/// Every problem the preview lists that a step does not already name, in the
/// order it lists them.
pub(super) fn other_problems(preview: &Preview) -> Vec<&Problem> {
    preview
        .problems
        .iter()
        .filter(|problem| {
            !matches!(
                problem,
                Problem::UnsupportedDirectory
                    | Problem::UnsupportedAgent
                    | Problem::UnsupportedArguments
                    | Problem::UnsupportedEnvironment
                    | Problem::UnsupportedLayout
            )
        })
        .collect()
}

/// Why Launch is off for this preview, in the preview's own words: the first
/// problem it lists, or a binding that resolved to no single saved device.
pub(super) fn launch_off(preview: &Preview) -> String {
    match preview.problems.first() {
        Some(problem) => fl!("add-device-rex-presets-launch-off", reason = short(problem)),
        None => fl!("add-device-rex-presets-launch-unresolved"),
    }
}
