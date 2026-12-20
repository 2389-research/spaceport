// ABOUTME: Lay out shared terminals on Spaceport's cell grid within the server's pane rectangles.
// ABOUTME: Match both native IDs and the layout revision before drawing any cells.
use super::{Health, Key, Monitor};
use crate::core_terminals::PanePaint;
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
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) fn preview_target(&self, cx: &App) -> Option<(u64, Vec<Key>)> {
        // The control channel is already connected. Fetch the selected pane
        // first without waiting for every sibling or opening another SSH pair.
        if self.session.health() == Health::Live
            && let Some(view) = self.input_view()
            && view
                .read(cx)
                .live_screen()
                .is_some_and(|screen| screen.frame.is_none())
        {
            let space = self.space()?;
            let key = space.key()?;
            if self.screen(key, space.revision).is_none() && !self.unavailable(key, space.revision)
            {
                return Some((space.revision, vec![key.clone()]));
            }
            return None;
        }
        self.screen_target()
    }

    /// The screen exporter's state, when the window samples screens at all.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn screens_health(&self) -> Option<Health> {
        self.screens.health
    }

    pub(crate) fn pane_status(&self, _cx: &App) -> String {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if let Some(status) = self.input_status(_cx) {
            return status;
        }
        format!("{} · {}", fl!("sidebar-rex-title"), self.status())
    }
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(super) fn screen_target(&self) -> Option<(u64, Vec<Key>)> {
        // No window draws this device, so no frame is worth exporting for it.
        if self.session.health() != Health::Live || self.surface.is_none() {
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
        // With no destination there is no connection state to name, only the
        // choice the window is waiting for.
        if self.choosing_a_destination() {
            return fl!("sidebar-rex-choose");
        }
        let state = if self.session.health() == Health::Live {
            self.screens.health.unwrap_or(self.session.health())
        } else {
            self.session.health()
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
        let monitor = Monitor::current(cx);
        let body = div()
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
            let message = if monitor.session.health() == Health::Live {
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
        let look = self.core_look();
        let mut grid = div().relative().size_full().overflow_hidden();
        for (index, pane) in tab.panes.iter().enumerate() {
            let key = pane.key.clone();
            let target = monitor.device.clone();
            let selected = tab.key() == &key;

            let preview = || (false, self.rex_preview(monitor, space, tab, pane, cx));
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            let (interactive, content) = match monitor.input.view(&key) {
                Some(view)
                    if view
                        .read(cx)
                        .live_screen()
                        .is_some_and(|s| s.frame.is_none()) =>
                {
                    let sample = monitor
                        .screen(&key, space.revision)
                        .filter(|_| !monitor.screens.blank.contains(&key));
                    (true, self.rex_opening(view, sample))
                }
                Some(view) => (true, view.clone().into_any_element()),
                None => preview(),
            };
            #[cfg(not(any(target_os = "macos", target_os = "linux")))]
            let (interactive, content) = preview();
            let border = (tab.panes.len() > 1).then(|| {
                crate::herdr_settings::Settings::pane_border(
                    self.settings.shared.as_ref(),
                    self.theme_light,
                    selected,
                )
            });
            grid = grid.child(pane_frame(
                pane.rect,
                look.cell_width,
                look.cell_height,
                border,
                div()
                    .id(SharedString::from(format!("rex-pane-{target:?}-{key:?}")))
                    .debug_selector(move || format!("rex-pane-{index}"))
                    .bg(self.core_look().background)
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(!interactive, |d| {
                        d.on_click(cx.listener(move |this, _, window, cx| {
                            this.select_rex_device_pane(target.as_deref(), &key, window, cx);
                        }))
                    })
                    .child(content),
            ));
        }
        crate::config::pad(body, look.padding)
            .child(grid)
            .into_any_element()
    }

    // Keep the input handler mounted. The sample is paint only and never
    // satisfies the live-frame check for keyboard or mouse input.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn rex_opening(
        &self,
        view: &Entity<crate::core_terminals::CoreTerminalView>,
        sample: Option<&Arc<FrameData>>,
    ) -> AnyElement {
        let overlay = div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .when_some(sample, |d, frame| {
                d.child(self.rex_cells(
                    None,
                    PanePaint {
                        frame: frame.clone(),
                        graphics: None,
                        scroll: None,
                        show_cursor: false,
                    },
                ))
            })
            .child(
                div()
                    .absolute()
                    .bg(self.core_look().background)
                    .text_color(rgb(self.theme.muted))
                    .child(fl!("sidebar-rex-connecting")),
            );
        div()
            .relative()
            .size_full()
            .child(view.clone())
            .child(overlay)
            .into_any_element()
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
        if let Some(view) = monitor.sibling_view(key)
            && let Some(screen) = view.read(_cx).live_screen()
            && let Some(frame) = &screen.frame
        {
            let sibling = monitor.input_view().map(|_| view.clone());
            return self.rex_cells(
                sibling,
                PanePaint {
                    frame: frame.clone(),
                    graphics: screen.graphics.clone(),
                    scroll: screen.scroll,
                    show_cursor: false,
                },
            );
        }
        let reason = if monitor.screens.health == Some(Health::Stale) {
            // The stream stopped answering: the last complete frame is not
            // live cells any more, so show the stale state instead of
            // painting it as if it were.
            fl!("sidebar-rex-stale")
        } else if let Some(frame) = monitor.screen(key, space.revision) {
            if monitor.device.is_none() || !monitor.screens.blank.contains(key) {
                return self.rex_cells(
                    None,
                    PanePaint {
                        frame: frame.clone(),
                        graphics: None,
                        scroll: None,
                        show_cursor: false,
                    },
                );
            }
            fl!("sidebar-rex-activate")
        } else if tab.id.is_none() {
            fl!("sidebar-rex-detached")
        } else if monitor.unavailable(key, space.revision) {
            fl!("sidebar-rex-limit")
        } else if !pane.supported {
            fl!("sidebar-rex-unsupported")
        } else if monitor.session.health() != Health::Live {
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
            .debug_selector(|| "rex-pane-reason".into())
            .text_color(rgb(self.theme.muted))
            .child(reason)
            .into_any_element()
    }

    fn rex_cells(
        &self,
        sibling: Option<Entity<crate::core_terminals::CoreTerminalView>>,
        pane: PanePaint,
    ) -> AnyElement {
        let look = self.core_look().with_graphics(pane.graphics.as_deref());
        let shared = Some((self.config.terminal.size, self.terminal_theme().clone()));
        let painter = self.painter.clone();
        let fitting = look.clone();
        canvas(
            move |bounds, _, cx| {
                if let Some(view) = sibling {
                    view.update(cx, |view, _| view.fit_sibling(bounds, fitting));
                }
            },
            move |bounds, _, window, cx| {
                look.paint_terminal(
                    &mut painter.borrow_mut(),
                    &pane,
                    bounds,
                    shared,
                    &[],
                    window,
                    cx,
                );
            },
        )
        .size_full()
        .into_any_element()
    }
}

// Herdr draws the outline through the middle of a cell and starts text
// one whole cell in. Snap both sides of a split to the same grid line.
fn pane_frame(
    [x, y, w, h]: [f32; 4],
    width: f32,
    height: f32,
    border: Option<u32>,
    pane: Stateful<Div>,
) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let grid = crate::terminal::viewport(
                f32::from(bounds.size.width),
                f32::from(bounds.size.height),
                width,
                height,
            );
            let metrics = crate::terminal::CellMetrics::new(width, height);
            let at = |x: f32, y: f32| {
                bounds.origin
                    + metrics.origin(
                        (x.clamp(0., 1.) * f32::from(grid.cols)).round() as u16,
                        (y.clamp(0., 1.) * f32::from(grid.rows)).round() as u16,
                    )
            };
            let start = at(x, y);
            let end = at(x + w, y + h);
            let mut rect = Bounds::from_corners(start, end);
            let mut pane = pane
                .size_full()
                .when_some(border, |pane, color| {
                    let dx = px((width * 0.5 - 1.).max(0.)).min(rect.size.width / 4.);
                    let dy = px((height * 0.5 - 1.).max(0.)).min(rect.size.height / 4.);
                    rect.origin += point(dx, dy);
                    rect.size.width -= dx * 2.;
                    rect.size.height -= dy * 2.;
                    pane.border_1()
                        .border_color(rgb(color))
                        .px(dx + px(1.))
                        .py(dy + px(1.))
                })
                .into_any_element();
            pane.prepaint_as_root(
                rect.origin,
                rect.size.map(AvailableSpace::Definite),
                window,
                cx,
            );
            pane
        },
        |_, mut pane, window, cx| pane.paint(window, cx),
    )
    .absolute()
    .inset_0()
}
