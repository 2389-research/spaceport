//! The family picker: the overlay that searches the installed families and
//! names the one a face is set to.
//!
//! The window owns what the picker shows — the families its search left, the
//! row it stepped to, the field that holds the query and the scroll it keeps —
//! and hands them in. The picker draws them, and reports the pick or the
//! dismissal the window answers with.

use super::{family_label, font_button};
use crate::look::SettingsLook;
use crate::ui;
use gpui::{prelude::*, *};
use spaceport_i18n::fl;
use spaceport_settings::{FontFace, corners};
use spaceport_widgets::direction::Logical;
use std::rc::Rc;

/// Every id this module names, so a test can check each is a message. The
/// three that name their own arguments are checked with them.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[
    "settings-fonts-count",
    "settings-fonts-loading",
    "settings-fonts-no-match",
    "settings-fonts-picker-close",
    "settings-fonts-picker-default",
    "settings-fonts-picker-title",
];

/// What a control in the picker asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// The picker was closed without picking, so the face keeps its family.
    Dismiss,
    /// A family was picked for `target`, or `None` was picked, which sets it
    /// back to the platform's own font.
    Pick {
        /// The face the picker was opened for, or `None` for every face.
        target: Option<FontFace>,
        /// The family picked, which is data.
        family: Option<String>,
    },
}

/// The values one render of the picker draws.
pub struct Values {
    /// The families the search left, in the order the list draws them.
    pub families: Vec<String>,
    /// How many families are installed, which the count names beside them.
    pub installed: usize,
    /// The row the arrow keys are on.
    pub selected: usize,
    /// Whether the installed families are still being discovered.
    pub discovering: bool,
    /// The face a pick sets, or `None` for every face.
    pub target: Option<FontFace>,
    /// The height of the window the picker fills, which sizes its list.
    pub viewport_height: f32,
}

/// The elements the window draws itself and the picker places among its own.
pub struct Supplied<'a> {
    /// The search field above the list, which keeps the query and its caret.
    pub search: AnyElement,
    /// Where the window scrolled the list last, which it reads back to keep
    /// the row its keys step to in view.
    pub scroll: &'a UniformListScrollHandle,
}

/// What a control reports, as the picker's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// How tall the list is in a window of `viewport_height`, so it fits between
/// the panel's title and its default button at any size.
fn list_height(viewport_height: f32) -> f32 {
    (viewport_height - 340.).clamp(84., 336.)
}

/// Which face the picker sets, as its messages select it: the key of the two
/// messages that name the face they set.
fn role(target: Option<FontFace>) -> &'static str {
    match target {
        None => "all",
        Some(face) => face.name(),
    }
}

/// The family picker over the window: a panel that searches the families the
/// window filtered, and a click outside it that closes it.
pub fn picker(
    look: SettingsLook<'_>,
    values: Values,
    supplied: Supplied<'_>,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let Supplied { search, scroll } = supplied;
    div()
        .absolute()
        .top(px(36.))
        .bottom(px(36.))
        .inset_s(px(184.))
        .inset_e(px(0.))
        .occlude()
        .bg(rgb(look.background).opacity(0.75))
        .child(backdrop(&on_report))
        .child(panel(look, &values, search, scroll, &on_report))
}

/// The layer under the panel, which closes the picker when it is clicked.
fn backdrop(on_report: &Rc<OnReport>) -> impl IntoElement {
    let on_report = on_report.clone();
    div()
        .id("settings-font-backdrop")
        .absolute()
        .inset_0()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_report(Report::Dismiss, window, cx);
        })
}

/// The panel itself: what the picker is set for, the field that searches the
/// families, how many it shows, the list, and the platform's own font.
fn panel(
    look: SettingsLook<'_>,
    values: &Values,
    search: AnyElement,
    scroll: &UniformListScrollHandle,
    on_report: &Rc<OnReport>,
) -> impl IntoElement {
    let height = list_height(values.viewport_height);
    div()
        .absolute()
        .top(px(64.))
        .inset_s(px(20.))
        .inset_e(px(20.))
        .occlude()
        .id("settings-font-picker")
        .debug_selector(|| "settings-font-picker".into())
        .map(|panel| {
            #[cfg(all(feature = "integration-test", target_os = "macos"))]
            let panel = panel.child(crate::native::native_probe("settings-font-picker"));
            panel
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .p(px(16.))
        .flex()
        .flex_col()
        .min_w_0()
        .gap(px(12.))
        .rounded(px(corners::PANEL))
        .border_1()
        .border_color(rgb(look.active))
        .bg(rgb(look.surface))
        .shadow_lg()
        .child(title(look, values, on_report))
        .child(
            div()
                .debug_selector(|| "settings-font-search".into())
                .map(|frame| {
                    #[cfg(all(feature = "integration-test", target_os = "macos"))]
                    let frame = frame.child(crate::native::native_probe("settings-font-search"));
                    frame
                })
                .child(search),
        )
        .child(ui::note(look, counted(values)))
        .child(list(look, values, height, scroll, on_report))
        .when(!values.discovering && values.families.is_empty(), |panel| {
            panel.child(ui::note(look, fl!("settings-fonts-no-match")))
        })
        .child(default_button(look, values, on_report))
}

/// What the panel is set for, and the button that closes it without picking.
fn title(look: SettingsLook<'_>, values: &Values, on_report: &Rc<OnReport>) -> Div {
    let on_report = on_report.clone();
    div()
        .row()
        .items_center()
        .justify_between()
        .child(fl!(
            "settings-fonts-picker-title",
            role = role(values.target)
        ))
        .child(
            font_button(
                look,
                "settings-font-picker-close",
                fl!("settings-fonts-picker-close"),
            )
            .on_click(move |_, window, cx| on_report(Report::Dismiss, window, cx)),
        )
}

/// The line above the list: how many families the search left of how many are
/// installed, or that they are still being discovered.
fn counted(values: &Values) -> String {
    if values.discovering {
        return fl!("settings-fonts-loading");
    }
    fl!(
        "settings-fonts-count",
        shown = values.families.len(),
        total = values.installed,
    )
}

/// The families, drawn by the list that scrolls to the row the arrow keys step
/// to, and drawing only the rows it shows.
fn list(
    look: SettingsLook<'_>,
    values: &Values,
    height: f32,
    scroll: &UniformListScrollHandle,
    on_report: &Rc<OnReport>,
) -> impl IntoElement {
    let theme = (*look).clone();
    let ui_size = look.ui_size();
    let families = values.families.clone();
    let selected = values.selected;
    let target = values.target;
    let on_report = on_report.clone();
    uniform_list(
        "settings-font-results",
        families.len(),
        move |range: std::ops::Range<usize>, _, _| {
            range
                .map(|index| {
                    let look = SettingsLook::new(&theme, ui_size);
                    let on_report = on_report.clone();
                    let family = families[index].clone();
                    font_button(look, format!("settings-font-result-{index}"), "")
                        .w_full()
                        .h(px(28.))
                        .justify_start()
                        .overflow_hidden()
                        .when(index == selected, |row| row.bg(rgb(look.active)))
                        .child(div().min_w_0().truncate().child(family_label(&family)))
                        .on_click(move |_, window, cx| {
                            on_report(
                                Report::Pick {
                                    target,
                                    family: Some(family.clone()),
                                },
                                window,
                                cx,
                            );
                        })
                })
                .collect()
        },
    )
    .debug_selector(|| "settings-font-results".into())
    .h(px(height))
    .track_scroll(scroll)
    .map(|list| {
        #[cfg(all(feature = "integration-test", target_os = "macos"))]
        let list = div()
            .h(px(height))
            .child(crate::native::native_probe("settings-font-results"))
            .child(list);
        list
    })
}

/// The button under the list that gives the target the platform's own font.
fn default_button(
    look: SettingsLook<'_>,
    values: &Values,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let on_report = on_report.clone();
    let target = values.target;
    font_button(
        look,
        "settings-font-default",
        fl!("settings-fonts-picker-default", role = role(target)),
    )
    .on_click(move |_, window, cx| {
        on_report(
            Report::Pick {
                target,
                family: None,
            },
            window,
            cx,
        );
    })
}

#[cfg(test)]
mod tests;
