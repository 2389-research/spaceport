//! The ambient scene's picker: the row's control, and the gallery it opens.
//!
//! Thirty styles name invented instruments, which a four-way strip cannot hold
//! and a bare name does not explain, so the row keeps a control naming the
//! scene in force and the choice moves into a searchable gallery. The gallery
//! lists every style as a tile under the three groups the handoff draws them
//! in: the four Classic scenes, the ten Alien Instruments and the sixteen Exo
//! Array studies in their four families.
//!
//! The window owns the open picker — the field its query is typed into, what
//! that query left and where its keys are — as it owns a dropdown. This module
//! draws them and reports the pick or the dismissal the window answers with.
//!
//! Typing in the field filters the gallery, so the field keeps the keyboard for
//! the gallery's whole life; the keys that move and pick are the ones the field
//! leaves alone (Enter, Escape) and the ones the window takes from it in the
//! capture phase (the arrows, Home and End), which is why [`Picker::key`] is
//! handed those and nothing else.

use crate::look::SettingsLook;
use crate::ui;
use gpui::{prelude::*, *};
use spaceport_i18n::{fl, message};
use spaceport_settings::{Ambient, corners};
use spaceport_widgets::direction::Logical;
use std::rc::Rc;

/// The selector the row's control keeps, which the app's native checks click.
const CONTROL: &str = "sidebar-ambient-control";
/// The width the window's nav takes at the start of it, and the panel's own
/// inset from the page's edges, which the grid's width comes from.
const NAV: f32 = 184.;
const INSET: f32 = 20.;
/// The panel's padding, and the padding the gallery keeps inside it.
const PADDING: f32 = 16.;
const GRID_PAD: f32 = 2.;
/// The width a tile takes on one row, and the gap the grid leaves between two.
const TILE: f32 = 104.;
const GAP: f32 = 8.;
/// The styles the sidebar has always drawn, which lead [`Ambient::ALL`].
const CLASSIC: usize = 4;
/// The Alien Instruments studies, which follow the classic scenes.
const ALIEN: usize = 10;
/// How many Exo Array studies a family holds: the sixteen that close
/// [`Ambient::ALL`] are listed four at a time.
const EXO_FAMILY: usize = 4;

/// Every id this module names, so a test can check each is a message. The
/// three that name their own arguments are checked with them.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[
    "settings-ambient-family-engineering",
    "settings-ambient-family-optics",
    "settings-ambient-family-signals",
    "settings-ambient-family-xenobiology",
    "settings-ambient-picker-close",
    "settings-ambient-picker-count",
    "settings-ambient-picker-count-all",
    "settings-ambient-picker-no-match",
    "settings-ambient-picker-search",
    "settings-ambient-picker-title",
    "settings-ambient-section-alien",
    "settings-ambient-section-classic",
    "settings-ambient-section-exo",
];

/// A group of [`Ambient::ALL`]: the four scenes the sidebar has always drawn,
/// the ten Alien Instruments studies, or the sixteen Exo Array ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Alien,
    Classic,
    Exo,
}

impl Section {
    /// Every group, in the order the gallery lists them.
    pub const ALL: &[Self] = &[Self::Classic, Self::Alien, Self::Exo];

    /// The message naming the group.
    const fn message(self) -> &'static str {
        match self {
            Self::Alien => "settings-ambient-section-alien",
            Self::Classic => "settings-ambient-section-classic",
            Self::Exo => "settings-ambient-section-exo",
        }
    }
}

/// One of the Exo Array's four families, which its sixteen studies are listed
/// under, four at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Engineering,
    Optics,
    Signals,
    Xenobiology,
}

impl Family {
    /// Every family, in the order the Exo Array lists them.
    pub const ALL: &[Self] = &[
        Self::Optics,
        Self::Xenobiology,
        Self::Signals,
        Self::Engineering,
    ];

    /// The message naming the family.
    const fn message(self) -> &'static str {
        match self {
            Self::Engineering => "settings-ambient-family-engineering",
            Self::Optics => "settings-ambient-family-optics",
            Self::Signals => "settings-ambient-family-signals",
            Self::Xenobiology => "settings-ambient-family-xenobiology",
        }
    }
}

/// One thing the gallery draws, in the order it draws it: a group's heading, a
/// family's caption, or a style's tile. A style's place among the tiles is what
/// the keys step and the pick takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Caption(Family),
    Heading(Section),
    Tile(Ambient),
}

/// What a control in the gallery asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// The picker was closed without picking, so the scene stays as it is.
    Dismiss,
    /// A style's tile was picked.
    Pick(Ambient),
}

/// What a key in the picker asks the window to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    /// Close the picker and give the window its focus back, keeping the scene
    /// as it is.
    Dismiss,
    /// Set the ambient scene to this style and close the picker.
    Pick(Ambient),
    /// The keys moved to another tile, so the window redraws.
    Step,
}

/// What a control reports, as the controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// Where `ambient` sits in [`Ambient::ALL`], whose order every group follows.
fn place(ambient: Ambient) -> usize {
    Ambient::ALL
        .iter()
        .position(|style| *style == ambient)
        .unwrap_or(0)
}

/// The group `ambient` is listed under: its place in [`Ambient::ALL`], which
/// holds the four classic scenes, the ten Alien Instruments, then the Exo Array
/// four studies to a family.
pub fn section(ambient: Ambient) -> Section {
    match place(ambient) {
        place if place < CLASSIC => Section::Classic,
        place if place < CLASSIC + ALIEN => Section::Alien,
        _ => Section::Exo,
    }
}

/// The Exo Array family `ambient` belongs to, or none for a style listed
/// before the sixteen that are grouped.
pub fn family(ambient: Ambient) -> Option<Family> {
    let place = place(ambient).checked_sub(CLASSIC + ALIEN)?;
    let index = (place / EXO_FAMILY).min(Family::ALL.len() - 1);
    Family::ALL.get(index).copied()
}

/// Whether `style` answers to `query`, which it does by its own name, its
/// group's name or its family's, in either case.
fn answers(style: Ambient, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let family = family(style).map_or_else(String::new, |family| message(family.message(), &[]));
    [
        message(style.message(), &[]),
        message(section(style).message(), &[]),
        family,
    ]
    .iter()
    .any(|words| words.to_lowercase().contains(query))
}

/// What the gallery lists for `query`: the styles it matches, under the
/// headings and captions they are grouped by, or nothing when it matches none.
pub fn items(query: &str) -> Vec<Item> {
    let query = query.trim().to_lowercase();
    let mut items = Vec::new();
    for group in Section::ALL {
        let styles: Vec<Ambient> = Ambient::ALL
            .iter()
            .copied()
            .filter(|style| section(*style) == *group && answers(*style, &query))
            .collect();
        if styles.is_empty() {
            continue;
        }
        items.push(Item::Heading(*group));
        let mut captioned: Option<Family> = None;
        for style in styles {
            if let Some(family) = family(style).filter(|family| captioned != Some(*family)) {
                items.push(Item::Caption(family));
                captioned = Some(family);
            }
            items.push(Item::Tile(style));
        }
    }
    items
}

/// How many of the items the gallery lists are style tiles.
fn tiles(items: &[Item]) -> usize {
    items
        .iter()
        .filter(|item| matches!(item, Item::Tile(_)))
        .count()
}

/// The style `index` tiles into `items`.
fn tiled(items: &[Item], index: usize) -> Option<Ambient> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Tile(style) => Some(*style),
            _ => None,
        })
        .nth(index)
}

/// `index` moved `steps` on among `count` tiles, wrapping at either end.
fn stepped(index: usize, steps: isize, count: usize) -> usize {
    (index as isize + steps).rem_euclid(count as isize) as usize
}

/// How many tiles a window `width` pixels wide lays on one row: the count the
/// arrow keys step a row at a time, which is the wrap the grid draws, since
/// every tile is [`TILE`] wide with a [`GAP`] between two.
pub fn columns(width: f32) -> usize {
    let grid = width - NAV - INSET * 2. - PADDING * 2. - GRID_PAD * 2.;
    if !(grid.is_finite() && grid > 0.) {
        return 1;
    }
    (((grid + GAP) / (TILE + GAP)).floor() as usize).max(1)
}

/// The open picker: what the query left, the tile the keys are on and the
/// scroll it keeps. The window holds one while the picker is open, as it holds
/// a [`Dropdown`](crate::ui::Dropdown).
pub struct Picker {
    /// What the gallery lists, in the order it draws it.
    items: Vec<Item>,
    /// The query `items` answers, case-folded and trimmed. A field cleared as
    /// the picker opens reports the empty query it already answers, and that
    /// report must not move the keys the open put on the scene in force.
    query: String,
    /// The tile index the keys are on, counted among the tiles it lists.
    selected: usize,
    scroll: ScrollHandle,
}

impl Picker {
    /// The picker opened with every style listed, its keys on the one in force.
    pub fn new(current: Ambient) -> Self {
        let items = items("");
        let selected = (0..tiles(&items))
            .find(|index| tiled(&items, *index) == Some(current))
            .unwrap_or(0);
        let picker = Self {
            items,
            query: String::new(),
            selected,
            scroll: ScrollHandle::new(),
        };
        picker.scroll_to_selected();
        picker
    }

    /// What the gallery lists, in the order it draws it.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The tile the keys are on.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Where the gallery scrolled to, which the window hands back to it.
    pub fn scroll(&self) -> &ScrollHandle {
        &self.scroll
    }

    /// Narrows the gallery to the styles `text` matches, putting the keys back
    /// on the first of them. Text that lists what the gallery already lists
    /// changes nothing, so a refilter of the same query leaves the keys alone.
    pub fn query(&mut self, text: &str) {
        let query = text.trim().to_lowercase();
        if query == self.query {
            return;
        }
        self.items = items(&query);
        self.query = query;
        self.selected = 0;
        self.scroll.scroll_to_item(0);
    }

    /// What `event` asks the window to do: Up and Down step by `columns`,
    /// Left and Right by one tile, Home and End to either end, Enter picks the
    /// tile the keys are on and Escape closes the picker. Nothing when the key
    /// is not the gallery's, which is every key the search field types with.
    pub fn key(&mut self, event: &KeyDownEvent, columns: usize) -> Option<Intent> {
        // A plain key alone: with a modifier it is the field's own editing, as
        // Cmd-Left takes the caret to the start of the query.
        let modifiers = event.keystroke.modifiers;
        if modifiers.shift || modifiers.control || modifiers.alt || modifiers.platform {
            return None;
        }
        let count = tiles(&self.items);
        let key = event.keystroke.key.as_str();
        if count == 0 {
            return (key == "escape").then_some(Intent::Dismiss);
        }
        let columns = columns.max(1);
        let moved = match key {
            "home" => Some(0),
            "end" => Some(count - 1),
            "up" => Some(stepped(self.selected, -(columns as isize), count)),
            "down" => Some(stepped(self.selected, columns as isize, count)),
            "left" => Some(stepped(self.selected, -1, count)),
            "right" => Some(stepped(self.selected, 1, count)),
            _ => None,
        };
        if let Some(index) = moved {
            self.selected = index;
            self.scroll_to_selected();
            return Some(Intent::Step);
        }
        match key {
            "enter" => tiled(&self.items, self.selected).map(Intent::Pick),
            "escape" => Some(Intent::Dismiss),
            _ => None,
        }
    }

    /// Asks the gallery to bring the tile the keys are on into view, counted
    /// among the children it draws, which are its headings and captions too.
    fn scroll_to_selected(&self) {
        let mut tiles = 0;
        for (index, item) in self.items.iter().enumerate() {
            if !matches!(item, Item::Tile(_)) {
                continue;
            }
            if tiles == self.selected {
                self.scroll.scroll_to_item(index);
                return;
            }
            tiles += 1;
        }
    }
}

/// The elements the window draws itself and the picker places among its own.
pub struct Supplied<'a> {
    /// The search field above the gallery, which keeps the query and its caret.
    pub search: AnyElement,
    /// Where the window scrolled the gallery last, which it reads back to keep
    /// the tile its keys step to in view.
    pub scroll: &'a ScrollHandle,
}

/// The values one render of the picker draws.
pub struct Values<'a> {
    /// The scene in force, whose tile carries the check.
    pub current: Ambient,
    /// What the gallery lists, in the order it draws it.
    pub items: &'a [Item],
    /// The query the window's field holds, which the count and the no-match
    /// line speak for.
    pub query: &'a str,
    /// The tile the arrow keys are on.
    pub selected: usize,
    /// The height of the window the picker fills, which sizes its gallery.
    pub viewport_height: f32,
}

/// The row's control: the scene in force, over a button that opens the
/// gallery. It keeps the [`CONTROL`] selector the app's native checks click.
pub fn control(
    look: SettingsLook<'_>,
    current: Ambient,
    enabled: bool,
    open: bool,
    on_open: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let name: SharedString = message(current.message(), &[]).into();
    div()
        .id(CONTROL)
        .debug_selector(|| CONTROL.into())
        .role(Role::Button)
        .aria_label(name.clone())
        .aria_expanded(open)
        .row()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .flex_none()
        .min_w(px(170.))
        .px(px(10.))
        .py(px(4.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(look.active))
        .bg(rgb(look.surface))
        .text_color(rgb(look.foreground))
        .when(!enabled, |button| button.opacity(0.5))
        .when(enabled, |button| {
            button
                .cursor_pointer()
                .hover(|style| style.border_color(rgb(look.muted)))
                .on_click(move |_, window, cx| on_open(window, cx))
        })
        .child(div().min_w_0().truncate().child(name))
        .child(
            svg()
                .path("icons/chevron-down.svg")
                .size(px(12.))
                .flex_none()
                .text_color(rgb(look.muted)),
        )
}

/// The ambient picker over the page: a panel that lists the styles the
/// window's field filtered, and a click outside it that closes it. The window
/// listens on it in the capture phase, so the keys [`Picker::key`] takes reach
/// it before the field they are pressed in would keep them.
pub fn picker(
    look: SettingsLook<'_>,
    values: Values<'_>,
    supplied: Supplied<'_>,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    div()
        .absolute()
        .top(px(36.))
        .bottom(px(36.))
        .inset_s(px(NAV))
        .inset_e(px(0.))
        .occlude()
        .bg(rgb(look.background).opacity(0.75))
        .child(backdrop(&on_report))
        .child(panel(look, &values, supplied, &on_report))
}

/// The layer under the panel, which closes the picker when it is clicked.
fn backdrop(on_report: &Rc<OnReport>) -> impl IntoElement {
    let on_report = on_report.clone();
    div()
        .id("settings-ambient-backdrop")
        .absolute()
        .inset_0()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_report(Report::Dismiss, window, cx)
        })
}

/// The panel itself: what it chooses, the field that searches the styles, how
/// many it shows, and the gallery.
fn panel(
    look: SettingsLook<'_>,
    values: &Values<'_>,
    supplied: Supplied<'_>,
    on_report: &Rc<OnReport>,
) -> impl IntoElement {
    let height = gallery_height(values.viewport_height);
    div()
        .absolute()
        .top(px(64.))
        .inset_s(px(INSET))
        .inset_e(px(INSET))
        .occlude()
        .id("settings-ambient-picker")
        .debug_selector(|| "settings-ambient-picker".into())
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .p(px(PADDING))
        .flex()
        .flex_col()
        .min_w_0()
        .gap(px(12.))
        .rounded(px(corners::PANEL))
        .border_1()
        .border_color(rgb(look.active))
        .bg(rgb(look.surface))
        .shadow_lg()
        .child(title(look, on_report))
        .child(
            div()
                .debug_selector(|| "settings-ambient-search".into())
                .child(supplied.search),
        )
        .child(ui::note(look, counted(values)))
        .when(
            values
                .items
                .iter()
                .all(|item| !matches!(item, Item::Tile(_))),
            |panel| {
                panel.child(
                    ui::note(look, no_match(values))
                        .debug_selector(|| "settings-ambient-no-match".into()),
                )
            },
        )
        .child(gallery(look, values, height, supplied.scroll, on_report))
}

/// What the panel chooses, and the button that closes it without picking.
fn title(look: SettingsLook<'_>, on_report: &Rc<OnReport>) -> Div {
    let on_report = on_report.clone();
    div()
        .row()
        .items_center()
        .justify_between()
        .child(fl!("settings-ambient-picker-title"))
        .child(
            ui::button(
                &look,
                "settings-ambient-picker-close",
                fl!("settings-ambient-picker-close"),
                true,
            )
            .on_click(move |_, window, cx| on_report(Report::Dismiss, window, cx)),
        )
}

/// How tall the gallery is in a window `viewport_height` pixels tall, so it
/// fits between the panel's title and its lower edge at any size.
fn gallery_height(viewport_height: f32) -> f32 {
    (viewport_height - 300.).clamp(120., 336.)
}

/// The line above the gallery: how many styles the query left of the thirty
/// there are, or how many there are while it is empty.
fn counted(values: &Values<'_>) -> String {
    let total = Ambient::ALL.len();
    if values.query.trim().is_empty() {
        fl!("settings-ambient-picker-count-all", total = total)
    } else {
        fl!(
            "settings-ambient-picker-count",
            shown = tiles(values.items),
            total = total,
        )
    }
}

/// What the gallery says when the query left no style.
fn no_match(values: &Values<'_>) -> String {
    fl!(
        "settings-ambient-picker-no-match",
        query = values.query.trim()
    )
}

/// The gallery: a heading per group, a caption per family, and a tile per
/// style, wrapped into the rows the window is wide enough for. Everything it
/// draws is a direct child of the scroll, so the window can bring the tile its
/// keys are on into view.
fn gallery(
    look: SettingsLook<'_>,
    values: &Values<'_>,
    height: f32,
    scroll: &ScrollHandle,
    on_report: &Rc<OnReport>,
) -> impl IntoElement {
    let mut drawn = 0;
    let mut grid = div()
        .id("settings-ambient-gallery")
        .debug_selector(|| "settings-ambient-gallery".into())
        .h(px(height))
        .overflow_y_scroll()
        .track_scroll(scroll)
        .flex()
        .flex_wrap()
        .content_start()
        .items_start()
        .gap(px(GAP))
        .p(px(GRID_PAD));
    for item in values.items {
        grid = match *item {
            Item::Caption(family) => grid.child(caption(look, family)),
            Item::Heading(section) => grid.child(heading(look, section)),
            Item::Tile(style) => {
                let tile = tile(look, style, drawn, values, on_report);
                drawn += 1;
                grid.child(tile)
            }
        };
    }
    grid
}

/// A group's heading, which takes a row of its own.
fn heading(look: SettingsLook<'_>, section: Section) -> Div {
    div()
        .w_full()
        .mt(px(6.))
        .text_size(look.text(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(look.subtext()))
        .child(message(section.message(), &[]).to_uppercase())
}

/// A family's caption, which takes a row of its own.
fn caption(look: SettingsLook<'_>, family: Family) -> Div {
    div()
        .w_full()
        .text_size(look.text(9.5))
        .text_color(rgb(look.muted))
        .child(message(family.message(), &[]))
}

/// One style's tile: its name, the check while it is the scene in force, and
/// the ring while the keys are on it.
fn tile(
    look: SettingsLook<'_>,
    style: Ambient,
    index: usize,
    values: &Values<'_>,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let current = style == values.current;
    let selected = index == values.selected;
    let name: SharedString = message(style.message(), &[]).into();
    let spelling = style.as_str();
    let on_report = on_report.clone();
    div()
        .id(SharedString::from(format!(
            "settings-ambient-tile-{spelling}"
        )))
        .debug_selector(move || format!("settings-ambient-tile-{spelling}"))
        .role(Role::ListBoxOption)
        .aria_label(name.clone())
        .aria_selected(current)
        .row()
        .items_center()
        .justify_between()
        .gap(px(4.))
        .w(px(TILE))
        .min_h(px(28.))
        .px(px(8.))
        .py(px(4.))
        .rounded(px(corners::SMALL))
        .border_1()
        .border_color(rgb(if selected {
            look.primary()
        } else {
            look.active
        }))
        .when(current, |tile| tile.bg(rgb(look.active)))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(look.active)))
        .text_size(look.text(11.))
        .text_color(rgb(if current {
            look.foreground
        } else {
            look.subtext()
        }))
        .when(current, |tile| tile.font_weight(FontWeight::SEMIBOLD))
        .on_click(move |_, window, cx| on_report(Report::Pick(style), window, cx))
        .child(div().min_w_0().truncate().child(name))
        .when(current, |tile| {
            tile.child(
                div()
                    .flex_none()
                    .text_color(rgb(look.primary()))
                    .child("\u{2713}"),
            )
        })
}

#[cfg(test)]
mod tests;
