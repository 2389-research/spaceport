// ABOUTME: Paint whole sampled screens in the server's pane rectangles without claiming size.
// ABOUTME: Match both native IDs and the layout revision before drawing any cells.
use super::{Health, Key, Monitor};
use crate::{SpaceportWindow, i18n::fl};
use gpui::{prelude::*, *};
use spaceport_backend::FrameData;
use std::{collections::HashMap, sync::Arc};

#[derive(Default)]
pub(super) struct Samples {
    pub(super) blank: std::collections::HashSet<Key>,
    pub(super) frames: HashMap<Key, Arc<FrameData>>,
    pub(super) health: Option<Health>,
    pub(super) revision: u64,
    pub(super) unavailable: std::collections::HashSet<Key>,
}

impl Monitor {
    pub(crate) fn pane_status(&self, _cx: &App) -> String {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if let Some(status) = self.input_status(_cx) {
            return status;
        }
        format!("{} · {}", fl!("sidebar-rex-title"), self.status())
    }
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(super) fn screen_target(&self) -> Option<(u64, Vec<Key>)> {
        if self.health != Health::Live {
            return None;
        }
        let space = self.space()?;
        let tab = space.tab()?;
        let keys: Vec<_> = tab
            .panes
            .iter()
            .filter(|p| {
                // Reuse streams in the split. A passive CLI selection still
                // needs an independent export for the selected pane.
                #[cfg(any(target_os = "macos", target_os = "linux"))]
                if self.input.view(&p.key).is_some() || self.sibling_view(&p.key).is_some() {
                    return false;
                }
                p.supported
            })
            .map(|p| p.key.clone())
            .collect();
        (!keys.is_empty()).then_some((space.revision, keys))
    }
    pub(super) fn unavailable(&self, key: &Key, revision: u64) -> bool {
        self.screens.revision == revision && self.screens.unavailable.contains(key)
    }
    pub(crate) fn status(&self) -> String {
        let state = if self.health == Health::Live {
            self.screens.health.unwrap_or(self.health)
        } else {
            self.health
        };
        match state {
            Health::Live => fl!("sidebar-rex-live"),
            Health::Connecting => fl!("sidebar-rex-connecting"),
            Health::Stale => fl!("sidebar-rex-stale"),
            Health::Denied => fl!("sidebar-rex-denied"),
            Health::Error => fl!("sidebar-rex-failed"),
        }
    }
    pub(crate) fn screen(&self, key: &Key, revision: u64) -> Option<&Arc<FrameData>> {
        (self.screens.revision == revision)
            .then(|| self.screens.frames.get(key))
            .flatten()
    }
}

impl SpaceportWindow {
    pub(crate) fn rex_body(&self, cx: &Context<Self>) -> AnyElement {
        let monitor = cx.global::<Monitor>();
        let mut body = div()
            .id("rex-terminal")
            .track_focus(&self.focus)
            .role(Role::Terminal)
            .aria_label(monitor.pane_status(cx))
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(self.core_look().background);
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if monitor.stale_device().is_some() {
            return body.child(self.rex_recovery(cx)).into_any_element();
        }
        let Some((space, tab)) = monitor.space().and_then(|s| Some((s, s.tab()?))) else {
            let message = if monitor.health == Health::Live {
                fl!("sidebar-rex-empty")
            } else {
                monitor.status()
            };
            return body
                .flex()
                .justify_center()
                .items_center()
                .child(message)
                .into_any_element();
        };
        for (index, pane) in tab.panes.iter().enumerate() {
            let key = pane.key.clone();
            let selected = tab.key() == &key;
            let [x, y, w, h] = pane.rect;

            #[cfg(any(target_os = "macos", target_os = "linux"))]
            let active = monitor
                .input
                .view(&key)
                .cloned()
                .map(IntoElement::into_any_element);
            #[cfg(not(any(target_os = "macos", target_os = "linux")))]
            let active: Option<AnyElement> = None;
            let interactive = active.is_some();
            let content = active.unwrap_or_else(|| self.rex_preview(monitor, space, tab, pane, cx));
            body = body.child(
                div()
                    .id(SharedString::from(format!("rex-pane-{}", key.1)))
                    .debug_selector(move || format!("rex-pane-{index}"))
                    .absolute()
                    .left(relative(x))
                    .top(relative(y))
                    .w(relative(w))
                    .h(relative(h))
                    .bg(self.core_look().background)
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(tab.panes.len() > 1, |d| {
                        d.border_1().border_color(rgb(if selected {
                            self.theme.primary()
                        } else {
                            self.theme.active
                        }))
                    })
                    .when(!interactive, |d| {
                        d.on_click(cx.listener(move |this, _, window, cx| {
                            this.select_rex_pane(&key, window, cx);
                        }))
                    })
                    .child(content),
            );
        }
        body.into_any_element()
    }

    fn rex_preview(
        &self,
        monitor: &Monitor,
        space: &super::Space,
        tab: &super::spaces::Tab,
        pane: &super::spaces::Pane,
        _cx: &App,
    ) -> AnyElement {
        let key = &pane.key;
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if let Some(screen) = monitor
            .sibling_view(key)
            .and_then(|view| view.read(_cx).live_screen())
            && let Some(frame) = &screen.frame
        {
            return self.rex_cells(frame.clone(), screen.graphics.clone());
        }
        let reason = if let Some(frame) = monitor.screen(key, space.revision) {
            if monitor.device.is_none() || !monitor.screens.blank.contains(key) {
                return self.rex_cells(frame.clone(), None);
            }
            fl!("sidebar-rex-activate")
        } else if tab.id.is_none() {
            fl!("sidebar-rex-detached")
        } else if monitor.unavailable(key, space.revision) {
            fl!("sidebar-rex-limit")
        } else if !pane.supported {
            fl!("sidebar-rex-unsupported")
        } else if monitor.health != Health::Live {
            monitor.status()
        } else {
            match monitor.screens.health {
                None => fl!("sidebar-rex-title"),
                Some(Health::Live) => fl!("sidebar-rex-connecting"),
                Some(Health::Error) if monitor.device.is_some() => fl!("sidebar-rex-no-preview"),
                Some(_) => monitor.status(),
            }
        };
        div()
            .text_color(rgb(self.theme.muted))
            .child(reason)
            .into_any_element()
    }

    fn rex_cells(
        &self,
        frame: Arc<FrameData>,
        graphics: Option<Arc<crate::core_terminals::Graphics>>,
    ) -> AnyElement {
        let look = self.core_look().with_graphics(graphics.as_deref());
        let theme = self.terminal_theme().clone();
        let size = self.config.terminal.size;
        let painter = self.painter.clone();
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                let scale = look.grid_scale(&frame, bounds);
                if !scale.is_finite() || scale <= 0. {
                    return;
                }
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    let mut painter = painter.borrow_mut();
                    painter.set_appearance(size * scale, look.cell_height * scale, theme);
                    painter.paint_frame(
                        &frame,
                        bounds.origin,
                        Some(bounds.size),
                        look.ground,
                        look.cell_width * scale,
                        &look.font,
                        &[],
                        &[],
                        None,
                        graphics.as_deref().map(|g| g.placed()),
                        window,
                        cx,
                    );
                });
            },
        )
        .size_full()
        .into_any_element()
    }
}
