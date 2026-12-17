//! The pointer over a herdr-core pane. A program that reads the mouse gets
//! its presses, drags, and wheel; otherwise a press selects text, a double
//! click a word and a triple click a line, and the wheel scrolls history.
//! Shift selects even over a program that reads the mouse, as terminals do.

use super::{Command, CoreTerminalView};
use crate::{
    core_terminals::selection::{Cell, Selection},
    terminal::{PLATFORM_NOTCH_LINES, wheel_rows},
    terminal_painter::{Highlight, Tint},
};
use gpui::{prelude::*, *};
use spaceport_backend::{
    ClientMouseButton, ClientMouseKind, ClientMousePosition, ClientPaneInputEvent,
};
use std::num::NonZeroU16;

/// Where a press is going: to the program, or into a selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Press {
    Reported(ClientMouseButton),
    Scrolling(Pixels),
    Selecting,
}

fn button(button: MouseButton) -> Option<ClientMouseButton> {
    match button {
        MouseButton::Left => Some(ClientMouseButton::Left),
        MouseButton::Right => Some(ClientMouseButton::Right),
        MouseButton::Middle => Some(ClientMouseButton::Middle),
        _ => None,
    }
}

fn modifier_bits(modifiers: Modifiers) -> u8 {
    u8::from(modifiers.shift)
        | (u8::from(modifiers.control) << 1)
        | (u8::from(modifiers.alt) << 2)
        | (u8::from(modifiers.platform) << 3)
}

impl CoreTerminalView {
    fn scrollbar(&self) -> Option<crate::terminal::Scrollbar> {
        self.look.grid(self.bounds?, self.screen.scroll).1
    }

    fn drag_scrollbar(&self, bar: crate::terminal::Scrollbar, top: Pixels) {
        self.link
            .send(Command::ScrollTo(bar.offset_at(f32::from(top))));
    }

    /// The cell and remote mouse position under `position`, held inside the screen.
    pub(super) fn hit(&self, position: Point<Pixels>) -> Option<(Cell, ClientMousePosition)> {
        let bounds = self.bounds?;
        let frame = self.screen.frame.as_ref()?;
        if frame.width == 0 || frame.height == 0 {
            return None;
        }
        let look = self
            .look
            .clone()
            .with_graphics(self.screen.graphics.as_deref());
        let (origin, scale) = self.cell_layout(bounds);
        let x = f32::from(position.x - origin.x) / (look.cell_width * scale).max(f32::EPSILON);
        let y =
            f32::from(position.y - origin.y) / (self.look.cell_height * scale).max(f32::EPSILON);
        // Clamped to the screen first, so the casts cannot truncate.
        let column = x.clamp(0., f32::from(frame.width - 1)) as u16;
        let row = y.clamp(0., f32::from(frame.height - 1)) as u16;
        let remote = if let Some(graphics) = &self.screen.graphics {
            // Ignore the empty margin. Finish an existing drag at the image edge.
            if self.press.is_none()
                && (!(0.0..f32::from(frame.width)).contains(&x)
                    || !(0.0..f32::from(frame.height)).contains(&y))
            {
                return None;
            }
            let (width, height) = graphics.dimensions();
            let pixel = |cell: f32, count: u16, length: u32| {
                ((cell * length as f32 / f32::from(count)) as u32).min(length.saturating_sub(1))
            };
            ClientMousePosition::Pixels {
                x: pixel(x, frame.width, width),
                y: pixel(y, frame.height, height),
                column,
                row,
            }
        } else {
            ClientMousePosition::Cell { column, row }
        };
        Some((Cell { row, column }, remote))
    }

    fn report(
        &mut self,
        kind: ClientMouseKind,
        position: ClientMousePosition,
        modifiers: Modifiers,
        lines: u16,
    ) {
        self.send(ClientPaneInputEvent::Mouse {
            kind,
            position,
            geometry: None,
            modifiers: modifier_bits(modifiers),
            lines,
        });
    }

    pub(super) fn mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus, cx);
        if let Some(bar) = self.scrollbar()
            && bar.track.contains(&event.position)
        {
            if event.button == MouseButton::Left && self.press.is_none() {
                let grab = px(bar.grab(event.position));
                self.press = Some(Press::Scrolling(grab));
                self.drag_scrollbar(bar, event.position.y - grab);
            }
            return;
        }
        let Some((cell, remote)) = self.hit(event.position) else {
            return;
        };
        if self.reads_mouse() && !event.modifiers.shift {
            if let Some(pressed) = button(event.button) {
                self.press = Some(Press::Reported(pressed));
                self.report(ClientMouseKind::Down(pressed), remote, event.modifiers, 1);
            }
            return;
        }
        if event.button != MouseButton::Left {
            return;
        }
        let Some(frame) = self.screen.frame.as_deref() else {
            return;
        };
        self.selection = Some(match event.click_count {
            2 => Selection::word(frame, cell),
            count if count >= 3 => Selection::line(frame, cell),
            _ => Selection::at(cell),
        });
        self.press = Some(Press::Selecting);
        cx.notify();
    }

    pub(super) fn mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((cell, remote)) = self.hit(event.position) else {
            return;
        };
        match self.press {
            Some(Press::Scrolling(grab)) => {
                if event.pressed_button == Some(MouseButton::Left)
                    && let Some(bar) = self.scrollbar()
                {
                    self.drag_scrollbar(bar, event.position.y - grab);
                }
            }
            Some(Press::Reported(pressed)) if event.pressed_button.is_some() => {
                self.report(ClientMouseKind::Drag(pressed), remote, event.modifiers, 1);
            }
            Some(Press::Selecting) if event.pressed_button == Some(MouseButton::Left) => {
                if let Some(selection) = &mut self.selection {
                    selection.extend(cell);
                    cx.notify();
                }
            }
            // Movement with no button held, for a program that asks for
            // every motion (mode 1003); the encoder drops it otherwise.
            None if event.pressed_button.is_none()
                && self.reads_mouse()
                && !self
                    .scrollbar()
                    .is_some_and(|bar| bar.track.contains(&event.position))
                && !event.modifiers.shift
                && self.hovered != Some(remote) =>
            {
                self.hovered = Some(remote);
                self.report(ClientMouseKind::Moved, remote, event.modifiers, 1);
            }
            _ => {}
        }
    }

    pub(super) fn mouse_up(&mut self, event: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        if let Some(Press::Scrolling(grab)) = self.press
            && let Some(bar) = self.scrollbar()
        {
            self.drag_scrollbar(bar, event.position.y - grab);
        }
        if let Some(Press::Reported(pressed)) = self.press
            && let Some((_, remote)) = self.hit(event.position)
        {
            self.report(ClientMouseKind::Up(pressed), remote, event.modifiers, 1);
        }
        self.press = None;
    }

    /// Whole rows of wheel motion, the remainder kept for the next event,
    /// as one event carrying the count: the terminal scrolls history by it,
    /// or repeats it as reports for a program reading the wheel.
    pub(super) fn scroll_wheel(
        &mut self,
        event: &ScrollEvent,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
        let Some((_, remote)) = self.hit(event.position) else {
            return;
        };
        let notch = NonZeroU16::new(PLATFORM_NOTCH_LINES).unwrap_or(NonZeroU16::MIN);
        self.wheel_rest += wheel_rows(
            event,
            (self.look.cell_height * self.bounds.map_or(1., |bounds| self.cell_layout(bounds).1))
                .max(1.),
            notch,
        );
        let steps = self.wheel_rest.trunc();
        self.wheel_rest -= steps;
        if steps == 0. {
            return;
        }
        if self.in_history()
            || self
                .scrollbar()
                .is_some_and(|bar| bar.track.contains(&event.position))
        {
            self.link.send(Command::ScrollBy(steps as i32));
            return;
        }
        let kind = if steps > 0. {
            ClientMouseKind::ScrollUp
        } else {
            ClientMouseKind::ScrollDown
        };
        // Clamped to a u16 first, so the cast cannot truncate.
        let lines = steps.abs().min(f32::from(u16::MAX)) as u16;
        self.report(kind, remote, event.modifiers, lines);
    }

    /// Copies the selection; false when nothing is selected.
    pub(super) fn copy_selection(&self, cx: &mut App) -> bool {
        let Some(frame) = self.screen.frame.as_deref() else {
            return false;
        };
        let Some(text) = self
            .selection
            .filter(|selection| !selection.is_empty())
            .map(|selection| selection.text(frame))
        else {
            return false;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        true
    }

    /// The selection as the painter tints it.
    pub(super) fn highlights(&self) -> Vec<Highlight> {
        let width = self.screen.frame.as_ref().map_or(0, |frame| frame.width);
        self.selection
            .map(|selection| {
                selection
                    .rows(width)
                    .into_iter()
                    .map(|(row, columns)| Highlight {
                        row,
                        columns,
                        tint: Tint::Selection,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}
