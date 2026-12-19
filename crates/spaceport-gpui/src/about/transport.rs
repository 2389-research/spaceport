//! The transport under the stage: every control the reference puts there, at
//! the height it keeps, growing with the text instead of shrinking it.
//!
//! Every control that can act says what it will do. The arrows and the picker
//! choose the scene the live stage draws, motion pauses it, the options and the
//! expansion are the page's own surfaces, and the Music toggle is the reader's
//! consent to sound: pressing it on plays the scene's score and pressing it off
//! stops it. The row ends on the level that score plays at — the reference's own
//! `#volume` range at its 74 px, 0 to 100 from 45 — which is the reader's to move
//! once there is a song, and says so while there is none. A process that may play
//! no sound at all says so on the Music toggle and takes no press, rather than
//! claiming an effect it does not have.
//!
//! The row keeps [`TRANSPORT`] as a floor and grows with the text size, wrapping
//! its controls rather than shrinking them: an artwork preference never gets to
//! make the type smaller. A row too narrow for the picker's whole name drops the
//! tempo first and then the scene's name, while what the control announces stays
//! the whole of it ([`Words`]).

use super::document::TRANSPORT;
use super::session::{AboutSession, Control, VOLUME_STEP, volume_at};
use crate::SpaceportWindow;
use crate::config::Theme;
use crate::i18n::fl;
use gpui::{prelude::*, *};
use spaceport_sound::MAX_VOLUME;
use spaceport_widgets::{accessibility, slider};

/// The share of the type's size one character of the panel's mono face takes,
/// which is what tells the row how much of the picker's name it can draw. It is
/// the widest the face the app falls back to draws a character, so a row is
/// never given a name it cannot hold: guessing narrow would wrap the row and
/// move every row of the document under it.
const ADVANCE: f32 = 0.82;
/// The share of the type's size one control's glyph takes.
const GLYPH_SHARE: f32 = 0.64;
/// The room a control keeps beside its glyph, its name or its track: its padding
/// each side and its border. The picker's budget adds it to the row's own, so a
/// test can ask what the volume row costs the name beside it.
pub(super) const SHELL: f32 = 14.;
/// The gap the row leaves between two controls, and between the row's edge and
/// its first, in multiples of the type's size.
const GAP_SHARE: f32 = 0.4;
/// The gap the picker keeps between its name and the caret beside it, in pixels:
/// the row's budget subtracts it as the shell does.
const PICKER_GAP: f32 = 4.;
/// The width the volume row's track keeps, in pixels: the reference's own
/// `#volume{width:74px}` in its 34 px transport. It does not grow with the text,
/// because a level is not a word.
pub(super) const VOLUME: f32 = 74.;
/// The height of the track's bar, and of the box around it that takes the
/// pointer: a bar thin enough to read at 34 px, with a target tall enough to hit.
const VOLUME_BAR: f32 = 5.;
const VOLUME_TARGET: f32 = 18.;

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

/// The volume row's own drag: the pointer is moving the box's Music volume
/// along its track.
#[derive(Clone, Copy)]
struct VolumeDrag;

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
            Self::Volume => fl!("about-transport-volume", percent = session.volume),
        }
    }

    /// The glyph the control draws: the reference's own marks, which carry no
    /// letter and so are never read as words of their own. The motion control
    /// shows the pause bars while the drawing moves and the arrow while it is
    /// held, the picker's caret is the menu under it, and the volume row draws a
    /// track instead of any mark at all.
    pub(super) fn glyph(self, session: &AboutSession) -> Option<&'static str> {
        match self {
            Self::Expand if session.expanded => Some("\u{21f2}"),
            Self::Expand => Some("\u{26f6}"),
            Self::Music => Some("\u{266a}"),
            Self::Next => Some("\u{203a}"),
            Self::Options => Some("\u{25c0}"),
            Self::Pause if session.paused => Some("\u{25b6}"),
            Self::Pause => Some("\u{2016}"),
            Self::Picker => Some("\u{25be}"),
            Self::Previous => Some("\u{2039}"),
            Self::Volume => None,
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
            Self::Volume => "about-volume",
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
    // The controls that draw a glyph each take one and its shell, the volume row
    // takes its track and its shell, and the row leaves a gap between each pair;
    // the picker's own shell keeps its glyph beside the name it draws.
    let beside = Control::GLYPHS as f32 * (GLYPH_SHARE * text + SHELL)
        + VOLUME
        + SHELL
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
                    Control::Volume => self.render_transport_volume(cx).into_any_element(),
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
            Role::Button,
            control.enabled(&self.about),
        )
        .flex()
        .flex_row()
        .items_center()
        .gap(px(PICKER_GAP))
        .child(div().flex_none().child(words.label(&self.about)))
        .children(control.glyph(&self.about));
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
            Role::Button,
            control.enabled(&self.about),
        )
        .children(control.glyph(&self.about));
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
            // The picker and the volume row draw themselves, and never here.
            Control::Picker | Control::Volume => shell,
        }
    }

    /// The volume row: the level the box's music plays at, as the reference's own
    /// range — 0 to 100 across [`VOLUME`] pixels, from 45 at an open — with the
    /// reader's pointer and the keyboard both moving it. Until a song is playing
    /// there is no level to set, so the row is drawn attenuated and takes
    /// neither the pointer nor the arrows.
    fn render_transport_volume(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let control = Control::Volume;
        let enabled = control.enabled(&self.about);
        let level = f32::from(self.about.volume) / f32::from(MAX_VOLUME);
        let shell = control_shell(
            &self.theme,
            control.id(),
            control.label(&self.about),
            Role::Slider,
            enabled,
        )
        .flex()
        .flex_row()
        .items_center()
        .aria_numeric_value(f64::from(self.about.volume))
        .aria_min_numeric_value(0.)
        .aria_max_numeric_value(f64::from(MAX_VOLUME))
        .aria_numeric_value_step(f64::from(VOLUME_STEP))
        .child(self.render_volume_track(level, enabled, cx));
        self.transport_focus(shell, control, cx)
    }

    /// The track the level is read along, with the share of it the level fills
    /// painted in the theme's accent. A drag along it sets the level, as the chat
    /// forms' sliders do, and a press on it is the row's rather than the panel's;
    /// the keyboard moves it a step at a time. A press that does not move sets
    /// nothing, which is why the arrows exist.
    fn render_volume_track(
        &self,
        level: f32,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let fill = if enabled {
            crate::menu::accent(&self.theme)
        } else {
            rgb(self.theme.active)
        };
        div()
            .id(ElementId::Name("about-volume-track".into()))
            .debug_selector(|| "about-volume-track".into())
            .flex_none()
            .w(px(VOLUME))
            .h(px(VOLUME_TARGET))
            .flex()
            .items_center()
            .when(enabled, |track| {
                track
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_drag(VolumeDrag, |_, _, _, cx| cx.new(|_| Empty))
                    .on_drag_move(
                        cx.listener(|this, event: &DragMoveEvent<VolumeDrag>, _, cx| {
                            let along =
                                slider::pointer_fraction(event.event.position.x, event.bounds);
                            this.set_about_volume(volume_at(along), cx);
                        }),
                    )
            })
            .child(
                div()
                    .w_full()
                    .h(px(VOLUME_BAR))
                    .rounded_full()
                    .bg(rgb(self.theme.active))
                    .child(div().w(relative(level)).h_full().rounded_full().bg(fill)),
            )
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
/// no action at all where the stage cannot honour it. A button and the volume
/// row wear the same box and say which of the two they are through `role`.
pub(super) fn control_shell(
    theme: &Theme,
    id: &'static str,
    label: String,
    role: Role,
    enabled: bool,
) -> Stateful<Div> {
    let shell = div()
        .id(ElementId::Name(id.into()))
        .debug_selector(move || id.to_owned())
        .role(role)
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
