//! One style's tile in the ambient gallery: its preview over its name, the
//! check while it is the scene in force, and, on a study's tile, the toggle at
//! the top-left of the preview that lists or unlists the study in
//! `ambient_colour_studies`.
//!
//! The tile is a roleless wrapper that groups its hover; the option inside it
//! is the one `Role::ListBoxOption` the keyboard cursor and the pick name, and
//! the toggle is its sibling rather than its child, so no interactive node
//! sits inside the option. The toggle is shown only on a study: `off`, the
//! beacon, the garden and the weather have no authored pair to draw.

use super::*;
use spaceport_widgets::accessibility;

/// The selector the check on the scene in force answers to.
const CHECK: &str = "settings-ambient-check";
/// The glyph on the disc that marks the scene in force, as the mockup draws it:
/// dark in either theme, whatever colour the disc takes.
const CHECK_INK: u32 = 0x0d1a12;

/// One style's tile: its wrapper, the option that picks it, the check while it
/// is the scene in force, the ring while the keys are on it, and on a study the
/// toggle that lists the study's own colours.
pub(super) fn tile(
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
    // A window that draws the scene live shows the tile under the pointer, as
    // the keys show the one they are on.
    let preview = on_report.clone();
    let study = matches!(scene::study::scene(style), Some(Scene::Study(_)));
    div()
        .id(group.clone())
        .debug_selector(move || format!("settings-ambient-tile-{spelling}"))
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
        .hover(|style| {
            style
                .bg(rgb(look.active).opacity(0.45))
                .border_color(rgb(look.active))
        })
        .on_hover(move |hovered, window, cx| {
            if *hovered {
                preview(Report::Preview(style), window, cx);
            }
        })
        .child(option(look, style, name, index, &group, values, on_report))
        .when(study, |tile| {
            tile.child(colour_toggle(
                look,
                style,
                values.colour_studies.contains(&style) || values.colours == AmbientColours::Own,
                values.colours != AmbientColours::Own,
                on_report,
            ))
        })
        .when(current, |tile| tile.child(check_badge(look)))
}

/// The option that names the style: its preview over its name, which picks the
/// style and carries the keyboard cursor's announcement while the keys are on
/// it. It holds no interactive child.
fn option(
    look: SettingsLook<'_>,
    style: Ambient,
    name: SharedString,
    index: usize,
    group: &SharedString,
    values: &Values<'_>,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let current = style == values.current;
    let selected = index == values.selected;
    let colours = values.colours_for(style);
    let pick = on_report.clone();
    let spelling = style.as_str();
    let option_id: SharedString = format!("settings-ambient-option-{spelling}").into();
    let selector: SharedString = format!("settings-ambient-tile-{spelling}-pick").into();
    let group = group.clone();
    div()
        .id(option_id)
        .debug_selector(move || selector.to_string())
        .role(Role::ListBoxOption)
        .aria_label(name.clone())
        .aria_selected(selected || current)
        .when(selected, |option| option.aria_active_descendant())
        .flex()
        .flex_col()
        .gap(px(5.))
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .on_click(move |_, window, cx| pick(Report::Pick(style), window, cx))
        .child(
            preview_thumb(
                style,
                look,
                colours,
                values.ornaments,
                format!("settings-ambient-tile-{spelling}-thumb").into(),
                current.then(|| look.primary()),
            )
            .w_full()
            .aspect_ratio(scene::PREVIEW_ASPECT)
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
                .group_hover(group, |caption| caption.text_color(rgb(look.foreground)))
                .child(name),
        )
}

/// The small disc at the top-left of a study's preview that lists the study in
/// `ambient_colour_studies` or takes it out. It is a sibling of the option, so
/// clicking it stops there instead of picking the style, and it is checked and
/// disabled while `ambient_colours` is `Own`, when every study is its own
/// anyway.
fn colour_toggle(
    look: SettingsLook<'_>,
    style: Ambient,
    pressed: bool,
    enabled: bool,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let report = on_report.clone();
    let name = message(style.message(), &[]);
    let spelling = style.as_str();
    let selector: SharedString = format!("settings-ambient-tile-{spelling}-colours").into();
    let pointer_selector = selector.clone();
    let hint: SharedString = match enabled {
        true => fl!("settings-ambient-tile-colours-draw", style = name.as_str()),
        false => fl!("settings-ambient-tile-colours-locked"),
    }
    .into();
    let foreground = look.foreground;
    let surface = look.surface;
    let glyph = match pressed {
        true => CHECK_INK,
        false => look.muted,
    };
    let toggle = div()
        .id(ElementId::Name(selector))
        .debug_selector(move || pointer_selector.to_string())
        .role(Role::Button)
        .aria_label(fl!("settings-ambient-tile-colours", style = name.as_str()))
        .aria_toggled(if pressed {
            Toggled::True
        } else {
            Toggled::False
        })
        // The disc sits over the option's preview, so it takes the click
        // itself, and a disabled disc consumes it instead of picking the style.
        .occlude()
        .absolute()
        .top(px(8.))
        .inset_s(px(8.))
        .size(px(16.))
        .rounded_full()
        .border_1()
        .border_color(rgb(match pressed {
            true => look.primary(),
            false => look.active,
        }))
        .bg(match pressed {
            true => rgb(look.primary()),
            false => rgb(look.surface).opacity(0.72),
        })
        .flex()
        .items_center()
        .justify_center()
        .tooltip(move |_, cx| {
            cx.new(|_| Hint {
                text: hint.clone(),
                foreground,
                surface,
            })
            .into()
        })
        .child(div().size(px(6.)).rounded_full().bg(rgb(glyph)));
    accessibility::disabled(toggle, !enabled)
        .when(enabled, |toggle| {
            toggle.cursor_pointer().on_click(move |_, window, cx| {
                cx.stop_propagation();
                report(Report::ToggleColour(style), window, cx);
            })
        })
        .when(!enabled, |toggle| toggle.opacity(0.65))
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

/// The tooltip the colour toggle shows on hover, in the panel's own colours.
struct Hint {
    text: SharedString,
    foreground: u32,
    surface: u32,
}

impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(8.))
            .py(px(4.))
            .rounded(px(corners::CONTROL))
            .shadow_md()
            .text_size(px(12.))
            .text_color(rgb(self.foreground))
            .bg(rgb(self.surface))
            .child(self.text.clone())
    }
}
