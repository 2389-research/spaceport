// ABOUTME: Paint a backend terminal and deliver keyboard and pointer events to its worker.
// ABOUTME: Keep the view and input handler bound to the same attachment.
//! A backend terminal drawn by the app: its own focus, keys, and IME
//! text, painted with the window's terminal painter. One per tab showing it;
//! any number may show the same terminal, as observers.

mod accessibility;
pub(super) mod keys;
mod paint;
pub(super) mod paste;
pub(crate) use paint::PanePaint;
mod pointer;

use super::{
    screen::Screen,
    selection::Selection,
    worker::{Command, Link},
};
use crate::{
    config::{OptionAsAlt, Padding},
    i18n::fl,
    terminal::{CellMetrics, HeldKeys, key_input, viewport},
    terminal_painter::{BlinkAsked, Ground, TerminalPainter},
};
use gpui::{prelude::*, *};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use spaceport_backend::{ClientKeyCode, ClientKeyKind};
use spaceport_backend::{
    ClientMousePosition, ClientPaneInputEvent, FrameData, Refusal, Size, TerminalId,
};
use std::{cell::RefCell, ops::Range, rc::Rc, sync::Arc};

/// How the window draws terminals, copied into each view and refreshed when
/// fonts, theme, or options change.
#[derive(Clone, PartialEq)]
pub(crate) struct Look {
    pub(crate) background: Hsla,
    pub(crate) cell_height: f32,
    pub(crate) cell_width: f32,
    pub(crate) font: Font,
    pub(crate) ground: Ground,
    pub(crate) option_as_alt: OptionAsAlt,
    pub(crate) padding: Padding,
}

fn shared_scale(width: f32, height: f32, grid_width: f32, grid_height: f32) -> f32 {
    (width / grid_width).min(height / grid_height).clamp(0., 1.)
}

impl Look {
    pub(crate) fn with_graphics(mut self, graphics: Option<&super::Graphics>) -> Self {
        if let Some(g) = graphics {
            self.cell_width = self.cell_height * g.cell_aspect();
        }
        self
    }

    /// Fit images as a unit. Keep shared text at the configured size, including
    /// while waiting for Rex to resize or when a different client owns the grid.
    pub(crate) fn shared_layout(
        &self,
        frame: &FrameData,
        bounds: Bounds<Pixels>,
        graphics: bool,
    ) -> (Point<Pixels>, f32) {
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        if graphics {
            return (
                bounds.origin,
                shared_scale(
                    width,
                    height,
                    self.cell_width * f32::from(frame.width),
                    self.cell_height * f32::from(frame.height),
                ),
            );
        }
        let Some(cursor) = &frame.cursor else {
            return (bounds.origin, 1.);
        };
        let fits = viewport(width, height, self.cell_width, self.cell_height);
        let offset = CellMetrics::new(self.cell_width, self.cell_height).origin(
            cursor.x.saturating_sub(fits.cols.saturating_sub(1)),
            cursor.y.saturating_sub(fits.rows.saturating_sub(1)),
        );
        (bounds.origin - offset, 1.)
    }
}

/// The least room a split's cells keep from their pane's edges, across
/// and down.
const PANE_PADDING: (f32, f32) = (6., 3.);

/// The wire's Control modifier bit: shift is 1, control 2, alt 4.
#[cfg(any(target_os = "macos", target_os = "linux"))]
const CONTROL: u8 = 0b10;

/// Whether `input` abandons the shell's line and starts a fresh one: Ctrl-C,
/// which terminal programs read as an interrupt. A release is only the tail
/// of a press that was itself dropped.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn abandons_line(input: &ClientPaneInputEvent) -> bool {
    matches!(
        input,
        ClientPaneInputEvent::Key {
            code: ClientKeyCode::Char('c' | 'C'),
            kind: ClientKeyKind::Press | ClientKeyKind::Repeat,
            modifiers,
            ..
        } if *modifiers & CONTROL != 0
    )
}

/// How a pane of a split draws its cells, from the tab layout's chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PaneLook {
    /// The cells' top and bottom corners, matching a rounded pane.
    pub(crate) corners: (f32, f32),
    /// The veil over a pane not in use, out of 255. Its cursor hides too, so
    /// only the pane keys go to shows one.
    pub(crate) veil: Option<u8>,
}

pub(crate) struct CoreTerminalView {
    /// The blink half this view asked the window for last, so a cursor that
    /// turns asks once rather than every tick the painter is shared with.
    blink_asked: BlinkAsked,
    /// Where the cells were last painted, for the IME's candidate window.
    bounds: Option<Bounds<Pixels>>,
    focus: FocusHandle,
    /// Releases for keys pressed while the program asked for them.
    held_keys: HeldKeys,
    /// Match the position sent to the terminal, including subcell motion on images.
    hovered: Option<ClientMousePosition>,
    id: TerminalId,
    /// Rex: typing this view dropped, so the shell's line is not the user's
    /// to submit yet. See [`CoreTerminalView::send_shared`].
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    input_held: bool,
    link: Link,
    look: Look,
    /// Text an IME is composing; committed text goes to the terminal.
    marked: String,
    /// A mirror's view: it watches and never types.
    observe: bool,
    painter: Rc<RefCell<TerminalPainter>>,
    /// Set while the view is a pane of a split.
    pane: Option<PaneLook>,
    /// Where the button held down is going.
    press: Option<pointer::Press>,
    selection: Option<Selection>,
    /// The configured font and theme for the selected shared Rex grid.
    pub(crate) shared_grid: Option<(f32, crate::config::Theme)>,
    /// The last frame painted with its cursor hidden, and the frame it came
    /// from, so a veiled pane copies a frame once rather than every paint.
    sleeping: Option<(Arc<FrameData>, Arc<FrameData>)>,
    screen: Screen,
    sent_focus: Option<bool>,
    sent_size: Option<Size>,
    // Only an observed matching grid confirms a shared resize.
    fit_retry: Option<std::time::Instant>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) wait_for_frame: bool,
    /// Wheel motion short of a whole row, kept for the next event.
    wheel_rest: f32,
}

impl CoreTerminalView {
    pub(crate) fn new(
        id: TerminalId,
        link: Link,
        look: Look,
        painter: Rc<RefCell<TerminalPainter>>,
        observe: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            blink_asked: BlinkAsked::default(),
            bounds: None,
            focus: cx.focus_handle(),
            held_keys: HeldKeys::default(),
            hovered: None,
            id,
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            input_held: false,
            link,
            look,
            marked: String::new(),
            observe,
            painter,
            pane: None,
            press: None,
            selection: None,
            shared_grid: None,
            sleeping: None,
            screen: Screen::default(),
            sent_focus: None,
            sent_size: None,
            fit_retry: None,
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            wait_for_frame: false,
            wheel_rest: 0.,
        }
    }

    pub(crate) fn title(&self) -> Option<&str> {
        self.screen.title.as_deref()
    }

    pub(crate) fn focus_handle(&self) -> &FocusHandle {
        &self.focus
    }

    /// Whether the program reads the mouse itself, so its presses, including
    /// a right-click, are its own rather than a menu's.
    pub(crate) fn reads_mouse(&self) -> bool {
        self.screen.mouse_reporting && !self.in_history()
    }

    fn in_history(&self) -> bool {
        self.screen
            .scroll
            .is_some_and(|scroll| scroll.offset_from_bottom > 0)
    }

    /// Rows of history the pane was scrolled back from its live bottom, when
    /// its backend keeps history at all.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn history_offset(&self) -> Option<u64> {
        Some(self.screen.scroll?.offset_from_bottom)
    }

    /// Whether the terminal's program ended.
    pub(crate) fn ended(&self) -> bool {
        self.screen.ended.is_some()
    }

    /// Records the ending its worker reports when a program exits, so a test
    /// can tick the window without an attached Core.
    #[cfg(all(test, unix))]
    pub(crate) fn end_for_test(&mut self, cx: &mut Context<Self>) {
        self.screen.apply(spaceport_backend::SurfaceUpdate::Ended(
            spaceport_backend::Exit { code: Some(0) },
        ));
        cx.notify();
    }

    /// Records why its worker could not show the terminal, which the tab
    /// says in place of the screen, as it does without an attached Core.
    #[cfg(all(test, unix))]
    pub(crate) fn fail_for_test(&mut self, reason: &str, cx: &mut Context<Self>) {
        self.screen.failure = Some(reason.to_owned());
        cx.notify();
    }

    /// Records the history offset a worker would report, so a test can check
    /// what a saved layout keeps without a live history.
    #[cfg(all(test, unix))]
    pub(crate) fn scroll_for_test(&mut self, offset_from_bottom: u64) {
        self.screen.scroll = Some(spaceport_backend::PaneSurfaceScrollMetrics {
            max_offset_from_bottom: offset_from_bottom,
            offset_from_bottom,
            viewport_rows: 24,
        });
    }

    /// Where the terminal's cells were last laid out, in the window.
    pub(crate) fn bounds(&self) -> Option<Bounds<Pixels>> {
        self.bounds
    }

    /// The size the terminal was last given, in cells.
    pub(crate) fn size(&self) -> Option<Size> {
        self.sent_size
    }

    /// Draws the view as a pane of a split, or bare. Read by this frame's
    /// render, which follows the window's, so it needs no notify.
    pub(crate) fn set_pane(&mut self, pane: Option<PaneLook>) {
        self.pane = pane;
    }

    /// The frame to paint: a veiled pane's with its cursor hidden.
    fn frame_to_paint(&mut self) -> Option<Arc<FrameData>> {
        let frame = self.screen.frame.clone()?;
        let veiled = self.pane.is_some_and(|pane| pane.veil.is_some());
        if !veiled || frame.cursor.is_none() {
            self.sleeping = None;
            return Some(frame);
        }
        if let Some((source, hidden)) = &self.sleeping
            && Arc::ptr_eq(source, &frame)
        {
            return Some(hidden.clone());
        }
        let mut hidden = (*frame).clone();
        hidden.cursor = None;
        let hidden = Arc::new(hidden);
        self.sleeping = Some((frame, hidden.clone()));
        Some(hidden)
    }

    pub(crate) fn changed(&self) -> bool {
        self.link.mailbox.changed()
    }

    /// Takes what the worker produced; true when there was something.
    pub(crate) fn poll(&mut self, cx: &mut Context<Self>) -> bool {
        self.poll_blink(cx);
        let Some(screen) = self.link.mailbox.take() else {
            return false;
        };
        self.screen = screen;
        cx.notify();
        true
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn resume_shared(&mut self, cx: &mut Context<Self>) {
        self.held_keys = HeldKeys::default();
        self.marked.clear();
        self.press = None;
        self.selection = None;
        self.hovered = None;
        self.wheel_rest = 0.;
        self.sent_focus = None;
        self.sent_size = None;
        self.fit_retry = None;
        self.poll(cx);
        self.link.mailbox.resume();
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn shared_look_matches(
        &self,
        look: &Look,
        size: f32,
        theme: &crate::config::Theme,
    ) -> bool {
        self.look == *look
            && self
                .shared_grid
                .as_ref()
                .is_some_and(|(s, t)| *s == size && t == theme)
    }

    pub(crate) fn set_look(&mut self, look: Look, cx: &mut Context<Self>) {
        self.look = look;
        cx.notify();
    }

    pub(crate) fn live_screen(&self) -> Option<&Screen> {
        (self.screen.failure.is_none() && !self.ended()).then_some(&self.screen)
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn received_frame(&self) -> bool {
        // A worker failure hides the live frame but retains the last cells.
        self.screen.frame.is_some()
    }

    pub(crate) fn live_frame(&self) -> Option<&FrameData> {
        self.live_screen()?.frame.as_deref()
    }

    #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
    pub(crate) fn failure(&self) -> Option<&str> {
        self.screen.failure.as_deref()
    }

    fn send(&mut self, input: ClientPaneInputEvent) {
        // A blinking cursor holds solid while the user types, so it is not
        // hidden between the keys of a word.
        if !matches!(input, ClientPaneInputEvent::Mouse { .. }) {
            self.painter.borrow_mut().typed(crate::motion::now());
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if self.wait_for_frame {
            self.send_shared(input);
            return;
        }
        self.link.send(Command::Input(input));
    }

    /// Rex input, which waits for the stream's first frame before it types.
    /// Typing that arrives early is dropped rather than stopped: the
    /// attachment stays verified, so the tab needs no reconnect. The shell's
    /// line then stays shut until Ctrl-C abandons it, because a Return after
    /// dropped keys would submit a command the user never typed in full.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn send_shared(&mut self, input: ClientPaneInputEvent) {
        let typing = !matches!(input, ClientPaneInputEvent::Mouse { .. });
        if !self.ready_for_input() {
            // Nothing typed before the first frame reaches the shell.
            self.input_held |= typing;
            return;
        }
        if typing && self.input_held && !abandons_line(&input) {
            return;
        }
        let sent = self.link.send(Command::Input(input));
        if typing {
            // A refused write never reached the shell, so its line stays shut.
            self.input_held = !sent;
        }
    }

    /// Whether this view can type into its attachment: its stream is up,
    /// painted a frame, and was told this view holds the keys.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn ready_for_input(&self) -> bool {
        !self.link.mailbox.stopped()
            && self.live_frame().is_some()
            && self.sent_focus != Some(false)
    }

    /// Whether typing is held back until Ctrl-C abandons the shell's line.
    /// The user reads this as the pane's status in place of the prompt.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn holds_input(&self) -> bool {
        self.line_interrupted() && self.ready_for_input()
    }

    /// A stopped worker cannot report readiness. Keep the line guard across that transition.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn line_interrupted(&self) -> bool {
        self.input_held
    }

    /// Asks for a frame when the cursor's blink turns, on its own clock, so a
    /// blinking cursor keeps blinking while the worker sends nothing. A
    /// steady, hidden, or still cursor never asks. Runs every tick, whether
    /// or not the worker had a frame, which is what keeps an idle Rex pane
    /// blinking.
    pub(crate) fn poll_blink(&mut self, cx: &mut Context<Self>) {
        let Some(cursor) = self
            .live_frame()
            .and_then(|frame| frame.cursor.as_ref())
            .filter(|cursor| cursor.visible)
        else {
            return;
        };
        let shown =
            self.painter
                .borrow()
                .cursor_shown(cursor, crate::motion::now(), cx.reduce_motion());
        if self.blink_asked.turn(shown) {
            cx.notify();
        }
    }

    fn cell_layout(&self, bounds: Bounds<Pixels>) -> (Point<Pixels>, f32) {
        if self.shared_grid.is_some()
            && let Some(frame) = &self.screen.frame
        {
            self.look
                .clone()
                .with_graphics(self.screen.graphics.as_deref())
                .shared_layout(
                    frame,
                    self.look.grid(bounds, self.screen.scroll).0,
                    self.screen.graphics.is_some(),
                )
        } else {
            (bounds.origin, 1.)
        }
    }

    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(crate) fn fit_sibling(&mut self, bounds: Bounds<Pixels>, look: Look) {
        self.look = look;
        self.fit(bounds);
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn recheck_grid(&self) -> bool {
        self.fit_retry
            .is_some_and(|deadline| std::time::Instant::now() >= deadline)
            && !self.link.mailbox.writes_pending()
            && self.screen.graphics.is_none()
            && self.screen.failure.is_none()
            && !self.ended()
    }

    /// Sizes the terminal to the cells that fit where it is laid out.
    fn fit(&mut self, bounds: Bounds<Pixels>) {
        self.bounds = Some(bounds);
        let (bounds, _) = self.look.grid(bounds, self.screen.scroll);
        if self.shared_grid.is_some()
            && (self.screen.frame.is_none()
                || self.screen.graphics.is_some()
                || self.screen.failure.is_some()
                || self.ended()
                || self.observe)
        {
            return;
        }
        let fits = viewport(
            f32::from(bounds.size.width),
            f32::from(bounds.size.height),
            self.look.cell_width,
            self.look.cell_height,
        );
        let Ok(size) = Size::new(fits.cols, fits.rows) else {
            return;
        };
        if self.shared_grid.is_some() {
            if fits.cols < 2 || bounds.size.height < px(self.look.cell_height) {
                return;
            }
            let matches = self
                .screen
                .frame
                .as_ref()
                .is_some_and(|f| (f.width, f.height) == (fits.cols, fits.rows));
            if matches && self.sent_size.is_none_or(|last| last == size) {
                self.sent_size = Some(size);
                self.fit_retry = None;
                return;
            }
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            if self.sent_size == Some(size) && (self.fit_retry.is_none() || self.recheck_grid()) {
                self.sent_size = None;
            }
        }
        if self.sent_size != Some(size) && self.link.send(Command::Resize(size)) {
            self.sent_size = Some(size);
            if self.shared_grid.is_some() {
                // Ownership can change without any terminal output.
                self.fit_retry =
                    Some(std::time::Instant::now() + std::time::Duration::from_secs(3));
            }
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        // Cmd-C copies a selection, as the window's copy does a Herdr pane's.
        if modifiers.platform
            && !modifiers.control
            && event.keystroke.key.eq_ignore_ascii_case("c")
            && self.copy_selection(cx)
        {
            cx.stop_propagation();
            window.prevent_default();
            return;
        }
        // Pasting reads the clipboard here, as the window does for a Herdr
        // pane; the Herdr pane behind this one must not take it.
        let has_text = || {
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .is_some_and(|text| !text.is_empty())
        };
        if paste::pastes(
            &event.keystroke,
            cfg!(any(windows, target_os = "linux")),
            has_text,
        ) {
            self.paste_clipboard(cx);
            cx.stop_propagation();
            window.prevent_default();
            return;
        }
        // The window's own shortcuts keep working over the terminal.
        self.held_keys.forget(&event.keystroke.key);
        if modifiers.platform {
            return;
        }
        // Typing ends a selection.
        if self.selection.take().is_some() {
            cx.notify();
        }
        let option_keys = match event.keystroke.modifiers.alt {
            true => crate::input::held_option_keys(),
            false => crate::config::OptionKeys::LEFT,
        };
        let alt_keys = self
            .look
            .option_as_alt
            .sends_alt(cx.keyboard_layout().id(), option_keys);
        if !self.marked.is_empty() {
            return;
        }
        // Printable text must bubble on: macOS calls the input handler only
        // for a key nothing handled. The window ignores keys while this view
        // holds focus, so none reach a Herdr 1 pane behind it. A program that
        // asked for every key gets printable keys as key events instead.
        let keys = self.screen.keys;
        let input = key_input(event, alt_keys).or_else(|| {
            keys.every_key
                .then(|| keys::printable_key(&event.keystroke, event.is_held))
                .flatten()
        });
        if let Some(input) = input {
            let input = self
                .held_keys
                .press(&event.keystroke.key, input, keys.releases);
            self.send(input);
            window.prevent_default();
            cx.stop_propagation();
        }
    }

    pub(crate) fn report_focus(&mut self, window: &Window) {
        let focused = self.focus.is_focused(window);
        if self.sent_focus != Some(focused) && self.link.send(Command::Focus(focused)) {
            self.sent_focus = Some(focused);
        }
    }

    fn status(&self) -> Option<String> {
        if let Some(failure) = &self.screen.failure {
            return Some(failure.clone());
        }
        if let Some(refusal) = self.screen.refused {
            return Some(match refusal {
                Refusal::Unsupported => fl!("core-terminals-resize-unsupported"),
                Refusal::Denied => fl!("core-terminals-resize-denied"),
            });
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if self.holds_input() {
            return Some(fl!("core-terminals-input-held"));
        }
        let ended = self.screen.ended.map(|exit| match exit.code {
            Some(code) => fl!("core-terminals-exited", code = code),
            None => fl!("core-terminals-ended"),
        });
        ended
            .or_else(|| {
                self.screen
                    .history_expired
                    .then(|| fl!("core-terminals-history-expired"))
            })
            .or_else(|| self.observe.then(|| fl!("core-terminals-watching")))
    }
}

impl Focusable for CoreTerminalView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl CoreTerminalView {
    /// What an assistive client reads of this pane: the rows it shows, with the
    /// cursor as the caret or the selection while one is drawn. `None` while no
    /// client listens, or before the pane is laid out.
    fn accessible_transcript(&self, window: &Window) -> Option<accessibility::Transcript> {
        if !window.is_a11y_active() {
            return None;
        }
        let bounds = self.bounds?;
        let (origin, content) = self.cell_layout(bounds);
        if !content.is_finite() || content <= 0. {
            return None;
        }
        let cell = (
            self.look.cell_width * content,
            self.look.cell_height * content,
        );
        // A row the pane clips is not shown, so only the ones that fit read.
        let rows = (f32::from(bounds.size.height) / cell.1) as u16;
        accessibility::Transcript::read(
            self.screen.frame.as_deref()?,
            self.selection.as_ref(),
            rows,
            cell,
            (f32::from(origin.x), f32::from(origin.y)),
            self.pane.is_none_or(|pane| pane.veil.is_none()),
        )
    }

    fn terminal_canvas(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let entity = cx.entity();
        let fitting = entity.clone();
        let painter = self.painter.clone();
        let look = self
            .look
            .clone()
            .with_graphics(self.screen.graphics.as_deref());
        let frame = self.frame_to_paint().map(|frame| PanePaint {
            frame,
            graphics: self.screen.graphics.clone(),
            scroll: self.screen.scroll,
            show_cursor: true,
        });
        let shared_grid = self.shared_grid.clone();
        let highlights = self.highlights();
        let focus = self.focus.clone();
        canvas(
            move |bounds, _, cx| fitting.update(cx, |view, _| view.fit(bounds)),
            move |bounds, _, window, cx| {
                window.handle_input(
                    &focus,
                    crate::input::TerminalInputHandler::new(bounds, entity, false),
                    cx,
                );
                let Some(frame) = &frame else {
                    return;
                };
                look.paint_terminal(
                    &mut painter.borrow_mut(),
                    frame,
                    bounds,
                    shared_grid,
                    &highlights,
                    window,
                    cx,
                );
            },
        )
        .size_full()
    }
}

impl Render for CoreTerminalView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.report_focus(window);
        let pane = self.pane;
        let background = self.look.background;
        let status = self.status();
        let transcript = self.accessible_transcript(window);
        let body = div()
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(self.terminal_canvas(cx))
            .when_some(pane.and_then(|pane| pane.veil), |body, veil| {
                body.child(
                    div()
                        .absolute()
                        .inset_0()
                        .bg(background.opacity(f32::from(veil) / 255.)),
                )
            })
            .when_some(status, |body, status| {
                body.child(
                    div()
                        .absolute()
                        .bottom_2()
                        .right_3()
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .bg(rgba(0x0000_0080))
                        .text_color(white())
                        .text_xs()
                        .child(status),
                )
            });
        // The shared grid applies the configured padding once around the whole split.
        div()
            .when(self.shared_grid.is_none(), |root| {
                crate::config::pad(root, self.look.padding)
            })
            .id(SharedString::from(format!("core-terminal-{}", self.id)))
            .key_context("CoreTerminal")
            .track_focus(&self.focus)
            // A listener hears the pane as the window's own terminal is named.
            // Its visible rows are the value a copy and its cursor read, so a
            // watcher of a terminal it cannot write stays read-only.
            .role(Role::Terminal)
            .aria_label(fl!("window-input-terminal"))
            .when_some(transcript, |root, transcript| {
                let scale = window.scale_factor();
                root.a11y_synthetic_children(move |builder| transcript.expose(builder, scale))
            })
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .size_full()
            .bg(self.look.background)
            .when_some(pane, |root, pane| {
                // A split's cells never run into its gutter, whatever the
                // configured padding.
                let padding = self.look.padding;
                root.pl(px(padding.x.start().max(PANE_PADDING.0)))
                    .pr(px(padding.x.end().max(PANE_PADDING.0)))
                    .pt(px(padding.y.start().max(PANE_PADDING.1)))
                    .pb(px(padding.y.end().max(PANE_PADDING.1)))
                    .overflow_hidden()
                    .rounded_t(px(pane.corners.0))
                    .rounded_b(px(pane.corners.1))
            })
            .on_key_down(cx.listener(Self::key_down))
            .on_key_up(cx.listener(Self::key_up))
            .on_action(cx.listener(|this, _: &crate::actions::Paste, _, cx| {
                this.paste_clipboard(cx);
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::mouse_down))
            .on_mouse_down(MouseButton::Middle, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_mouse_up(MouseButton::Right, cx.listener(Self::mouse_up))
            .on_mouse_up(MouseButton::Middle, cx.listener(Self::mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_scroll(cx.listener(Self::scroll_wheel))
            .child(body)
    }
}

impl EntityInputHandler for CoreTerminalView {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let text: Vec<u16> = self.marked.encode_utf16().collect();
        let range = range.start.min(text.len())..range.end.min(text.len());
        *adjusted = Some(range.clone());
        Some(String::from_utf16_lossy(&text[range]))
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let end = self.marked.encode_utf16().count();
        Some(UTF16Selection {
            range: end..end,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        (!self.marked.is_empty()).then(|| 0..self.marked.encode_utf16().count())
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.marked.clear();
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.marked.clear();
        if !text.is_empty() {
            self.send(ClientPaneInputEvent::TextCommit(text.into()));
        }
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.marked = text.into();
        cx.notify();
    }

    /// The cursor's cell, so the IME's candidate window opens beside it.
    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let bounds = self.bounds?;
        let cursor = self.screen.frame.as_ref()?.cursor.as_ref()?;
        let look = self
            .look
            .clone()
            .with_graphics(self.screen.graphics.as_deref());
        let (origin, scale) = self.cell_layout(bounds);
        let metrics = CellMetrics::new(look.cell_width * scale, look.cell_height * scale);
        Some(Bounds::new(
            origin + metrics.origin(cursor.x, cursor.y),
            metrics.cell(),
        ))
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

#[cfg(test)]
mod tests;
