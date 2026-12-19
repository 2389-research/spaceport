//! The transport under the stage: every control the reference puts there, at
//! the height it keeps, growing with the text instead of shrinking it.
//!
//! Every control that can act says what it will do. The arrows and the picker
//! choose the scene the live stage draws, motion pauses it, the options and the
//! expansion are the page's own surfaces, and the Music toggle is the reader's
//! consent to sound: pressing it on plays the scene's score and pressing it off
//! stops it. A process that may play no sound at all says so on that control and
//! takes no press, rather than claiming an effect it does not have.
//!
//! The row keeps [`TRANSPORT`] as a floor and grows with the text size, wrapping
//! its controls rather than shrinking them: an artwork preference never gets to
//! make the type smaller. A row too narrow for the picker's whole name drops the
//! tempo first and then the scene's name, while what the control announces stays
//! the whole of it ([`Words`]).

use super::document::TRANSPORT;
use super::session::{AboutSession, Control};
use crate::SpaceportWindow;
use crate::config::Theme;
use crate::i18n::fl;
use gpui::{prelude::*, *};
use spaceport_widgets::accessibility;

/// The share of the type's size one character of the panel's mono face takes,
/// which is what tells the row how much of the picker's name it can draw. It is
/// the widest the face the app falls back to draws a character, so a row is
/// never given a name it cannot hold: guessing narrow would wrap the row and
/// move every row of the document under it.
const ADVANCE: f32 = 0.82;
/// The share of the type's size one control's glyph takes.
const GLYPH_SHARE: f32 = 0.64;
/// The room a control keeps beside its glyph or its name: its padding each side
/// and its border.
const SHELL: f32 = 14.;
/// The gap the row leaves between two controls, and between the row's edge and
/// its first, in multiples of the type's size.
const GAP_SHARE: f32 = 0.4;
/// The gap the picker keeps between its name and the caret beside it, in pixels:
/// the row's budget subtracts it as the shell does.
const PICKER_GAP: f32 = 4.;

/// How much of the picker's name the row has room to draw. What the control
/// announces is always the whole of it, so a shortened row still says which
/// scene it is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Words {
    /// The slot, the scene and the tempo of its score.
    Full,
    /// The slot and the scene: the tempo is the first thing a narrow row drops.
    NoTempo,
    /// The slot alone, where even the scene's name does not fit.
    Slot,
}

impl Control {
    /// The message the control announces: what pressing it will do, and for the
    /// Music toggle the state it is in.
    pub(super) fn label(self, session: &AboutSession) -> String {
        match self {
            Self::Expand if session.expanded => fl!("about-transport-return"),
            Self::Expand => fl!("about-transport-expand"),
            // A box that may play no sound keeps the same words whether the
            // toggle is on or off: it can never be on there.
            Self::Music if !session.sound => fl!("about-transport-music-unavailable"),
            Self::Music if session.music_off => fl!("about-transport-music-off"),
            Self::Music => fl!("about-transport-music-on"),
            Self::Next => fl!("about-transport-next"),
            Self::Options if session.options => fl!("about-transport-options-close"),
            Self::Options => fl!("about-transport-options"),
            Self::Pause if session.paused => fl!("about-transport-resume"),
            Self::Pause => fl!("about-transport-pause"),
            Self::Picker => session.scene_label(),
            Self::Previous => fl!("about-transport-previous"),
        }
    }

    /// The glyph the control draws: the reference's own marks, which carry no
    /// letter and so are never read as words of their own. The motion control
    /// shows the pause bars while the drawing moves and the arrow while it is
    /// held, and the picker's caret is the menu under it.
    pub(super) fn glyph(self, session: &AboutSession) -> &'static str {
        match self {
            Self::Expand if session.expanded => "\u{21f2}",
            Self::Expand => "\u{26f6}",
            Self::Music => "\u{266a}",
            Self::Next => "\u{203a}",
            Self::Options => "\u{25c0}",
            Self::Pause if session.paused => "\u{25b6}",
            Self::Pause => "\u{2016}",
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

impl Words {
    /// The words the picker draws in this much room: the whole name, then
    /// without the tempo, then the slot alone.
    pub(super) fn label(self, session: &AboutSession) -> String {
        match self {
            Self::Full => session.scene_label(),
            Self::NoTempo => session.scene_label_without_tempo(),
            Self::Slot => session.slot_label(),
        }
    }
}

/// How much of the picker's name a row `width` wide can draw at `text` px, with
/// the other controls and the row's gaps beside it. The tempo goes first, then
/// the scene's name: the slot is what tells the reader where they are, so it is
/// the last thing to go.
pub(super) fn words(width: f32, text: f32, session: &AboutSession) -> Words {
    // Every control but the picker draws its one glyph, and the row leaves a
    // gap between each pair; the picker's own shell keeps its glyph beside the
    // name it draws.
    let beside = (Control::ALL.len() - 1) as f32 * (GLYPH_SHARE * text + SHELL)
        + (Control::ALL.len() - 1) as f32 * GAP_SHARE * text;
    // The picker's own shell holds its glyph beside the name at a 4 px gap: a
    // label that only just fits the box would wrap the row.
    let own = GLYPH_SHARE * text + SHELL + PICKER_GAP;
    let room = width - 2. * GAP_SHARE * text - beside - own;
    let fits = |label: &str| drawn_len(label) as f32 * ADVANCE * text <= room;
    if fits(&session.scene_label()) {
        Words::Full
    } else if fits(&session.scene_label_without_tempo()) {
        Words::NoTempo
    } else {
        Words::Slot
    }
}

/// How many characters of `label` take room on screen: Fluent isolates every
/// placeable in bidi controls, and those are drawn zero wide.
fn drawn_len(label: &str) -> usize {
    label
        .chars()
        .filter(|letter| !spaceport_client::text::unsafe_char(*letter))
        .count()
}

impl SpaceportWindow {
    /// The transport row, in the order the reference lays it out.
    pub(super) fn render_about_transport(
        &self,
        width: f32,
        text: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .debug_selector(|| "about-transport".into())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(text * GAP_SHARE))
            .w_full()
            .min_h(px(transport_height(text)))
            .px(px(text * 0.4))
            .children(Control::ALL.into_iter().map(|control| {
                match control {
                    Control::Picker => self
                        .render_transport_picker(words(width, text, &self.about), cx)
                        .into_any_element(),
                    control => self.render_transport_button(control, cx).into_any_element(),
                }
            }))
    }

    /// The picker: the numbered scene menu, naming the scene the stage draws.
    /// Its face shows as much of the name as the row has room for; its name is
    /// always the whole of it.
    fn render_transport_picker(&self, words: Words, cx: &mut Context<Self>) -> Stateful<Div> {
        let control = Control::Picker;
        let label = control.label(&self.about);
        // The name and the caret that opens the menu sit on one line, as a
        // control reads: a box of its own would stack them.
        let shell = control_shell(
            &self.theme,
            control.id(),
            label,
            control.enabled(&self.about),
        )
        .flex()
        .flex_row()
        .items_center()
        .gap(px(PICKER_GAP))
        .child(div().flex_none().child(words.label(&self.about)))
        .child(control.glyph(&self.about));
        self.transport_focus(shell, control, cx)
    }

    /// One control of the row: a button where the stage can honour it, and a
    /// label that says what it is doing where it cannot.
    fn render_transport_button(&self, control: Control, cx: &mut Context<Self>) -> Stateful<Div> {
        let label = control.label(&self.about);
        let shell = control_shell(
            &self.theme,
            control.id(),
            label,
            control.enabled(&self.about),
        )
        .child(control.glyph(&self.about));
        let shell = self.transport_focus(shell, control, cx);
        match control {
            Control::Previous => shell.on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.about.skip(false);
                cx.notify();
            })),
            Control::Next => shell.on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.about.skip(true);
                cx.notify();
            })),
            Control::Pause => shell.on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.about.toggle_motion();
                cx.notify();
            })),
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
            Control::Music => shell.on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_about_music(cx);
            })),
            Control::Picker => shell,
        }
    }

    /// What the transport draws when the picker holds the keyboard: the row's
    /// ring, and the menu it opens.
    fn transport_focus(
        &self,
        shell: Stateful<Div>,
        control: Control,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let focused = self.about.focused_control() == Some(control);
        shell
            .when(focused, |shell| {
                shell
                    .border_1()
                    .border_color(crate::menu::accent(&self.theme))
            })
            .when(control == Control::Picker, |shell| {
                shell.on_click(cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.about.toggle_picker();
                    cx.notify();
                }))
            })
    }
}

/// The height the transport row keeps: the reference's 34 px floor, or one line
/// of text — set at the reading area's 1.35 line height — with the padding its
/// controls draw, whichever is taller. The type is never shrunk to keep the
/// floor; the row wraps and grows instead.
pub(super) fn transport_height(text: f32) -> f32 {
    TRANSPORT.max(super::document::reading_leading(text) + 8.)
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
