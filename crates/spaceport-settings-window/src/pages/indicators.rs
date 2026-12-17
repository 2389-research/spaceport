//! Indicators: the set agent status is drawn with, as cards to click, and the
//! edge rail.
//!
//! Each card previews a set with the sidebar's own marks, so a mark that moves
//! there moves here too. Those marks reach the window's label painters and its
//! layer for a moving one, so the window draws them and this page lays them
//! under their names. The page draws the rail and the set in use and reports
//! the rail's flip or the set a card picks through `on_report`; the window owns
//! both saves, and the retired `rail` value a pick carries with it.

use crate::bounds::track_bounds;
use crate::look::SettingsLook;
use crate::ui;
use gpui::{prelude::*, *};
use spaceport_i18n::message;
use spaceport_settings::catalog;
use spaceport_settings::status_icons::PREVIEW;
use spaceport_settings::{StatusIcons, corners};
use spaceport_widgets::direction::Logical;
use std::rc::Rc;

const CARD_WIDTH: f32 = 212.;

/// What a control on the Indicators page asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// The edge rail was switched to this.
    EdgeRail(bool),
    /// A set's card was clicked, the set already in use included: the window
    /// saves nothing for that one.
    Set(StatusIcons),
}

/// The values one render of the Indicators page draws.
pub struct Values {
    /// Whether busy and finished rows carry a bar on their leading edge.
    pub edge_rail: bool,
    /// The set every card marks as chosen.
    pub icons: StatusIcons,
}

/// What a control reports, as the page's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The Indicators page: the edge rail, then a card per set. `marks` draws the
/// five statuses one set is previewed with, in [`PREVIEW`] order.
pub fn indicators(
    look: SettingsLook<'_>,
    values: Values,
    marks: impl Fn(StatusIcons) -> [AnyElement; 5],
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let rail = values.edge_rail;
    let flipped = on_report.clone();
    div()
        .flex()
        .flex_col()
        .child(
            ui::row(look, &catalog::INDICATORS_EDGE_RAIL)
                .tag(ui::Source::Spaceport)
                .switch(
                    ui::toggle(&look, "indicators-edge-rail-toggle", rail, true).on_click(
                        move |_, window, cx| flipped(Report::EdgeRail(!rail), window, cx),
                    ),
                ),
        )
        // The sets row's own title names the cards under it.
        .child(ui::section(
            look,
            &message(catalog::INDICATORS_SETS.title, &[]),
            Some(ui::Source::Spaceport),
        ))
        .child(
            div()
                .relative()
                .debug_selector(|| catalog::INDICATORS_SETS.id.into())
                // Search scrolls to the cards by these bounds.
                .child(track_bounds(catalog::INDICATORS_SETS.id.into()))
                .row()
                .flex_wrap()
                .gap(px(10.))
                .pt(px(4.))
                .children(
                    StatusIcons::ALL.iter().map(|&set| {
                        set_card(look, set == values.icons, set, marks(set), &on_report)
                    }),
                ),
        )
}

/// One set as a card: its name and a radio mark, the five statuses drawn with
/// it, and a line on what sets it apart. Clicking picks it.
fn set_card(
    look: SettingsLook<'_>,
    on: bool,
    set: StatusIcons,
    marks: [AnyElement; 5],
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let (name, description) = set_messages(set);
    let picked = on_report.clone();
    div()
        .id(("indicator-set", set as usize))
        .debug_selector(move || format!("indicator-set-{}", set.as_str()))
        .w(px(CARD_WIDTH))
        .flex()
        .flex_col()
        .gap(px(8.))
        .p(px(10.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(if on { look.primary() } else { look.active }))
        .bg(rgb(look.surface))
        .when(!on, |card| {
            card.cursor_pointer()
                .hover(|card| card.border_color(rgb(look.muted)))
                .on_click(move |_, window, cx| picked(Report::Set(set), window, cx))
        })
        .child(
            div()
                .row()
                .items_center()
                .justify_between()
                .text_color(rgb(look.foreground))
                .font_weight(FontWeight::SEMIBOLD)
                .child(message(name, &[]))
                .child(radio(look, on)),
        )
        .child(
            div()
                .row()
                .justify_between()
                .px(px(4.))
                .py(px(6.))
                .rounded(px(corners::SMALL))
                .bg(rgb(look.background))
                .children(PREVIEW.iter().zip(marks).map(|((_, id), mark)| {
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(3.))
                        .child(mark)
                        .child(
                            div()
                                .text_size(look.text(9.5))
                                .text_color(rgb(look.muted))
                                .child(message(id, &[])),
                        )
                })),
        )
        .child(
            div()
                .text_size(look.text(11.5))
                .text_color(rgb(look.subtext()))
                .child(message(description, &[])),
        )
}

/// The messages naming a set, and saying in one line what sets it apart, under
/// its preview.
const fn set_messages(icons: StatusIcons) -> (&'static str, &'static str) {
    match icons {
        StatusIcons::Dots => (
            "settings-indicators-set-dots",
            "settings-indicators-set-dots-description",
        ),
        StatusIcons::Solid => (
            "settings-indicators-set-solid",
            "settings-indicators-set-solid-description",
        ),
        StatusIcons::Outline => (
            "settings-indicators-set-outline",
            "settings-indicators-set-outline-description",
        ),
        StatusIcons::Tiles => (
            "settings-indicators-set-tiles",
            "settings-indicators-set-tiles-description",
        ),
        StatusIcons::Wave => (
            "settings-indicators-set-wave",
            "settings-indicators-set-wave-description",
        ),
        StatusIcons::Braille => (
            "settings-indicators-set-braille",
            "settings-indicators-set-braille-description",
        ),
        StatusIcons::Orca => (
            "settings-indicators-set-orca",
            "settings-indicators-set-orca-description",
        ),
        StatusIcons::Warp => (
            "settings-indicators-set-warp",
            "settings-indicators-set-warp-description",
        ),
        StatusIcons::Radar => (
            "settings-indicators-set-radar",
            "settings-indicators-set-radar-description",
        ),
        StatusIcons::Saucer => (
            "settings-indicators-set-saucer",
            "settings-indicators-set-saucer-description",
        ),
    }
}

/// The mark in a card's corner: the chosen set's, as a filled centre dot.
fn radio(look: SettingsLook<'_>, on: bool) -> Div {
    div()
        .size(px(14.))
        .row()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(rgb(if on { look.primary() } else { look.muted }))
        .when(on, |radio| {
            radio.child(div().size(px(6.)).rounded_full().bg(rgb(look.primary())))
        })
}

#[cfg(test)]
mod tests;
