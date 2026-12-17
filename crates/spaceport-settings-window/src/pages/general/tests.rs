// ABOUTME: Renders the General page with a GPUI test window.
// ABOUTME: Checks how controls report edits and when the page hides rows.
//! The General page drawn on its own: every control reports what it asks the
//! window to do, the rows the window hands in sit among the page's own, and the
//! rows this build cannot offer are left out.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::RefCell, rc::Rc};

/// Every report the page made, in the order its controls made them.
type Reports = Rc<RefCell<Vec<Report>>>;

struct Harness {
    reports: Reports,
    values: Values<'static>,
    /// Whether the window is typing into the chat width.
    editing: bool,
    /// The dropdown the page's own reports would leave open.
    open: Option<Dropdown>,
    /// Whether the `[chat.env]` field the window hands in was refused.
    chat_env_invalid: bool,
    /// Whether that field's Apply responds: the window is not saving.
    chat_env_enabled: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let values = Values {
            open: self.open.as_ref(),
            ..self.values
        };
        let editing = self.editing.then(|| Editing {
            input: div().child("800").into_any_element(),
            invalid: false,
        });
        let reports = self.reports.clone();
        let view = cx.entity().downgrade();
        div().size_full().p(px(20.)).child(general(
            look,
            values,
            editing,
            Supplied {
                app_icon_keys: app_icon::Keys {
                    focus: cx.focus_handle(),
                    on_key_down: Box::new(|_, _, _| {}),
                },
                chat_env: ChatEnv {
                    enabled: self.chat_env_enabled,
                    field: Some(supplied_row("chat-env-row")),
                    invalid: self.chat_env_invalid,
                },
                language: supplied_row("language-row"),
                startup: vec![supplied_row("startup-row")],
            },
            move |report, window, cx| {
                reports.borrow_mut().push(report.clone());
                // The window's own answer to the three the dropdown asks for.
                let next = match &report {
                    Report::Dropdown(DropdownReport::Open(field, options, selected)) => Some(Some(
                        Dropdown::open(*field, options.clone(), *selected, window, cx),
                    )),
                    Report::Dropdown(..) => Some(None),
                    _ => None,
                };
                let Some(next) = next else {
                    return;
                };
                let _ = view.update(cx, |this, cx| {
                    this.open = next;
                    cx.notify();
                });
            },
        ))
    }
}

/// A row the window draws, tall enough that the page's order shows in its
/// bounds.
fn supplied_row(id: &'static str) -> AnyElement {
    div()
        .debug_selector(move || id.into())
        .h(px(20.))
        .into_any_element()
}

/// The page with `values`, and every report its controls make.
fn harness<'a>(
    cx: &'a mut TestAppContext,
    values: Values<'static>,
) -> (Reports, &'a mut VisualTestContext) {
    harness_with_chat_env(cx, values, false, true)
}

/// The same, with the `[chat.env]` field the window hands in refused or held
/// back by a save.
fn harness_with_chat_env<'a>(
    cx: &'a mut TestAppContext,
    values: Values<'static>,
    chat_env_invalid: bool,
    chat_env_enabled: bool,
) -> (Reports, &'a mut VisualTestContext) {
    let reports = Reports::default();
    let recorded = reports.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        reports: recorded,
        values,
        editing: false,
        open: None,
        chat_env_invalid,
        chat_env_enabled,
    });
    cx.simulate_resize(size(px(960.), px(2400.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (reports, cx)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    cx.run_until_parked();
}

/// A click on a selector built from a table, which gpui can only look up by a
/// `'static` name.
fn click_named(cx: &mut VisualTestContext, selector: String) {
    click(cx, Box::leak(selector.into_boxed_str()));
}

/// The last report, taken off the list.
fn reported(reports: &Reports) -> Option<Report> {
    reports.borrow_mut().pop()
}

/// The page's values with every control live and nothing switched on.
fn values() -> Values<'static> {
    Values {
        app_icon: AppIcon::default(),
        chat: Chat {
            glide: false,
            launcher: ChatLauncher::default(),
            layout: ChatLayoutMode::default(),
            max_width: chat::DEFAULT_MAX_WIDTH,
            preview: None,
        },
        clipboard: Clipboard {
            copy_on_select: false,
            editable: true,
            gate: None,
            herdr: ClipboardToast::default(),
            overrides: ClipboardToastSettings::default(),
        },
        enabled: true,
        features: Features::default(),
        herdr_core_enabled: false,
        open: None,
        restart_required: false,
        rex_enabled: false,
        rex_restart_required: false,
        show_host_load: false,
        show_listening_ports: false,
        show_window_controls: false,
        skill_installed: false,
        smooth_scroll: false,
    }
}

/// Every switch reports the preference it flips.
#[gpui::test]
fn every_switch_reports_the_preference_it_flips(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    let feature = Feature::ALL[0];
    click(cx, "general-ports-toggle");
    assert!(matches!(
        reported(&reports),
        Some(Report::Preference(Preference::ShowListeningPorts(true)))
    ));
    click(cx, "general-host-load-toggle");
    assert!(matches!(
        reported(&reports),
        Some(Report::Preference(Preference::ShowHostLoad(true)))
    ));
    click(cx, "general-smooth-scroll-toggle");
    assert!(matches!(
        reported(&reports),
        Some(Report::Preference(Preference::SmoothScroll(true)))
    ));
    click(cx, "general-herdr-core-toggle");
    assert!(matches!(
        reported(&reports),
        Some(Report::Preference(Preference::HerdrCoreEnabled(true)))
    ));
    click_named(cx, format!("{}-toggle", feature.setting_id()));
    assert!(matches!(
        reported(&reports),
        Some(Report::Preference(Preference::Feature(flagged, _))) if flagged == feature
    ));
    // Full width is zero; a chat that is not full width keeps its default.
    click(cx, "general-chat-full-width-toggle");
    assert!(matches!(
        reported(&reports),
        Some(Report::Preference(Preference::ChatMaxWidth(0)))
    ));
    click(cx, "general-chat-glide-toggle");
    assert!(matches!(
        reported(&reports),
        Some(Report::Preference(Preference::ChatGlide(true)))
    ));
}

/// Every segmented control reports the preference it picks, and the width its
/// next step asks for.
#[gpui::test]
fn every_choice_control_reports_the_preference_it_picks(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "general-chat-layout-control-1");
    assert!(matches!(
        reported(&reports),
        Some(Report::Preference(Preference::ChatLayout(mode)))
            if mode == ChatLayoutMode::ALL[1]
    ));
    click(cx, "general-chat-launcher-control-1");
    assert!(matches!(
        reported(&reports),
        Some(Report::Preference(Preference::ChatLauncher(launcher)))
            if launcher == ChatLauncher::ALL[1]
    ));
    click(cx, "general-chat-width-control-plus");
    assert!(matches!(
        reported(&reports),
        Some(Report::Width(NumberChange::Commit(_)))
    ));
}

/// The rows that save through another file report that save: Herdr's for
/// copy-on-select, and the skill's own install or removal.
#[gpui::test]
fn every_shared_and_skill_control_reports_what_it_saves(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "general-copy-on-select-toggle");
    assert!(matches!(
        reported(&reports),
        Some(Report::Shared(SharedEdit::CopyOnSelect(true)))
    ));
    click(cx, "general-browser-skill-install");
    assert!(matches!(reported(&reports), Some(Report::Skill(true))));
}

/// The skill button offers the other state once the skill is installed.
#[gpui::test]
fn an_installed_skill_offers_its_removal(cx: &mut TestAppContext) {
    let installed = Values {
        skill_installed: true,
        ..values()
    };
    let (reports, cx) = harness(cx, installed);
    assert!(cx.debug_bounds("general-browser-skill-missing").is_none());
    click(cx, "general-browser-skill-remove");
    assert!(matches!(reported(&reports), Some(Report::Skill(false))));
}

/// A control the window cannot use reports nothing: the page dims it rather
/// than saving through it, and shows a reason only when the window gives one.
#[gpui::test]
fn a_control_the_window_cannot_use_reports_nothing(cx: &mut TestAppContext) {
    let gated = Values {
        clipboard: Clipboard {
            editable: false,
            gate: Some("Herdr's settings are unavailable."),
            ..values().clipboard
        },
        ..values()
    };
    let (reports, cx) = harness(cx, gated);
    assert!(cx.debug_bounds("general-copy-on-select-reason").is_some());
    click(cx, "general-copy-on-select-toggle");
    assert!(reported(&reports).is_none());

    // A save that failed disables the switch without a reason to show: the
    // file was read, so the row keeps its own description.
    let failing = Values {
        clipboard: Clipboard {
            editable: false,
            gate: None,
            ..values().clipboard
        },
        ..values()
    };
    let (reports, cx) = harness(cx, failing);
    assert!(cx.debug_bounds("general-copy-on-select-reason").is_none());
    assert!(
        cx.debug_bounds("general-copy-on-select-description")
            .is_some()
    );
    click(cx, "general-copy-on-select-toggle");
    assert!(reported(&reports).is_none());

    let closing = Values {
        enabled: false,
        ..values()
    };
    let (reports, cx) = harness(cx, closing);
    click(cx, "general-ports-toggle");
    assert!(reported(&reports).is_none());
    click(cx, "general-chat-layout-control-1");
    assert!(reported(&reports).is_none());
}

/// The rows this build cannot offer are left out: the chat rows without the
/// feature, the width while the chat is full width, and the restart note while
/// the opt-in matches the saved one.
#[gpui::test]
fn the_rows_this_build_cannot_offer_are_left_out(cx: &mut TestAppContext) {
    let no_chats = Values {
        features: Features {
            acp_chats: false,
            ..Features::default()
        },
        ..values()
    };
    let (_reports, cx) = harness(cx, no_chats);
    for id in [
        "general-chat-layout",
        "general-chat-full-width",
        "general-chat-launcher",
        "general-chat-glide",
        "general-chat-width",
    ] {
        assert!(cx.debug_bounds(id).is_none(), "{id}");
    }

    let full_width = Values {
        chat: Chat {
            max_width: 0,
            ..values().chat
        },
        ..values()
    };
    let (_reports, cx) = harness(cx, full_width);
    assert!(cx.debug_bounds("general-chat-full-width").is_some());
    assert!(cx.debug_bounds("general-chat-width").is_none());

    let (_reports, cx) = harness(cx, values());
    assert!(cx.debug_bounds("general-herdr-core-restart").is_none());

    let restarting = Values {
        restart_required: true,
        ..values()
    };
    let (_reports, cx) = harness(cx, restarting);
    assert!(cx.debug_bounds("general-herdr-core-restart").is_some());
}

/// The three rows the window draws itself are the page's first row under its
/// Interface section, the chat field after the chat rows, and startup last.
#[gpui::test]
fn the_window_supplies_three_of_the_pages_rows(cx: &mut TestAppContext) {
    let (_reports, cx) = harness(cx, values());
    let language = cx.debug_bounds("language-row").unwrap();
    let ports = cx.debug_bounds("general-ports").unwrap();
    let chat_env = cx.debug_bounds("chat-env-row").unwrap();
    let skill = cx.debug_bounds("general-browser-skill").unwrap();
    let startup = cx.debug_bounds("startup-row").unwrap();
    assert!(language.top() < ports.top(), "the language row leads");
    assert!(
        chat_env.top() > ports.top(),
        "the chat field follows the chat rows"
    );
    assert!(startup.top() > skill.top(), "startup closes the page");
}

/// The `[chat.env]` card is the page's paint around the field the window hands
/// in: it says why a refused text was refused, and its button asks the window
/// to apply what the field holds.
#[gpui::test]
fn the_chat_env_card_reports_its_apply(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    assert!(cx.debug_bounds("settings-chat-env").is_some());
    assert!(cx.debug_bounds("settings-chat-env-invalid").is_none());
    click(cx, "general-chat-env-apply");
    assert!(matches!(reported(&reports), Some(Report::ChatEnv)));

    let (_reports, cx) = harness_with_chat_env(cx, values(), true, true);
    assert!(
        cx.debug_bounds("settings-chat-env-invalid").is_some(),
        "a refused text shows why"
    );

    // A save in flight holds the button back rather than queueing another.
    let (reports, cx) = harness_with_chat_env(cx, values(), false, false);
    click(cx, "general-chat-env-apply");
    assert!(reported(&reports).is_none());
}

/// The card is left out without the chat feature its field is for.
#[gpui::test]
fn the_chat_env_card_shows_only_while_chats_are_on(cx: &mut TestAppContext) {
    let no_chats = Values {
        features: Features {
            acp_chats: false,
            ..Features::default()
        },
        ..values()
    };
    let (_reports, cx) = harness(cx, no_chats);
    assert!(cx.debug_bounds("settings-chat-env").is_none());
    assert!(cx.debug_bounds("general-chat-env-apply").is_none());
}

/// Every row search scrolls to is the catalog's, drawn by the page.
#[gpui::test]
fn every_catalogued_row_is_drawn(cx: &mut TestAppContext) {
    let (_reports, cx) = harness(cx, values());
    for entry in [
        &catalog::GENERAL_PORTS,
        &catalog::GENERAL_SMOOTH_SCROLL,
        &catalog::GENERAL_HERDR_CORE,
        &catalog::GENERAL_CHAT_LAYOUT,
        &catalog::GENERAL_CHAT_FULL_WIDTH,
        &catalog::GENERAL_CHAT_WIDTH,
        &catalog::GENERAL_CHAT_LAUNCHER,
        &catalog::GENERAL_CHAT_GLIDE,
        &catalog::GENERAL_COPY_ON_SELECT,
        &catalog::GENERAL_COPIED_TOAST,
        &catalog::GENERAL_CLIPBOARD_POSITION,
        &catalog::GENERAL_BROWSER_SKILL,
    ] {
        assert!(cx.debug_bounds(entry.id).is_some(), "{}", entry.id);
    }
    for &feature in Feature::ALL {
        assert!(
            cx.debug_bounds(feature.setting_id()).is_some(),
            "{}",
            feature.setting_id()
        );
    }
}

/// An override dropdown leads with Herdr's value, then Spaceport's choices,
/// and reports the entry picked for the window to read.
#[gpui::test]
fn an_override_dropdown_leads_with_herdrs_value(cx: &mut TestAppContext) {
    let (reports, cx) = harness(cx, values());
    click(cx, "general-copied-toast-control");
    let Some(Report::Dropdown(DropdownReport::Open(field, options, selected))) = reported(&reports)
    else {
        panic!("the dropdown did not open");
    };
    assert_eq!(field, DropdownField::ClipboardEnabled);
    assert_eq!(selected, 0, "Herdr's value is in force");
    assert_eq!(
        options.len(),
        1 + spaceport_settings::fields::on_off_messages().len()
    );
    assert!(
        options[0].starts_with("Use Herdr setting"),
        "{}",
        options[0]
    );
    assert_eq!(options[1], message("settings-on", &[]));
    click(cx, "general-copied-toast-control-option-2");
    assert!(matches!(
        reported(&reports),
        Some(Report::Dropdown(DropdownReport::Pick(
            DropdownField::ClipboardEnabled,
            2
        )))
    ));
}

/// The chat width draws the value a drag previews, and stepping from it asks
/// for the next one; a width being typed into belongs to the window, so the
/// page reports no edit for that click.
#[gpui::test]
fn the_chat_width_steps_from_the_value_it_shows(cx: &mut TestAppContext) {
    let previewing = Values {
        chat: Chat {
            preview: Some(NumberPreview {
                field: NumberField::ChatMaxWidth,
                value: 700.,
            }),
            ..values().chat
        },
        ..values()
    };
    let (reports, cx) = harness(cx, previewing);
    click(cx, "general-chat-width-control-plus");
    assert!(matches!(
        reported(&reports),
        Some(Report::Width(NumberChange::Commit(701.)))
    ));
    let field = cx.debug_bounds("general-chat-width-control-field").unwrap();
    cx.simulate_click(
        point(field.left() + px(10.), field.center().y),
        Default::default(),
    );
    cx.run_until_parked();
    assert!(matches!(reported(&reports), Some(Report::TypeWidth(700.))));
}

/// Every id the page names is a message in English, so none can go missing
/// from a language, and the chips of the override dropdowns are the settings
/// crate's own tables.
#[test]
fn every_id_the_page_names_is_a_message() {
    let none: &[&str] = &[];
    let ids = MESSAGE_IDS
        .iter()
        .copied()
        .chain(CLIPBOARD_POSITIONS.iter().map(|(_, id)| *id))
        .chain(spaceport_settings::fields::on_off_messages());
    for id in ids {
        // The page's ids are all argument-free messages; a new argument would
        // need a matching call-site change, so pin the empty slice.
        assert_eq!(
            spaceport_i18n::takes(id),
            Some(none),
            "{id} is not an argument-free message"
        );
    }
    // The entry that follows Herdr names the value Herdr has.
    assert_eq!(
        spaceport_i18n::takes("settings-use-herdr"),
        Some(&["value"] as &[&str])
    );
}
