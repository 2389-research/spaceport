//! The case's transport: what PRD #1318 §4 puts under the screen — previous,
//! the picker well over a real control, next, pause and the eye — and the keys
//! PRD §8 gives them.
//!
//! Nothing here paints a scene. The transport holds the state the box names:
//! which of the ten scenes the picker and its count call out, whether the eye
//! hid the scroller band, and whether pause holds the scene. Every control is
//! dressed in the case's own palette, so the fixed frame rule (PRD §1) holds
//! while the picture under it changes.
//!
//! The music button and the volume slider are deliberately absent until slice
//! 6: a control that does nothing is a lying control, and the artifact has no
//! "not yet" state to draw.

use super::frame::{
    self, Bevel, CARET, COUNTER_PINK, Case, FOCUS_PINK, HOVER, INK, PRESSED, READOUT, WELL,
    WELL_HOVER,
};
use crate::{SpaceportWindow, i18n::fl};
use gpui::{prelude::*, *};

// PRD #1318 §5's ten scenes, in the order the disk plays them: demo content
// and a track listing, so the titles stay as the reference names them.
pub(in crate::about) const SCENES: [&str; 10] = [
    "Last Exit",     // i18n: data
    "Chrome Relay",  // i18n: data
    "Bad Sector",    // i18n: data
    "Sea of RAM",    // i18n: data
    "Burn Rate",     // i18n: data
    "Liquid Signal", // i18n: data
    "Sprite Rider",  // i18n: data
    "Deep Packet",   // i18n: data
    "Bounce Test",   // i18n: data
    "Outer Track",   // i18n: data
];

/// What the transport names: the scene the picker and its count call out,
/// whether the eye hid the scroller band, whether pause holds the scene, and
/// one focus handle per control so the keyboard's ring follows the square
/// silhouette of each.
pub(crate) struct Controls {
    pub(in crate::about) clean: bool,
    pub(in crate::about) keys: Keys,
    pub(in crate::about) paused: bool,
    pub(in crate::about) scene: usize,
}

/// One focus handle per control, made once per window: a control rebuilt
/// every frame tracks the same handle, so the ring never loses the keyboard.
pub(in crate::about) struct Keys {
    pub(in crate::about) close: FocusHandle,
    pub(in crate::about) eye: FocusHandle,
    pub(in crate::about) next: FocusHandle,
    pub(in crate::about) pause: FocusHandle,
    pub(in crate::about) picker: FocusHandle,
    pub(in crate::about) prev: FocusHandle,
}

impl Keys {
    fn new(cx: &mut Context<SpaceportWindow>) -> Self {
        Self {
            close: cx.focus_handle(),
            eye: cx.focus_handle(),
            next: cx.focus_handle(),
            pause: cx.focus_handle(),
            picker: cx.focus_handle(),
            prev: cx.focus_handle(),
        }
    }
}

impl Controls {
    /// The transport a window opens with.
    pub(crate) fn new(cx: &mut Context<SpaceportWindow>) -> Self {
        Self {
            clean: false,
            keys: Keys::new(cx),
            paused: false,
            scene: still_scene(),
        }
    }

    /// Whether the eye hid the scroller band.
    pub(in crate::about) fn cleaned(&self) -> bool {
        self.clean
    }

    /// The box opens on the scene its still was taken from, with the band
    /// showing and the scene held: every open starts where the disk does.
    pub(in crate::about) fn reset(&mut self) {
        self.clean = false;
        self.paused = false;
        self.scene = still_scene();
    }

    /// Which scene the picker holds, and what the count reads for it.
    pub(in crate::about) fn count(&self) -> String {
        count(self.scene)
    }

    /// The scene's title, as the picker paints it.
    pub(in crate::about) fn name(&self) -> &'static str {
        SCENES[self.scene]
    }

    /// The scene `by` scenes on, wrapping past either end.
    pub(in crate::about) fn step(&mut self, by: isize) {
        self.scene = (self.scene as isize + by).rem_euclid(SCENES.len() as isize) as usize;
    }
}

/// The scene the box opens on: the one the still was taken from.
fn still_scene() -> usize {
    super::still::SCENE - 1
}

/// What the count reads for `scene`: `07/10`, two digits and the disk's own
/// length, as the reference writes it.
pub(in crate::about) fn count(scene: usize) -> String {
    format!("{:02}/{}", scene + 1, SCENES.len())
}

/// The scene `key` names: `1`–`9` are the first nine and `0` is the tenth.
pub(in crate::about) fn digit(key: &str) -> Option<usize> {
    let mut keys = key.chars();
    let digit = keys.next()?.to_digit(10)? as usize;
    // One character only: `10` is two presses, not a key the disk has.
    keys.next().is_none().then_some((digit + 9) % 10)
}

/// One of the case's buttons, before it is placed: what it is called, what it
/// draws, and how it is dressed.
pub(in crate::about) struct Button {
    pub(in crate::about) bevel: Bevel,
    pub(in crate::about) height: f32,
    pub(in crate::about) icon: &'static str,
    pub(in crate::about) id: &'static str,
    pub(in crate::about) label: SharedString,
    pub(in crate::about) least: f32,
    pub(in crate::about) padding: f32,
    pub(in crate::about) size: f32,
}

/// A square button of the case: its icon centred on the face its bevel names,
/// lit the way its state says, and brightening under the pointer.
pub(in crate::about) fn button(button: Button, handle: &FocusHandle) -> Stateful<Div> {
    let id = button.id;
    let face = button.bevel.face;
    let raised = frame::bands(button.bevel);
    let pressed = frame::bands(Bevel::PRESSED);
    div()
        .id(id)
        .debug_selector(move || id.into())
        .role(Role::Button)
        .aria_label(button.label)
        .track_focus(handle)
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .h(px(button.height))
        .min_w(px(button.least))
        .px(px(button.padding))
        .bg(rgb(face))
        .text_color(rgb(INK))
        .shadow(raised)
        .cursor_pointer()
        .hover(|style| style.bg(rgb(HOVER)))
        .active(move |style| style.bg(rgb(PRESSED)).shadow(pressed))
        .child(crate::icons::icon(button.icon, button.size, INK))
        .child(ring(id, handle))
}

/// The keyboard's ring: `Case::FOCUS` pixels of `#ff48b0` one pixel outside
/// the control's own edge, over whatever sits beside it.
///
/// It tracks the control's own focus handle, so the ring lights with the
/// control and only under the keyboard: CSS's `:focus-visible`.
fn ring(id: &'static str, handle: &FocusHandle) -> Stateful<Div> {
    let out = -(Case::FOCUS_OFFSET + Case::FOCUS);
    div()
        .id(ElementId::Name(format!("{id}-ring").into()))
        .debug_selector(move || format!("{id}-ring"))
        .absolute()
        .top(px(out))
        .left(px(out))
        .right(px(out))
        .bottom(px(out))
        .border_2()
        .border_color(transparent_black())
        .track_focus(handle)
        .focus_visible(|style| style.border_color(rgb(FOCUS_PINK)))
}

impl SpaceportWindow {
    /// The transport row: the scene group on the start side, playback on the
    /// end side, wrapping where PRD §3 says it does.
    pub(super) fn render_transport(&self, case: &Case, cx: &mut Context<Self>) -> Div {
        let footer = div()
            .debug_selector(|| "about-disk-transport".into())
            .flex()
            .items_center()
            .justify_between()
            .gap(px(case.footer_gap()))
            .pt(px(7.))
            .pb(px(2.))
            .px(px(case.footer_inset()))
            .when(case.wraps(), |footer| footer.flex_wrap());
        footer
            .child(
                div()
                    .debug_selector(|| "about-disk-tracks".into())
                    .flex()
                    .items_center()
                    .gap(px(Case::GROUP))
                    .when(case.wraps(), |tracks| tracks.flex_1().min_w(px(286.)))
                    .child(self.render_step(case, -1, cx))
                    .child(self.render_picker(case, cx))
                    .child(self.render_step(case, 1, cx)),
            )
            .child(
                div()
                    .debug_selector(|| "about-disk-aux".into())
                    .flex()
                    .items_center()
                    .gap(px(Case::GROUP))
                    .when(case.wraps(), |aux| aux.flex_1())
                    .when(case.aux_full(), |aux| aux.w_full())
                    .child(self.render_pause(case, cx))
                    .child(self.render_eye(case, cx)),
            )
    }

    /// Previous or next: one scene either way, wrapping past either end.
    fn render_step(&self, case: &Case, by: isize, cx: &mut Context<Self>) -> Stateful<Div> {
        let keys = &self.about_controls.keys;
        let (id, icon, label, handle) = match by {
            -1 => (
                "about-disk-prev",
                "icons/about-disk-previous.svg",
                fl!("about-previous-scene"),
                keys.prev.clone(),
            ),
            _ => (
                "about-disk-next",
                "icons/about-disk-next.svg",
                fl!("about-next-scene"),
                keys.next.clone(),
            ),
        };
        button(
            Button {
                bevel: Bevel::RAISED,
                height: Case::TRANSPORT,
                icon,
                id,
                label: label.into(),
                least: case.button_width(),
                padding: case.button_padding(),
                size: Case::ICON,
            },
            &handle,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.about_controls.step(by);
            cx.notify();
        }))
    }

    /// The scene picker: a real, focusable control whose face paints only what
    /// it holds — the count, the scene's title, and the caret that says there
    /// is more of the disk behind it.
    fn render_picker(&self, case: &Case, cx: &mut Context<Self>) -> Stateful<Div> {
        let keys = &self.about_controls.keys;
        let controls = &self.about_controls;
        let picker = div()
            .id("about-disk-picker")
            .debug_selector(|| "about-disk-picker".into())
            .role(Role::ComboBox)
            .aria_label(format!("{} {}", controls.count(), controls.name()))
            .track_focus(&keys.picker)
            .relative()
            .flex()
            .items_center()
            .h(px(Case::TRANSPORT))
            .px(px(case.picker_padding()))
            .gap(px(case.picker_gap()))
            .bg(rgb(WELL))
            .text_color(rgb(READOUT))
            .text_size(px(case.picker_size()))
            .line_height(px(case.picker_size() * 1.25))
            .shadow(frame::bands(Bevel::WELL))
            .whitespace_nowrap()
            .cursor_pointer()
            .hover(|style| style.bg(rgb(WELL_HOVER)).text_color(rgb(0xffffff)))
            .when(case.picker_flexes(), |picker| picker.flex_1());
        let picker = if case.picker_flexes() {
            picker
        } else {
            picker.w(px(Case::PICKER))
        };
        picker
            .children(case.counts().then(|| {
                div()
                    .debug_selector(|| "about-disk-count".into())
                    .flex_none()
                    .text_size(px(case.count_size()))
                    .text_color(rgb(COUNTER_PINK))
                    .child(controls.count())
            }))
            .child(
                div()
                    .debug_selector(|| "about-disk-name".into())
                    .flex_1()
                    .child(controls.name()),
            )
            .children(case.caret().then(|| {
                crate::icons::icon("icons/about-disk-caret.svg", 12., CARET).into_any_element()
            }))
            .child(ring("about-disk-picker", &keys.picker))
            .on_key_down(cx.listener(Self::about_picker_key))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.about_controls.step(1);
                cx.notify();
            }))
    }

    /// Pause: the scene's own state, in its glyph and its name. Nothing else
    /// changes, as PRD §4.3 asks; the clock it will hold arrives with the
    /// renderer's slice, so `Space` stays unbound until there is something to
    /// stop.
    fn render_pause(&self, case: &Case, cx: &mut Context<Self>) -> Stateful<Div> {
        let keys = &self.about_controls.keys;
        let paused = self.about_controls.paused;
        let (icon, label) = if paused {
            ("icons/about-disk-play.svg", fl!("about-play"))
        } else {
            ("icons/about-disk-pause.svg", fl!("about-pause"))
        };
        button(
            Button {
                bevel: if paused {
                    Bevel::PRESSED
                } else {
                    Bevel::RAISED
                },
                height: Case::TRANSPORT,
                icon,
                id: "about-disk-pause",
                label: label.into(),
                least: case.button_width(),
                padding: case.button_padding(),
                size: Case::ICON,
            },
            &keys.pause,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.about_controls.paused = !this.about_controls.paused;
            cx.notify();
        }))
    }

    /// The eye: hides the scroller band together with the wordmark, and stays
    /// pressed while it is on, as PRD §4.4 has it.
    fn render_eye(&self, case: &Case, cx: &mut Context<Self>) -> Stateful<Div> {
        let keys = &self.about_controls.keys;
        let clean = self.about_controls.clean;
        button(
            Button {
                bevel: if clean { Bevel::PRESSED } else { Bevel::RAISED },
                height: Case::TRANSPORT,
                icon: "icons/about-disk-eye.svg",
                id: "about-disk-eye",
                label: fl!("about-clean-background").into(),
                least: case.button_width(),
                padding: case.button_padding(),
                size: Case::ICON,
            },
            &keys.eye,
        )
        .aria_toggled(if clean { Toggled::True } else { Toggled::False })
        .when(clean, |eye| {
            eye.child(
                crate::icons::icon("icons/about-disk-eye-slash.svg", Case::ICON, INK)
                    .into_any_element(),
            )
        })
        .on_click(cx.listener(|this, _, _, cx| {
            this.about_controls.clean = !this.about_controls.clean;
            cx.notify();
        }))
    }

    /// The keys PRD §8 gives the box, while `Page::About` holds the keyboard:
    /// the arrows step the scene, `1`–`9` and `0` jump, and `H` hides the
    /// band. Escape is the page's own, in the chrome's handler.
    ///
    /// A key with a modifier on it is ignored, and the picker keeps its own
    /// keys: while it holds the keyboard, the arrows and the digits are its
    /// own and never the page's.
    pub(crate) fn about_key(&mut self, event: &KeyDownEvent, window: &Window) -> bool {
        if event.keystroke.modifiers.modified() {
            return false;
        }
        let picker = self.about_controls.keys.picker.is_focused(window);
        let key = event.keystroke.key.to_ascii_lowercase();
        match (key.as_str(), picker) {
            ("left", false) => self.about_controls.step(-1),
            ("right", false) => self.about_controls.step(1),
            ("h", _) => self.about_controls.clean = !self.about_controls.clean,
            (key, false) => match digit(key) {
                Some(scene) => self.about_controls.scene = scene,
                None => return false,
            },
            _ => return false,
        }
        true
    }

    /// The picker's own keys: the arrows step it and nothing else reads them,
    /// so opening it never moves the box under the reader.
    fn about_picker_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.control || event.keystroke.modifiers.alt {
            return;
        }
        let by = match event.keystroke.key.to_ascii_lowercase().as_str() {
            "left" | "up" => -1,
            "right" | "down" => 1,
            _ => return,
        };
        cx.stop_propagation();
        self.about_controls.step(by);
        cx.notify();
    }
}
