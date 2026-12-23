// ABOUTME: Prove the presets section lists the saved presets and previews the resolved one.
// ABOUTME: Keep Launch off for a preview this client cannot create, and launch the rest once.
use super::*;
use crate::menu::Page;
use crate::rex::presets::{DeviceRef, Direction, Layout, Local, Located, Preset, Problem};
use crate::rex::tests::spaces::rex_device;
use crate::sidebar::layout_tests::fixture_window;
use spaceport_control_protocol::protocol::rex::{Effect, Outcome};
use std::prelude::v1::test;

use super::super::presets::{self as panel, Entry, Panel, ReadError};

/// The saved device every fixture preset binds by its label.
fn devices() -> [DeviceRef<'static>; 1] {
    [DeviceRef {
        label: "Lab",
        target: "127.0.0.1",
    }]
}

/// A machine that holds every directory and finds every agent, so a test
/// previews only what the preset itself asks for.
struct Everywhere;

impl Local for Everywhere {
    fn directory(&self, _directory: &str) -> Located {
        Located::Directory
    }

    fn agent(&self, _agent: &str) -> bool {
        true
    }
}

fn preset(name: &str, device: &str, directory: Option<&str>, layout: Layout) -> Preset {
    Preset {
        agent: None,
        arguments: Vec::new(),
        device: device.into(),
        directory: directory.map(str::to_owned),
        environment: Vec::new(),
        layout,
        name: name.into(),
    }
}

/// One row of the panel, from the preview the CLI prints for the same preset.
fn entry_against(preset: Preset, devices: &[DeviceRef<'_>]) -> Entry {
    let binding = preset.device.clone();
    let preview = preset.preview(devices, &Everywhere);
    Entry { binding, preview }
}

fn entry(preset: Preset) -> Entry {
    entry_against(preset, &devices())
}

fn identity() -> Vec<u8> {
    serde_json::json!({
        "account":"alex","api_revision":31,"endpoint":"unix:///run/user/1000/rex/server.sock",
        "host_id":"machine","instance_id":"fixture","rex_version":"1.0.1",
        "principal":{"uid":1000,"gid":10,"kind":"peer","transport":"unix"}
    })
    .to_string()
    .into_bytes()
}

/// A window on the Devices picker, with the saved device `Lab` and the preset
/// read answered with `entries` — the answer a read of the preset file gives.
fn picker(
    entries: Vec<Entry>,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
        // A loopback SSH target: a saved host the launcher can resolve, whose
        // dial fails at once instead of waiting on a single-label DNS lookup.
        let Ok(host) = Host::new("127.0.0.1", "Lab", &identity()) else {
            panic!("invalid fixture identity")
        };
        cx.global_mut::<Devices>().remember(host);
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(760.)));
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        view.command(crate::Command::Sessions, window, cx);
        assert_eq!(view.menu.page, Some(Page::Devices));
    });
    assert!(
        cx.update(|_, cx| cx.global_mut::<Devices>().answer_preset_read(Ok(entries))),
        "opening the picker read the presets"
    );
    cx.run_until_parked();
    redraw(cx);
    (view, cx)
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
}

/// Scrolls the picker's list to its end: the presets follow the saved devices
/// and the whole preview follows them, so the pointer reaches them only once
/// the list is scrolled to where they are, as it does in the window.
fn scroll_to_end(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update_in(cx, |view, _, cx| {
        let end = view.menu.devices_scroll.max_offset();
        view.menu.devices_scroll.set_offset(point(px(0.), -end.y));
        cx.notify();
    });
    redraw(cx);
}

/// Scrolls the preset at `index` into view and opens it with the pointer.
fn open_row(view: &Entity<SpaceportWindow>, index: usize, cx: &mut VisualTestContext) {
    scroll_to_end(view, cx);
    let selector: &'static str = Box::leak(format!("rex-preset-{index}").into_boxed_str());
    let Some(row) = cx.debug_bounds(selector) else {
        panic!("no preset row {index}")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    scroll_to_end(view, cx);
}

/// Clicks the open preview's Launch, once it is in view.
fn click_launch(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    scroll_to_end(view, cx);
    let Some(launch) = cx.debug_bounds("rex-preset-launch") else {
        panic!("no launch control")
    };
    cx.simulate_click(launch.center(), Modifiers::default());
}

/// A live device the panel's launch can be asked of: one verified fleet and
/// its own operation ledger, with nothing dialled.
fn live_device(cx: &mut App) {
    let mut monitor = rex_device();
    monitor.device = Some("127.0.0.1".into());
    monitor.publish(crate::rex::tests::sample());
    monitor.register(cx);
}

/// The action the keys are on, if any stops in the catalog rows.
fn keyed_action(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
) -> Option<CatalogAction> {
    view.read_with(cx, |view, _| view.menu.catalog_keys.action())
}

#[test]
fn an_older_read_does_not_replace_the_list_a_newer_one_answered() {
    let mut panel = Panel::default();
    let worker = || entry(preset("worker flood", "Lab", None, Layout::Single));
    panel.loaded(
        2,
        Ok(vec![entry(preset(
            "api review",
            "Lab",
            None,
            Layout::Single,
        ))]),
    );
    panel.show("api review");
    assert!(panel.opened().is_some());
    // A read that started earlier and resumes after answers nothing.
    panel.loaded(1, Ok(vec![worker()]));
    assert_eq!(panel.entries.as_ref().map(|entries| entries.len()), Some(1));
    assert!(panel.opened().is_some(), "the open preview stayed");
    // A newer read that no longer holds the open preset closes its preview.
    panel.loaded(3, Ok(vec![worker()]));
    assert!(panel.opened().is_none());
    assert!(panel.open.is_none());
}

#[gpui::test]
fn the_list_draws_a_row_per_preset_and_a_preview_only_once_one_is_opened(cx: &mut TestAppContext) {
    let api = entry(preset(
        "api review",
        "Lab",
        Some("/home/alex/api"),
        Layout::Single,
    ));
    let flood = entry(preset(
        "worker flood",
        "Lab",
        None,
        Layout::Split {
            direction: Direction::Columns,
            panes: 3,
        },
    ));
    // A row names the binding, the directory, the layout and the step count,
    // and says how many of those steps this client cannot create.
    assert_eq!(
        panel::row_detail(&api),
        fl!(
            "add-device-rex-presets-detail",
            device = "Lab",
            directory = "/home/alex/api",
            layout = fl!("add-device-rex-presets-layout-single"),
            steps = 2,
        )
    );
    assert_eq!(
        panel::summary(&api.preview),
        fl!("add-device-rex-presets-unsupported", count = 1)
    );
    assert_eq!(
        panel::row_detail(&flood),
        fl!(
            "add-device-rex-presets-detail",
            device = "Lab",
            directory = fl!("add-device-rex-presets-none"),
            layout = fl!("add-device-rex-presets-layout-columns", panes = 3),
            steps = 2,
        )
    );
    assert_eq!(
        panel::summary(&flood.preview),
        fl!("add-device-rex-presets-unsupported", count = 1)
    );
    // One default shell on a resolved device is the whole of what this client
    // can create, so that row reads as supported.
    let solo = entry(preset("solo", "Lab", None, Layout::Single));
    assert_eq!(panel::row_detail(&solo), {
        fl!(
            "add-device-rex-presets-detail",
            device = "Lab",
            directory = fl!("add-device-rex-presets-none"),
            layout = fl!("add-device-rex-presets-layout-single"),
            steps = 1,
        )
    });
    assert_eq!(
        panel::summary(&solo.preview),
        fl!("add-device-rex-presets-supported")
    );
    let (view, cx) = picker(vec![api, flood], cx);
    for selector in ["rex-presets", "rex-preset-0", "rex-preset-1"] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    // Nothing is opened yet, so no preview and no Launch are drawn.
    assert!(cx.debug_bounds("rex-preset-preview").is_none());
    assert!(cx.debug_bounds("rex-preset-launch").is_none());
    view.read_with(cx, |_, cx| {
        let devices = cx.global::<Devices>();
        assert_eq!(devices.presets.reads, 1, "one read answered the panel");
        assert!(devices.presets.open.is_none());
    });
}

#[gpui::test]
fn opening_a_preset_draws_the_preview_its_one_function_resolves(cx: &mut TestAppContext) {
    let mut api = preset("api review", "Lab", Some("/home/alex/api"), Layout::Single);
    api.agent = Some("claude".into());
    api.arguments = vec!["--model".into(), "opus".into()];
    api.environment = vec!["RUST_LOG".into(), "SPACEPORT_ENV".into()];
    let api = entry(api);
    // The preview fields come from the one preview function: the agent as its
    // name, its arguments as a count, the environment as names.
    let fields = panel::preview_fields(&api.preview);
    let value = |selector: &str| {
        fields
            .iter()
            .find(|(name, _, _)| *name == selector)
            .map(|(_, _, value)| value.clone())
    };
    assert_eq!(
        value("rex-preset-device"),
        Some(fl!(
            "add-device-rex-presets-preview-device",
            device = "Lab",
            target = fl!("devices-ssh", target = "127.0.0.1"),
        ))
    );
    assert_eq!(value("rex-preset-directory"), Some("/home/alex/api".into()));
    assert_eq!(value("rex-preset-agent"), Some("claude".into()));
    assert_eq!(
        value("rex-preset-arguments"),
        Some(fl!("add-device-rex-presets-preview-arguments", count = 2))
    );
    assert_eq!(
        value("rex-preset-environment"),
        Some(fl!(
            "add-device-rex-presets-preview-environment",
            names = "RUST_LOG, SPACEPORT_ENV"
        ))
    );
    assert_eq!(
        value("rex-preset-layout"),
        Some(fl!("add-device-rex-presets-layout-single"))
    );
    // No argument value and no environment value reaches the panel.
    assert!(
        !fields
            .iter()
            .any(|(_, _, value)| value.contains("opus") || value.contains('=')),
        "an argument or environment value reached the panel: {fields:?}"
    );
    let (view, cx) = picker(vec![api], cx);
    open_row(&view, 0, cx);
    for selector in [
        "rex-preset-preview",
        "rex-preset-device",
        "rex-preset-directory",
        "rex-preset-agent",
        "rex-preset-arguments",
        "rex-preset-environment",
        "rex-preset-layout",
        "rex-preset-step-0",
        "rex-preset-launch",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    // Every step the preview asks for is drawn, with its support.
    view.read_with(cx, |_, cx| {
        let devices = cx.global::<Devices>();
        let Some(open) = devices.presets.opened() else {
            panic!("no preview was opened")
        };
        assert_eq!(open.preview.name, "api review");
        assert_eq!(
            open.preview.target.as_deref(),
            Some("127.0.0.1"),
            "the resolved target is the saved device's own"
        );
        assert_eq!(open.preview.steps.len(), 5);
        assert!(!open.preview.every_step_supported());
        assert!(devices.presets.notice.is_none(), "nothing launched yet");
    });
}

#[gpui::test]
fn an_unsupported_step_keeps_launch_off_and_sends_nothing(cx: &mut TestAppContext) {
    let flood = entry(preset(
        "worker flood",
        "Lab",
        None,
        Layout::Split {
            direction: Direction::Columns,
            panes: 3,
        },
    ));
    // The unsupported step carries the reason this client cannot create it,
    // which is the problem the preview already names.
    let preview = &flood.preview;
    let unsupported = preview.steps.iter().filter(|step| !step.supported).count();
    assert_eq!(unsupported, 1);
    let text = panel::step_text("layout", false, &preview.problems);
    assert!(
        text.contains(&Problem::UnsupportedLayout.to_string()),
        "{text}"
    );
    let off = fl!(
        "add-device-rex-presets-launch-off",
        reason = crate::menu::devices::core_catalog::short(&Problem::UnsupportedLayout)
    );
    assert_eq!(panel::launch_off(preview), off);
    // The problem the step already names is not repeated above the steps.
    assert!(panel::other_problems(preview).is_empty());
    let (view, cx) = picker(vec![flood], cx);
    cx.update(|_, cx| live_device(cx));
    redraw(cx);
    open_row(&view, 0, cx);
    assert!(cx.debug_bounds("rex-preset-step-1").is_some());
    assert!(cx.debug_bounds("rex-preset-launch").is_some());
    assert!(cx.debug_bounds("rex-preset-launch-off").is_some());
    assert!(cx.debug_bounds("rex-preset-problem-0").is_none());
    // A disabled Launch takes no click and sends nothing.
    click_launch(&view, cx);
    cx.run_until_parked();
    view.read_with(cx, |_, cx| {
        assert!(cx.global::<Devices>().presets.notice.is_none());
        assert!(
            Monitor::find(None, cx).is_none(),
            "nothing was asked of Rex"
        );
    });
    // Asked anyway, the panel refuses it before anything is dispatched.
    view.update_in(cx, |view, window, cx| {
        view.launch_rex_preset_from_panel("worker flood", window, cx);
        assert_eq!(
            cx.global::<Devices>()
                .presets
                .notice
                .as_ref()
                .map(|notice| notice.text.to_string()),
            Some(off.clone())
        );
    });
    cx.run_until_parked();
    view.read_with(cx, |_, cx| {
        assert!(Monitor::find(None, cx).is_none(), "nothing was dispatched");
    });
    // Nor do the keys stop on it.
    view.update_in(cx, |view, _, cx| {
        view.menu.selected = Some(0);
        cx.notify();
    });
    redraw(cx);
    for _ in 0..5 {
        cx.simulate_keystrokes("down");
        assert!(
            !matches!(
                keyed_action(&view, cx),
                Some(CatalogAction::RexPresetLaunch(_))
            ),
            "a disabled Launch stopped the keys"
        );
    }
}

#[gpui::test]
fn a_stale_device_binding_names_its_problem_and_keeps_launch_off(cx: &mut TestAppContext) {
    let stale = entry(preset("api review", "forgotten", None, Layout::Single));
    let preview = &stale.preview;
    let Some(problem) = preview.problems.first() else {
        panic!("a stale binding is a problem")
    };
    assert_eq!(
        panel::summary(preview),
        fl!(
            "add-device-rex-presets-problem",
            problem = problem.to_string()
        )
    );
    // The row keeps the binding the file names while nothing resolved it.
    assert_eq!(
        panel::row_detail(&stale),
        fl!(
            "add-device-rex-presets-detail",
            device = "forgotten",
            directory = fl!("add-device-rex-presets-none"),
            layout = fl!("add-device-rex-presets-layout-single"),
            steps = 1,
        )
    );
    assert_eq!(preview.target, None);
    let (view, cx) = picker(vec![stale], cx);
    cx.update(|_, cx| live_device(cx));
    redraw(cx);
    open_row(&view, 0, cx);
    assert!(cx.debug_bounds("rex-preset-preview").is_some());
    assert!(cx.debug_bounds("rex-preset-problem-0").is_some());
    assert!(cx.debug_bounds("rex-preset-launch").is_some());
    assert!(cx.debug_bounds("rex-preset-launch-off").is_some());
    click_launch(&view, cx);
    cx.run_until_parked();
    view.read_with(cx, |_, cx| {
        assert!(cx.global::<Devices>().presets.notice.is_none());
        assert!(Monitor::current(cx).operation().ticket().is_none());
    });
}

#[test]
fn an_ambiguous_device_binding_names_its_problem_and_launches_nothing() {
    let crossed = [
        DeviceRef {
            label: "Lab",
            target: "127.0.0.1",
        },
        DeviceRef {
            label: "Lab",
            target: "lab.old",
        },
    ];
    let entry = entry_against(preset("api review", "Lab", None, Layout::Single), &crossed);
    let preview = &entry.preview;
    assert_eq!(preview.target, None);
    assert!(
        preview
            .problems
            .iter()
            .any(|problem| matches!(problem, Problem::AmbiguousDevice { .. })),
        "{:?}",
        preview.problems
    );
    assert_eq!(
        panel::summary(preview),
        fl!(
            "add-device-rex-presets-problem",
            problem = preview.problems[0].to_string()
        )
    );
    assert!(panel::launch_off(preview).contains("Lab"));
}

#[gpui::test]
fn no_presets_is_one_quiet_line_with_no_buttons(cx: &mut TestAppContext) {
    let (view, cx) = picker(Vec::new(), cx);
    assert!(cx.debug_bounds("rex-presets").is_some());
    assert!(cx.debug_bounds("rex-presets-empty").is_some());
    assert!(cx.debug_bounds("rex-preset-0").is_none());
    assert!(cx.debug_bounds("rex-preset-preview").is_none());
    assert!(cx.debug_bounds("rex-preset-launch").is_none());
    assert!(cx.debug_bounds("rex-presets-error").is_none());
    view.read_with(cx, |_, cx| {
        assert!(
            cx.global::<Devices>()
                .presets
                .entries
                .as_ref()
                .is_some_and(Vec::is_empty)
        );
    });
}

#[gpui::test]
fn a_refused_read_says_so_instead_of_claiming_an_empty_list(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(760.)));
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        view.command(crate::Command::Sessions, window, cx);
    });
    let refused = ReadError::Presets(crate::rex::presets::Error::UnsafePath);
    assert!(cx.update(|_, cx| { cx.global_mut::<Devices>().answer_preset_read(Err(refused)) }));
    cx.run_until_parked();
    redraw(cx);
    assert!(cx.debug_bounds("rex-presets-error").is_some());
    assert!(cx.debug_bounds("rex-presets-empty").is_none());
    assert!(cx.debug_bounds("rex-presets-reading").is_none());
}

#[gpui::test]
fn the_enabled_launch_asks_rex_once_for_the_resolved_device(cx: &mut TestAppContext) {
    let api = entry(preset("api review", "Lab", None, Layout::Single));
    let (view, cx) = picker(vec![api], cx);
    cx.update(|_, cx| live_device(cx));
    redraw(cx);
    open_row(&view, 0, cx);
    click_launch(&view, cx);
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        // The one workspace is recorded through the receipt ledger the control
        // request `preset launch` dispatches, on the device the binding
        // resolved to; the fixture device cannot be dialled, so the one write
        // it recorded never leaves and says so in the panel as in the window.
        let record = Monitor::current(cx).workspace_receipt();
        assert_eq!(record.outcome, Outcome::Undispatched);
        let Some(operation) = record.operation.clone() else {
            panic!("a launch names the operation it recorded")
        };
        assert_eq!(operation.effect, Effect::CreateWorkspace);
        // The receipt fingerprints the address: it never quotes the device.
        assert_ne!(operation.target, "127.0.0.1");
        assert!(Monitor::current(cx).operation().ticket().is_none());
        let Some(notice) = cx.global::<Devices>().presets.notice.clone() else {
            panic!("the panel reported nothing")
        };
        let Some((flash, _)) = view.flash_shown() else {
            panic!("no notice for the launch that never left")
        };
        assert_eq!(notice.text, flash.text);
        assert_eq!(flash.text.as_ref(), fl!("sidebar-rex-workspace-reconnect"));
    });
    redraw(cx);
    assert!(cx.debug_bounds("rex-preset-notice").is_some());
}

#[gpui::test]
fn a_second_ask_while_the_launch_is_out_keeps_its_record(cx: &mut TestAppContext) {
    let api = entry(preset("api review", "Lab", None, Layout::Single));
    let (view, cx) = picker(vec![api], cx);
    cx.update(|_, cx| live_device(cx));
    redraw(cx);
    open_row(&view, 0, cx);
    view.update_in(cx, |view, window, cx| {
        // The panel asks the same launch the control request answers with:
        // one creation on the resolved device, recorded before it is sent.
        view.launch_rex_preset_from_panel("api review", window, cx);
        let record = Monitor::current(cx).workspace_receipt();
        assert_eq!(record.outcome, Outcome::InFlight);
        let Some(operation) = record.operation.clone() else {
            panic!("a launch names the operation it recorded")
        };
        assert_eq!(operation.effect, Effect::CreateWorkspace);
        let Some(ticket) = Monitor::current(cx).operation().ticket().cloned() else {
            panic!("the launch is out")
        };
        assert_eq!(ticket.intent().target(), "127.0.0.1");
        assert_eq!(ticket.intent().effect(), Effect::CreateWorkspace);
        assert_eq!(
            cx.global::<Devices>()
                .presets
                .notice
                .as_ref()
                .map(|notice| notice.text.to_string()),
            Some(fl!("sidebar-rex-workspace-pending")),
            "the panel shows the launch the window asked for"
        );
        // A second ask while this one is out sends nothing and replaces no
        // receipt, and the panel says why.
        view.launch_rex_preset_from_panel("api review", window, cx);
        assert_eq!(
            Monitor::current(cx).workspace_receipt().operation,
            Some(operation)
        );
        assert_eq!(
            cx.global::<Devices>()
                .presets
                .notice
                .as_ref()
                .map(|notice| notice.text.to_string()),
            Some(crate::rex::presets::launch_message(
                &spaceport_rex_runtime::operation::Error::Pending
            )),
            "the panel names the refusal"
        );
        assert!(Monitor::current(cx).operation().ticket().is_some());
    });
}

#[gpui::test]
fn the_keys_reach_a_preset_row_its_preview_and_its_launch(cx: &mut TestAppContext) {
    let api = entry(preset("api review", "Lab", None, Layout::Single));
    let (view, cx) = picker(vec![api], cx);
    cx.update(|_, cx| live_device(cx));
    redraw(cx);
    // The pointer set the selection on a picker line, so the keys step into
    // the catalog rows from the last one.
    view.update_in(cx, |view, _, cx| {
        view.menu.selected = Some(0);
        cx.notify();
    });
    redraw(cx);
    let mut reached = false;
    for _ in 0..6 {
        cx.simulate_keystrokes("up");
        if keyed_action(&view, cx) == Some(CatalogAction::RexPreset("api review".into())) {
            reached = true;
            break;
        }
    }
    assert!(reached, "the keys select a preset row");
    cx.simulate_keystrokes("enter");
    redraw(cx);
    assert!(cx.debug_bounds("rex-preset-preview").is_some());
    let mut reached = false;
    for _ in 0..6 {
        cx.simulate_keystrokes("down");
        if keyed_action(&view, cx) == Some(CatalogAction::RexPresetLaunch("api review".into())) {
            reached = true;
            break;
        }
    }
    assert!(reached, "the keys select the enabled launch");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |_, cx| {
        let record = Monitor::current(cx).workspace_receipt();
        assert_eq!(record.outcome, Outcome::Undispatched);
        assert!(
            record
                .operation
                .is_some_and(|operation| operation.effect == Effect::CreateWorkspace),
            "the keys launched the preset's one workspace"
        );
    });
}
