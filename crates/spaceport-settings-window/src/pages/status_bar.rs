//! Status bar: a switch per item, and how a shown button draws. Network
//! quality keeps its existing visibility key, which also stops its sampling.
//!
//! The page draws the values it is handed and reports the preference a control
//! changes through `on_edit`; only the window that owns the settings saves it.

use crate::ui;
use gpui::{prelude::*, *};
use spaceport_i18n::message;
use spaceport_settings::Theme;
use spaceport_settings::catalog;
use spaceport_settings::preferences::Preference;
use spaceport_settings::status_bar::{AwakeScope, Button, Edit, StatusBar};
use std::rc::Rc;

/// The message naming the page's section.
const SECTION: &str = "settings-status-bar-section-items";
/// The message explaining the page's rows.
const NOTE: &str = "settings-status-bar-note";
/// Each choice of a segmented control, with the message naming it.
const SCOPES: [(AwakeScope, &str); 2] = [
    (AwakeScope::Display, "settings-status-bar-awake-display"),
    (AwakeScope::System, "settings-status-bar-awake-system"),
];
const STYLES: [(Button, &str); 2] = [
    (Button::Label, "settings-status-bar-with-label"),
    (Button::Icon, "settings-status-bar-icon-only"),
];

/// What a control asks the window to save.
type OnEdit = Rc<dyn Fn(Preference, &mut Window, &mut App)>;

/// The choices of a segmented control in the language shown.
fn choices<T: Copy>(choices: &[(T, &str)]) -> Vec<(T, String)> {
    choices
        .iter()
        .map(|&(value, id)| (value, message(id, &[])))
        .collect()
}

/// A status bar button row: its catalog entry, control ids, current value
/// and edit.
struct ButtonRow {
    entry: &'static catalog::Entry,
    toggle: &'static str,
    style: &'static str,
    current: Button,
    edit: fn(Button) -> Edit,
}

impl ButtonRow {
    /// The rows the page draws, over the buttons the bar shows.
    fn all(items: &StatusBar) -> [Self; 3] {
        [
            Self {
                entry: &catalog::STATUS_THEME,
                toggle: "status-theme-toggle",
                style: "status-theme-style",
                current: items.theme,
                edit: Edit::Theme,
            },
            Self {
                entry: &catalog::STATUS_SHORTCUTS,
                toggle: "status-shortcuts-toggle",
                style: "status-shortcuts-style",
                current: items.shortcuts,
                edit: Edit::Shortcuts,
            },
            Self {
                entry: &catalog::STATUS_REPORT_ISSUE,
                toggle: "status-report-issue-toggle",
                style: "status-report-issue-style",
                current: items.report_issue,
                edit: Edit::ReportIssue,
            },
        ]
    }
}

/// The Status bar page: a switch per item, a segmented choice of what the
/// awake cup keeps up, and, for each button, whether it shows and how.
pub fn status_bar(
    theme: &Theme,
    items: StatusBar,
    network_quality: bool,
    on_edit: impl Fn(Preference, &mut Window, &mut App) + 'static,
) -> Div {
    let on_edit: OnEdit = Rc::new(on_edit);
    div()
        .flex()
        .flex_col()
        .child(ui::section(
            theme,
            &message(SECTION, &[]),
            Some(ui::Source::Spaceport),
        ))
        .child(
            ui::row(theme, &catalog::STATUS_NETWORK_QUALITY).switch(switch(
                theme,
                "status-network-quality-toggle",
                network_quality,
                Preference::ShowNetworkQuality(!network_quality),
                &on_edit,
            )),
        )
        .child(
            ui::row(theme, &catalog::STATUS_KEEP_AWAKE)
                .control(ui::segmented(
                    theme,
                    "status-keep-awake-scope",
                    &choices(&SCOPES),
                    Some(items.keep_awake_scope),
                    true,
                    pick(&on_edit, |scope| {
                        Preference::StatusBar(Edit::KeepAwakeScope(scope))
                    }),
                ))
                .switch(switch(
                    theme,
                    "status-keep-awake-toggle",
                    items.keep_awake,
                    Preference::StatusBar(Edit::KeepAwake(!items.keep_awake)),
                    &on_edit,
                )),
        )
        .children(
            ButtonRow::all(&items)
                .into_iter()
                .map(|button| button_row(theme, button, &on_edit)),
        )
        .child(
            ui::note(theme, message(NOTE, &[]))
                .mt(px(10.))
                .text_size(px(11.)),
        )
}

/// A switch that hides the button, then whether it keeps its name.
fn button_row(theme: &Theme, button: ButtonRow, on_edit: &OnEdit) -> ui::Row {
    let ButtonRow {
        entry,
        toggle,
        style,
        current,
        edit,
    } = button;
    let shown = current.shown();
    let toggled = if shown { Button::Hidden } else { Button::Label };
    ui::row(theme, entry)
        .control(ui::segmented(
            theme,
            style,
            &choices(&STYLES),
            shown.then_some(current),
            shown,
            pick(on_edit, move |choice| Preference::StatusBar(edit(choice))),
        ))
        .switch(switch(
            theme,
            toggle,
            shown,
            Preference::StatusBar(edit(toggled)),
            on_edit,
        ))
}

/// A switch that reports the preference it changes.
fn switch(
    theme: &Theme,
    id: &'static str,
    checked: bool,
    edit: Preference,
    on_edit: &OnEdit,
) -> Stateful<Div> {
    let on_edit = on_edit.clone();
    ui::toggle(theme, id, checked, true)
        .on_click(move |_, window, cx| on_edit(edit.clone(), window, cx))
}

/// A segmented control's pick, turned into the preference that pick saves.
fn pick<T: 'static>(
    on_edit: &OnEdit,
    edit: impl Fn(T) -> Preference + 'static,
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    let on_edit = on_edit.clone();
    move |value, window, cx| on_edit(edit(value), window, cx)
}

#[cfg(test)]
mod tests;
