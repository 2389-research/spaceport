//! The transport under the stage: every control the reference puts there.
//!
//! A control is drawn only as far as the stage can honour it. Previous, next, the
//! scene picker, play/pause and the Music toggle all need something to move, a
//! catalog to walk or a device to sing through, and slice 1 has none of those, so
//! they are drawn as plain labels: they take no click, hold no stop of the
//! keyboard, and announce the state they are stuck in rather than an action they
//! cannot take. Expand and the display options need no renderer, so they are real
//! buttons. Slice 2 turns the rest on without renaming anything.
//!
//! The row keeps [`TRANSPORT`] as a floor and grows with the text size, wrapping
//! its controls rather than shrinking them: an artwork preference never gets to
//! make the type smaller.

use super::document::TRANSPORT;
use super::session::{AboutSession, Control};
use crate::SpaceportWindow;
use crate::config::Theme;
use crate::i18n::fl;
use gpui::{prelude::*, *};
use spaceport_widgets::accessibility;

impl Control {
    /// The message the control announces. A control the still cannot honour says
    /// so in its own name, so a screen reader is never offered a dead action.
    pub(super) fn label(self, session: &AboutSession) -> String {
        match self {
            Self::Expand if session.expanded => fl!("about-transport-return"),
            Self::Expand => fl!("about-transport-expand"),
            Self::Music if session.music_off => fl!("about-transport-music-off"),
            Self::Music => fl!("about-transport-music-on"),
            Self::Next => fl!("about-transport-next-still"),
            Self::Options if session.options => fl!("about-transport-options-close"),
            Self::Options => fl!("about-transport-options"),
            Self::Pause if session.paused => fl!("about-transport-resume-still"),
            Self::Pause => fl!("about-transport-pause-still"),
            Self::Picker => session.still_label(),
            Self::Previous => fl!("about-transport-previous-still"),
        }
    }

    /// The glyph the control draws: the reference's own marks, which carry no
    /// letter and so are never read as words of their own.
    pub(super) fn glyph(self, session: &AboutSession) -> &'static str {
        match self {
            Self::Expand if session.expanded => "\u{21f2}",
            Self::Expand => "\u{26f6}",
            Self::Music => "\u{266a}",
            Self::Next => "\u{203a}",
            Self::Options => "\u{25c0}",
            Self::Pause => "\u{25b6}",
            Self::Picker => "\u{25be}",
            Self::Previous => "\u{2039}",
        }
    }

    /// The element id of the control, which its debug selector repeats.
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Expand => "about-expand",
            Self::Music => "about-music",
            Self::Next => "about-next",
            Self::Options => "about-display-options",
            Self::Pause => "about-pause",
            Self::Picker => "about-picker",
            Self::Previous => "about-previous",
        }
    }
}

impl SpaceportWindow {
    /// The transport row, in the order the reference lays it out.
    pub(super) fn render_about_transport(&self, text: f32, cx: &mut Context<Self>) -> Div {
        div()
            .debug_selector(|| "about-transport".into())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(text * 0.4))
            .w_full()
            .min_h(px(transport_height(text)))
            .px(px(text * 0.4))
            .child(self.render_transport_button(Control::Previous, cx))
            .child(self.render_transport_picker())
            .child(self.render_transport_button(Control::Next, cx))
            .child(self.render_transport_button(Control::Pause, cx))
            .child(self.render_transport_button(Control::Options, cx))
            .child(self.render_transport_button(Control::Expand, cx))
            .child(self.render_transport_button(Control::Music, cx))
    }

    /// The picker: the numbered scene menu the reference shows between the
    /// arrows, naming the still and the fact that it does not move.
    fn render_transport_picker(&self) -> Stateful<Div> {
        let control = Control::Picker;
        control_shell(
            &self.theme,
            control.id(),
            control.label(&self.about),
            control.enabled(),
        )
        .child(control.label(&self.about))
        .child(control.glyph(&self.about))
    }

    /// One control of the row: a button where the stage can honour it, and a
    /// label that says what it is doing where it cannot.
    fn render_transport_button(&self, control: Control, cx: &mut Context<Self>) -> Stateful<Div> {
        let label = control.label(&self.about);
        let focused = self.about.focused_control() == Some(control);
        let shell = control_shell(&self.theme, control.id(), label, control.enabled())
            .when(focused, |shell| {
                shell
                    .border_1()
                    .border_color(crate::menu::accent(&self.theme))
            })
            .child(control.glyph(&self.about));
        match control {
            Control::Options => shell.on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.about.toggle_options();
                cx.notify();
            })),
            Control::Expand => shell.on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.about.toggle_expanded();
                cx.notify();
            })),
            _ => shell,
        }
    }
}

/// The height the transport row keeps: the reference's floor, or one line of text
/// with the padding its controls draw, whichever is taller.
pub(super) fn transport_height(text: f32) -> f32 {
    TRANSPORT.max(text + 12.)
}

/// The box a control draws in: the theme's own border, the name it announces, and
/// no action at all where the stage cannot honour it.
pub(super) fn control_shell(
    theme: &Theme,
    id: &'static str,
    label: String,
    enabled: bool,
) -> Stateful<Div> {
    let shell = div()
        .id(ElementId::Name(id.into()))
        .debug_selector(move || id.to_owned())
        .role(Role::Button)
        .aria_label(label)
        .flex_none()
        .whitespace_nowrap()
        .px(px(6.))
        .rounded(px(3.));
    accessibility::disabled(shell, !enabled)
        .when(!enabled, |shell| shell.opacity(0.5))
        .when(enabled, |shell| {
            shell
                .cursor_pointer()
                .border_1()
                .border_color(rgb(theme.active))
                .hover(|style| style.border_color(rgb(theme.foreground)))
        })
}
