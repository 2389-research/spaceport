//! The ambient scene's picker: the row's control, and the gallery it opens.
//!
//! Twenty-eight styles are more than a four-way strip can hold, and a bare name
//! does not explain them, so the row keeps a control showing the scene in force
//! and the choice moves into a searchable gallery. The gallery lists every style
//! as a tile under the groups they come in: Off alone, the beacon under Fleet,
//! the ten Alien Instruments and the sixteen Exo Array studies in their four
//! families.
//!
//! Every thumbnail is the style's own first frame, painted by
//![`spaceport_sidebar::ambient::preview`] in the inks the config asks for: the
//! window's own two, so a light window gets light previews, or the study's own
//! colours in the variant for the side of the window's panel. Nothing in the
//! gallery animates or reads the clock: a preview is composed once per style and
//! painted again when the panel redraws, which is on a key or a pointer, never
//! on a tick.
//!
//! The window owns the open picker — the field its query is typed into, what
//! that query left and where its keys are — as it owns a dropdown. This module
//! draws them and reports the pick or the dismissal the window answers with.
//!
//! Typing in the field filters the gallery, so the field keeps the keyboard
//! while its query is typed. The arrows, Home and End are the gallery's keys,
//! and the field takes them as caret moves, so the window captures them on the
//! field's own wrapper before the field sees them; a key that steps the cursor
//! hands the keyboard to the gallery, which then owns every key [`Picker::key`]
//! answers, and a key no tile answers hands it back to the field to type with.
//! The gallery holds the keyboard while the keys are in it so that the tile
//! they are on can name itself its active descendant, which is how assistive
//! technology hears the cursor move. [`Picker::key`] is handed the gallery's
//! keys and nothing else.

use crate::look::SettingsLook;
use crate::ui;
use gpui::{prelude::*, *};
use spaceport_i18n::{fl, message};
use spaceport_settings::{Ambient, AmbientColours, AmbientOrnaments, corners};
use spaceport_sidebar::ambient::{
    self as scene, Ink,
    study::{Scene, Study},
};
use spaceport_widgets::{direction::Logical, focus};
use std::rc::Rc;

/// The selector the row's control keeps, which the app's native checks click.
const CONTROL: &str = "sidebar-ambient-control";
/// How wide the box the row's control draws the scene in force in is, and how
/// tall: the mockup's 2:1 thumbnail.
const THUMB_WIDTH: f32 = 56.;
const THUMB_HEIGHT: f32 = 28.;
/// The glyph on the disc that marks the scene in force, as the mockup draws it:
/// dark in either theme, whatever colour the disc takes.
const CHECK_INK: u32 = 0x0d1a12;
/// The width the window's nav takes at the start of it, and the panel's own
/// inset from the page's edges, which the grid's width comes from.
const NAV: f32 = 184.;
const INSET: f32 = 20.;
/// The panel's padding, and the padding the gallery keeps inside it.
const PADDING: f32 = 16.;
const GRID_PAD: f32 = 2.;
/// The width of the panel's border, which its content is drawn inside.
const BORDER: f32 = 1.;
/// The narrowest a tile is drawn, and the gap the grid leaves between two: a
/// row shares its width between the tiles it holds, as the mockup's
/// `minmax(104px, 1fr)` tracks do.
const TILE: f32 = 104.;
const GAP: f32 = 8.;
/// The corner a tile and the lift it draws under a pointer are rounded by.
const TILE_CORNER: f32 = 7.;
/// How far clear of a preview the ring the scene in force carries is drawn, and
/// how wide the ring is.
const RING_OFFSET: f32 = 1.;
/// How many Exo Array studies a family holds: the sixteen the Exo Array lists
/// are grouped four at a time.
const EXO_FAMILY: usize = 4;
/// The width of the popover the main window opens the gallery in, its own
/// panel's box: narrower than the Settings page, so the grid wraps at three
/// tiles a row.
pub const POPOVER_WIDTH: f32 = 420.;
/// The shortest and the tallest the popover's gallery is drawn: it takes what
/// the window leaves between the panel's title, field and notes, within those.
const POPOVER_GALLERY_MIN: f32 = 120.;
const POPOVER_GALLERY_MAX: f32 = 320.;
/// What the popover's title, field and notes take above and below its gallery.
const POPOVER_CHROME: f32 = 240.;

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
    "settings-ambient-section-duty-cycle",
    "settings-ambient-section-exo",
    "settings-ambient-section-fleet",
    "settings-ambient-section-off",
];

/// A group of [`Ambient::ALL`]: Off alone, the fleet the beacon belongs to, the
/// ten Alien Instruments studies, the sixteen Exo Array ones, or the Duty Cycle's
/// ten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Alien,
    Exo,
    DutyCycle,
    Fleet,
    Off,
}

impl Section {
    /// Every group, in the order the gallery lists them. A family whose styles
    /// the picker does not offer yet is not listed: the gallery names a group to
    /// hold its tiles, and a heading over none of them is a heading for nothing.
    pub const ALL: &[Self] = &[Self::Off, Self::Fleet, Self::Alien, Self::Exo];

    /// The message naming the group.
    const fn message(self) -> &'static str {
        match self {
            Self::Alien => "settings-ambient-section-alien",
            Self::DutyCycle => "settings-ambient-section-duty-cycle",
            Self::Fleet => "settings-ambient-section-fleet",
            Self::Exo => "settings-ambient-section-exo",
            Self::Off => "settings-ambient-section-off",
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
    /// The pointer came to a style's tile, which a window that shows the
    /// scene live draws until another is picked or the gallery closes.
    Preview(Ambient),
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

/// The group `ambient` is listed under, which is the scene it draws rather
/// than a count of its neighbours in [`Ambient::ALL`]: a style added to the
/// list gets the group its own family names, never the group of whatever it is
/// listed next to.
pub fn section(ambient: Ambient) -> Section {
    match scene::study::scene(ambient) {
        None => Section::Off,
        Some(Scene::Beacon | Scene::Garden) => Section::Fleet,
        Some(Scene::Study(Study::Alien(_))) => Section::Alien,
        Some(Scene::Study(Study::Exo(_))) => Section::Exo,
        // The Duty Cycle's seven ported studies have no style in [`Ambient`] yet,
        // so nothing reaches this group: it joins [`Section::ALL`] when the picker
        // offers its styles.
        Some(Scene::Study(Study::DutyCycle(_))) => Section::DutyCycle,
    }
}

/// The Exo Array family `ambient` belongs to, or none for a style that is not
/// one of its sixteen: the studies are grouped four at a time, in their own
/// order.
pub fn family(ambient: Ambient) -> Option<Family> {
    let Some(Scene::Study(Study::Exo(index))) = scene::study::scene(ambient) else {
        return None;
    };
    Family::ALL.get(index / EXO_FAMILY).copied()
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

/// How many tiles a grid `grid` pixels wide lays on one row: the count the
/// arrow keys step a row at a time, which is the wrap the grid draws, since
/// every tile is at least [`TILE`] wide with a [`GAP`] between two.
fn columns_in(grid: f32) -> usize {
    if !(grid.is_finite() && grid > 0.) {
        return 1;
    }
    (((grid + GAP) / (TILE + GAP)).floor() as usize).max(1)
}

/// The width one tile takes in a grid `grid` pixels wide: the columns it fits
/// share the grid between them, so a row fills the panel the way the mockup's
/// `minmax(104px, 1fr)` tracks do, and no tile is drawn narrower than [`TILE`].
fn tile_in(grid: f32) -> f32 {
    let columns = columns_in(grid) as f32;
    let grid = grid.max(TILE);
    ((grid - GAP * (columns - 1.)) / columns).max(TILE)
}

/// How many tiles a Settings window `width` pixels wide lays on one row: the
/// count the arrow keys step a row at a time, which is the wrap the grid draws,
/// since every tile is at least [`TILE`] wide with a [`GAP`] between two.
pub fn columns(width: f32) -> usize {
    columns_in(grid_width(width))
}

/// The width one tile takes in a Settings window `width` pixels wide.
pub fn tile_width(width: f32) -> f32 {
    tile_in(grid_width(width))
}

/// The width the gallery's grid has in a Settings window `width` pixels wide:
/// the nav, the panel's insets, border and padding, and the grid's own padding
/// taken off. The columns and the tile width both come from it, so the row the
/// grid draws is the row the keys step.
fn grid_width(width: f32) -> f32 {
    width - NAV - INSET * 2. - BORDER * 2. - PADDING * 2. - GRID_PAD * 2.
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

    /// The style the keys are on, while the query leaves one tile to stand on.
    pub fn tile(&self) -> Option<Ambient> {
        tiled(&self.items, self.selected)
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
        // Cmd-Left takes the caret to the start of the query and Fn-Left the
        // caret to the start of the line.
        if event.keystroke.modifiers.modified() {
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
    /// The gallery's own keyboard, which the window focuses when its keys step
    /// out of the field and answers with [`Picker::key`].
    pub keys: Keys,
}

/// What the window does with a key pressed on the gallery.
pub type OnKeyDown = dyn Fn(&KeyDownEvent, &mut Window, &mut App);

/// The gallery's own keyboard: the focus it holds while the cursor keys are in
/// it, and the window's answer to them.
pub struct Keys {
    pub focus: FocusHandle,
    pub on_key_down: Box<OnKeyDown>,
}

/// The values one render of the picker draws.
pub struct Values<'a> {
    /// The scene in force, whose tile carries the check.
    pub current: Ambient,
    /// Whose colours every thumbnail is painted in.
    pub colours: AmbientColours,
    /// What every thumbnail draws around its figure, as the config asks.
    pub ornaments: AmbientOrnaments,
    /// What the gallery lists, in the order it draws it.
    pub items: &'a [Item],
    /// The query the window's field holds, which the count and the no-match
    /// line speak for.
    pub query: &'a str,
    /// The tile the arrow keys are on.
    pub selected: usize,
    /// How wide one tile is drawn, which the grid wraps into rows: the panel's
    /// own width does not say, since the page and the popover lay it out
    /// differently.
    pub tile_width: f32,
    /// How tall the gallery is drawn.
    pub gallery_height: f32,
}

/// How many tiles the popover `width` pixels wide lays on one row, which its
/// arrow keys step a row at a time.
pub fn popover_columns(width: f32) -> usize {
    columns_in(popover_grid_width(width))
}

/// The width one tile takes in the popover `width` pixels wide.
pub fn popover_tile_width(width: f32) -> f32 {
    tile_in(popover_grid_width(width))
}

/// How tall the popover's gallery is drawn in a window `viewport_height` pixels
/// tall: what the panel's title, field and notes leave, within the shortest and
/// the tallest it is drawn.
pub fn popover_gallery_height(viewport_height: f32) -> f32 {
    (viewport_height - POPOVER_CHROME).clamp(POPOVER_GALLERY_MIN, POPOVER_GALLERY_MAX)
}

/// The width the popover's grid has in a panel `width` pixels wide: its border,
/// padding and the grid's own padding taken off. The columns and the tile width
/// both come from it, so the row the grid draws is the row the keys step.
fn popover_grid_width(width: f32) -> f32 {
    width - BORDER * 2. - PADDING * 2. - GRID_PAD * 2.
}

/// The row's control: the scene in force, over a button that opens the
/// gallery. It keeps the [`CONTROL`] selector the app's native checks click.
pub fn control(
    look: SettingsLook<'_>,
    current: Ambient,
    colours: AmbientColours,
    ornaments: AmbientOrnaments,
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
        .child(
            preview_thumb(
                current,
                look,
                colours,
                ornaments,
                CONTROL_THUMB.into(),
                None,
            )
            .w(px(THUMB_WIDTH))
            .h(px(THUMB_HEIGHT))
            .flex_none(),
        )
        .child(div().flex_1().min_w_0().truncate().child(name))
        .child(
            svg()
                .path("icons/chevron-down.svg")
                .size(px(12.))
                .flex_none()
                .text_color(rgb(look.muted)),
        )
}

/// The selector the row's thumbnail answers to, which a test measures it by.
const CONTROL_THUMB: &str = "sidebar-ambient-thumb";
/// The selector the check on the scene in force answers to.
const CHECK: &str = "settings-ambient-check";

/// The inks a preview of `ambient` is painted in under `colours`: the look's
/// own two, or the colours the handoff authored for the study on the side of
/// the look's panel. The layer behind the sidebar rows resolves them the same
/// way, so a tile shows what picking it would draw.
fn preview_ink(look: SettingsLook<'_>, ambient: Ambient, colours: AmbientColours) -> Ink {
    Ink::for_scene(&look, scene::study::scene(ambient), colours)
}

/// The box `ambient` is painted in: the scene's own first frame under a
/// hairline, clipped to the box's corners, with `ring` drawn outside the box as
/// the outline the scene in force carries, one pixel clear of it as the mockup
/// draws it.
///
/// The frame is painted in the inks `colours` asks for, so a light window gets
/// light previews, and it is a still: nothing here animates or reads the clock.
fn preview_thumb(
    ambient: Ambient,
    look: SettingsLook<'_>,
    colours: AmbientColours,
    ornaments: AmbientOrnaments,
    selector: SharedString,
    ring: Option<u32>,
) -> Div {
    let ink = preview_ink(look, ambient, colours);
    div()
        .debug_selector(move || selector.to_string())
        .relative()
        .child(
            div()
                .relative()
                .size_full()
                .rounded(px(corners::SMALL))
                .overflow_hidden()
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            scene::preview(ambient, ornaments, &ink, bounds, window)
                        },
                    )
                    .size_full(),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(corners::SMALL))
                        .border_1()
                        .border_color(rgb(0x000000).opacity(0.35)),
                ),
        )
        .when_some(ring, |thumb, color| {
            thumb.child(
                div()
                    .absolute()
                    .top(px(-RING_OFFSET))
                    .bottom(px(-RING_OFFSET))
                    .left(px(-RING_OFFSET))
                    .right(px(-RING_OFFSET))
                    .rounded(px(corners::SMALL + RING_OFFSET))
                    .border_1()
                    .border_color(rgb(color)),
            )
        })
}

/// The ambient picker over the page: a panel that lists the styles the
/// window's field filtered, and a click outside it that closes it. The field
/// listens on its own wrapper in the capture phase, so the keys [`Picker::key`]
/// takes reach the gallery before the field they are pressed in would keep
/// them.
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
) -> Stateful<Div> {
    div()
        .absolute()
        .top(px(64.))
        .inset_s(px(INSET))
        .inset_e(px(INSET))
        .occlude()
        .id("settings-ambient-picker")
        .debug_selector(|| "settings-ambient-picker".into())
        // The picker is one modal choice over the page, so it is announced as
        // the dialog that makes it and named for what it chooses.
        .role(Role::Dialog)
        .aria_label(fl!("settings-sidebar-ambient"))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .p(px(PADDING))
        .rounded(px(corners::PANEL))
        .border_1()
        .border_color(rgb(look.active))
        .bg(rgb(look.surface))
        .shadow_lg()
        .child(body(look, values, supplied, on_report))
}

/// The gallery as the popover the main window opens beside the sidebar: the
/// same body as the Settings page's panel, at [`POPOVER_WIDTH`], with the
/// window's own popup supplying the surface it is drawn on.
pub fn popover(
    look: SettingsLook<'_>,
    values: Values<'_>,
    supplied: Supplied<'_>,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    div()
        .id("sidebar-ambient-popover")
        .debug_selector(|| "sidebar-ambient-popover".into())
        .w(px(POPOVER_WIDTH))
        .p(px(PADDING))
        .child(body(look, &values, supplied, &on_report))
}

/// What the panel holds, whichever window draws it: what it chooses, the field
/// that searches the styles, how many it shows, and the gallery.
fn body(
    look: SettingsLook<'_>,
    values: &Values<'_>,
    supplied: Supplied<'_>,
    on_report: &Rc<OnReport>,
) -> Div {
    let Supplied {
        search,
        scroll,
        keys,
    } = supplied;
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .gap(px(12.))
        .child(title(look, on_report))
        .child(
            div()
                .debug_selector(|| "settings-ambient-search".into())
                .child(search),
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
        .child(gallery(look, values, keys, scroll, on_report))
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

/// How tall the gallery is in a Settings window `viewport_height` pixels tall,
/// so it fits between the panel's title and its lower edge at any size.
pub fn gallery_height(viewport_height: f32) -> f32 {
    (viewport_height - 300.).clamp(120., 336.)
}

/// The line above the gallery: how many styles the query left of all there
/// are, or how many there are while it is empty.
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
///
/// The gallery is the composite that owns the cursor: it holds the keyboard
/// while its keys are in it, which is what lets the tile the keys are on name
/// itself the list's active descendant and be announced.
fn gallery(
    look: SettingsLook<'_>,
    values: &Values<'_>,
    keys: Keys,
    scroll: &ScrollHandle,
    on_report: &Rc<OnReport>,
) -> impl IntoElement {
    let Keys { focus, on_key_down } = keys;
    let width = values.tile_width;
    let height = values.gallery_height;
    let mut drawn = 0;
    let mut grid = div()
        .id("settings-ambient-gallery")
        .debug_selector(|| "settings-ambient-gallery".into())
        .role(Role::ListBox)
        .aria_label(fl!("settings-sidebar-ambient"))
        .track_focus(&focus)
        .on_key_down(move |event, window, cx| on_key_down(event, window, cx))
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
                let tile = tile(look, style, drawn, width, values, on_report);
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

/// One style's tile: its preview over its name, the check while it is the
/// scene in force, and the ring while the keys are on it.
fn tile(
    look: SettingsLook<'_>,
    style: Ambient,
    index: usize,
    width: f32,
    values: &Values<'_>,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let current = style == values.current;
    let selected = index == values.selected;
    let name: SharedString = message(style.message(), &[]).into();
    let spelling = style.as_str();
    // The tile's own group, so the lift a pointer gives the tile brings its
    // preview and its name up with it.
    let group: SharedString = format!("settings-ambient-tile-{spelling}").into();
    let pick = on_report.clone();
    // A window that draws the scene live shows the tile under the pointer, as
    // the keys show the one they are on.
    let preview = on_report.clone();
    div()
        .id(group.clone())
        .debug_selector(move || format!("settings-ambient-tile-{spelling}"))
        .role(Role::ListBoxOption)
        .aria_label(name.clone())
        .aria_selected(selected || current)
        .when(selected, |tile| tile.aria_active_descendant())
        .group(group.clone())
        .relative()
        .flex()
        .flex_col()
        .gap(px(5.))
        .w(px(width))
        .p(px(4.))
        .rounded(px(TILE_CORNER))
        .border_1()
        .border_color(match selected {
            true => rgb(look.primary()),
            false => rgb(0x000000).opacity(0.),
        })
        .when(selected, |tile| tile.shadow(focus::ring(&look)))
        .cursor_pointer()
        .hover(|style| {
            style
                .bg(rgb(look.active).opacity(0.45))
                .border_color(rgb(look.active))
        })
        .on_click(move |_, window, cx| pick(Report::Pick(style), window, cx))
        .on_hover(move |hovered, window, cx| {
            if *hovered {
                preview(Report::Preview(style), window, cx);
            }
        })
        .child(
            preview_thumb(
                style,
                look,
                values.colours,
                values.ornaments,
                format!("settings-ambient-tile-{spelling}-thumb").into(),
                current.then(|| look.primary()),
            )
            .w_full()
            .aspect_ratio(2.)
            .opacity(0.88)
            .group_hover(group.clone(), |thumb| thumb.opacity(1.)),
        )
        .child(
            div()
                .w_full()
                .min_w_0()
                .truncate()
                .text_size(look.text(11.))
                .line_height(look.text(14.))
                .text_color(rgb(match current {
                    true => look.foreground,
                    false => look.subtext(),
                }))
                .when(current, |caption| caption.font_weight(FontWeight::SEMIBOLD))
                .group_hover(group.clone(), |caption| {
                    caption.text_color(rgb(look.foreground))
                })
                .child(name),
        )
        .when(current, |tile| tile.child(check_badge(look)))
}

/// The disc over a tile's preview that marks the scene in force, which a test
/// finds by [`CHECK`].
fn check_badge(look: SettingsLook<'_>) -> impl IntoElement {
    div()
        .debug_selector(|| CHECK.into())
        .absolute()
        .top(px(8.))
        .inset_e(px(8.))
        .size(px(16.))
        .rounded_full()
        .bg(rgb(look.primary()))
        .flex()
        .items_center()
        .justify_center()
        .text_color(rgb(CHECK_INK))
        .child(svg().path("icons/check.svg").size(px(10.)))
}

#[cfg(test)]
mod tests;
