// ABOUTME: Place connected Core machines and saved Rex actions before the Add Device footer.
// ABOUTME: Keep Enter bound to the same host and action across catalog updates.
use crate::SpaceportWindow;
use gpui::{prelude::*, *};
use spaceport_menu::picker::stepped;
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, PartialEq, Eq)]
pub(super) enum Action {
    Machine(String),
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    Rex(String, super::add_device::rex::Action),
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    RexManage(String),
    /// Opens one saved preset's resolved preview beneath the list.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    RexPreset(String),
    /// Launches the open preset's one workspace. Only a preview this client
    /// can create offers it, so the keys never stop on a refused launch.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    RexPresetLaunch(String),
}

type Row = (Action, Bounds<Pixels>);

#[derive(Default)]
pub(in crate::menu) struct Keys {
    rows: Rc<RefCell<Vec<Row>>>,
    selected: Option<Action>,
}

impl Keys {
    pub(super) fn begin_frame(&self) {
        self.rows.borrow_mut().clear();
    }

    pub(super) fn active(&self) -> bool {
        self.selected.is_some()
    }

    pub(super) fn action(&self) -> Option<Action> {
        let selected = self.selected.as_ref()?;
        self.rows
            .borrow()
            .iter()
            .any(|(a, _)| a == selected)
            .then(|| selected.clone())
    }

    // Ordinary rows use the Herdr picker ordinal. The catalog sits immediately
    // before its footer and uses stable IDs because machines can move or go away.
    pub(super) fn step(
        &mut self,
        ordinal: Option<usize>,
        count: usize,
        footer: bool,
        up: bool,
        scroll: &ScrollHandle,
    ) -> Option<usize> {
        let rows = self.rows.borrow();
        let start = count - usize::from(footer);
        let current = ordinal
            .map(|i| if i >= start { i + rows.len() } else { i })
            .or_else(|| {
                rows.iter()
                    .position(|(a, _)| Some(a) == self.selected.as_ref())
                    .map(|i| start + i)
            });
        self.selected = None;
        let next = stepped(current, count + rows.len(), up)?;
        if next < start {
            return Some(next);
        }
        if let Some((action, row)) = rows.get(next - start) {
            self.selected = Some(action.clone());
            reveal(scroll, *row);
            None
        } else {
            Some(next - rows.len())
        }
    }
}

pub(super) fn reveal(scroll: &ScrollHandle, row: Bounds<Pixels>) {
    let view = scroll.bounds();
    let mut offset = scroll.offset();
    if row.top() < view.top() {
        offset.y += view.top() - row.top();
    } else if row.bottom() > view.bottom() {
        offset.y -= row.bottom() - view.bottom();
    }
    scroll.set_offset(offset);
}

impl SpaceportWindow {
    pub(super) fn catalog_row(
        &self,
        row: Stateful<Div>,
        action: Action,
        cx: &Context<Self>,
    ) -> Div {
        let keys = &self.menu.catalog_keys;
        let selected = self.menu.selected.is_none() && keys.selected.as_ref() == Some(&action);
        let rows = keys.rows.clone();
        let index = rows.borrow().len();
        rows.borrow_mut().push((action.clone(), Bounds::default()));
        div()
            .flex_none()
            .on_children_prepainted(move |bounds, _, _| {
                if let Some((_, row)) = rows.borrow_mut().get_mut(index)
                    && let Some(bounds) = bounds.first()
                {
                    *row = *bounds;
                }
            })
            .child(
                row.cursor_pointer()
                    .when(selected, |row| row.bg(rgb(self.theme.active)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.activate_catalog(action.clone(), window, cx);
                    })),
            )
    }

    pub(super) fn activate_catalog(
        &mut self,
        action: Action,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            Action::Machine(id) => {
                crate::core_terminals::select_remote_machine(cx, &id);
                cx.notify();
            }
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            Action::Rex(target, action) => self.rex_device_action(&target, action, _window, cx),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            Action::RexManage(target) => self.open_rex_device(&target, _window, cx),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            Action::RexPreset(name) => self.open_rex_preset(&name, cx),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            Action::RexPresetLaunch(name) => self.launch_rex_preset_from_panel(&name, _window, cx),
        }
    }
}
