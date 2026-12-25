// ABOUTME: Lay out shared terminals on Spaceport's cell grid within the server's pane rectangles.
// ABOUTME: Match both native IDs and the layout revision before drawing any cells.
use super::{Drawn, Health, Key, Monitor};
use crate::core_terminals::PanePaint;
use crate::{SpaceportWindow, i18n::fl};
use gpui::{prelude::*, *};
use spaceport_backend::FrameData;
use std::{collections::HashMap, sync::Arc};

#[derive(Default)]
pub(super) struct Samples {
    pub(super) blank: std::collections::HashSet<Key>,
    /// Each pane's newest frame and the layout revision it was sampled at, so
    /// a frame taken for an older layout is never drawn over a newer one.
    pub(super) frames: HashMap<Key, (u64, Arc<FrameData>)>,
    pub(super) health: Option<Health>,
    /// The panes the export could not answer for, and the revision it tried.
    pub(super) unavailable: HashMap<Key, u64>,
}

/// One export request: the panes to sample, grouped by the layout revision each
/// is drawn at. Two windows on one device may show two workspaces, whose
/// sessions carry their own revisions, so one batch may span revisions.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Target(Vec<(u64, Vec<Key>)>);

impl Target {
    fn group(&mut self, revision: u64) -> &mut Vec<Key> {
        let index = match self.0.iter().position(|(at, _)| *at == revision) {
            Some(index) => index,
            None => {
                self.0.push((revision, Vec::new()));
                self.0.len() - 1
            }
        };
        &mut self.0[index].1
    }

    /// Only the screens worker and the tests read a request apart; Windows
    /// compiles the type with previews only.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) fn groups(&self) -> impl Iterator<Item = &(u64, Vec<Key>)> {
        self.0.iter()
    }

    /// A request for the panes drawn at one layout revision.
    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
    pub(super) fn of(revision: u64, keys: impl IntoIterator<Item = Key>) -> Self {
        Self(vec![(revision, keys.into_iter().collect())])
    }

    /// The panes this request asks for at `revision`.
    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
    pub(super) fn keys(&self, revision: u64) -> Vec<Key> {
        self.0
            .iter()
            .find(|(at, _)| *at == revision)
            .map(|(_, keys)| keys.clone())
            .unwrap_or_default()
    }
}

impl Monitor {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) fn preview_target(&self, cx: &App) -> Option<Target> {
        // The control channel is already connected. Fetch the pane the window
        // holds the keyboard in first, without waiting for every sibling or
        // opening another SSH pair.
        if self.session.health() == Health::Live
            && let Some(view) = self.input_view()
            && view
                .read(cx)
                .live_screen()
                .is_some_and(|screen| screen.frame.is_none())
        {
            let drawn = self.drawn(self.surface_holder()?)?;
            let mut target = Target::default();
            if self.screen(drawn.key, drawn.space.revision).is_none()
                && !self.unavailable(drawn.key, drawn.space.revision)
            {
                target.group(drawn.space.revision).push(drawn.key.clone());
            }
            return (!target.0.is_empty()).then_some(target);
        }
        self.screen_target()
    }

    /// The screen exporter's state, when the window samples screens at all.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn screens_health(&self) -> Option<Health> {
        self.screens.health
    }

    pub(crate) fn pane_status(&self, _window: WindowId, _cx: &App) -> String {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if let Some(status) = self.input_status(_window, _cx) {
            return status;
        }
        format!("{} · {}", fl!("sidebar-rex-title"), self.status())
    }
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(super) fn screen_target(&self) -> Option<Target> {
        // No window draws this device, so no frame is worth exporting for it.
        if self.session.health() != Health::Live || !self.drawn_by_any() {
            return None;
        }
        let mut target = Target::default();
        for drawn in self.drawn_windows() {
            let keys = target.group(drawn.space.revision);
            for pane in &drawn.tab.panes {
                // Reuse streams in the split. A passive CLI selection still
                // needs an independent export for the selected pane.
                #[cfg(any(target_os = "macos", target_os = "linux"))]
                if self.input.owner(&pane.key).is_some() || self.sibling_view(&pane.key).is_some() {
                    continue;
                }
                if pane.supported {
                    keys.push(pane.key.clone());
                }
            }
        }
        target.0.retain(|(_, keys)| !keys.is_empty());
        (!target.0.is_empty()).then_some(target)
    }
    pub(super) fn unavailable(&self, key: &Key, revision: u64) -> bool {
        self.screens.unavailable.get(key) == Some(&revision)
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
        let (at, frame) = self.screens.frames.get(key)?;
        (*at == revision).then_some(frame)
    }
}

impl SpaceportWindow {
    pub(crate) fn rex_body(&self, cx: &Context<Self>) -> AnyElement {
        let monitor = Monitor::current(cx);
        let body = div()
            .id("rex-terminal")
            .track_focus(&self.focus)
            .role(Role::Terminal)
            .aria_label(monitor.pane_status(self.window_id, cx))
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(self.core_look().background);
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if monitor.stale_device().is_some() {
            return body.child(self.rex_recovery(cx)).into_any_element();
        }
        let Some(drawn) = monitor.drawn(self.window_id) else {
            // A workspace its only tab moved out of is still listed by Rex:
            // the state says what became of the tab rather than that the
            // device has no terminals at all.
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            if let Some(emptied) = monitor.emptied_space(self.window_id) {
                return self.rex_emptied(body, emptied);
            }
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
        let tab = drawn.tab;
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        let space = drawn.space;
        let look = self.core_look();
        let mut grid = div().relative().size_full().overflow_hidden();
        for (index, pane) in tab.panes.iter().enumerate() {
            let key = pane.key.clone();
            let target = monitor.device.clone();
            let selected = drawn.key == &key;

            let preview = || (false, self.rex_preview(monitor, drawn, pane, cx));
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            let (interactive, content) = match monitor.input.view(&key, self.window_id) {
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

    /// The body of a workspace its only tab moved out of: Rex still lists it,
    /// so the state says what became of the tab.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn rex_emptied(&self, body: Stateful<Div>, note: String) -> AnyElement {
        body.flex()
            .justify_center()
            .items_center()
            .child(
                div()
                    .debug_selector(|| "rex-emptied".into())
                    .max_w(px(420.))
                    .text_center()
                    .text_color(rgb(self.theme.muted))
                    .child(note),
            )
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
        drawn: Drawn<'_>,
        pane: &super::spaces::Pane,
        _cx: &App,
    ) -> AnyElement {
        // Each slot draws its own pane, not the window's selected one: a split
        // calls this once per pane with the same `drawn`.
        let (key, space, tab) = (&pane.key, drawn.space, drawn.tab);
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if let Some(view) = monitor.input.watched(key, self.window_id)
            && let Some(screen) = view.read(_cx).live_screen()
            && let Some(frame) = &screen.frame
        {
            // The pane another window types into: this window paints the same
            // cells to read. It fits nothing, so the shape here never rewrites
            // the shared grid the keys go to.
            return self.rex_cells(
                None,
                PanePaint {
                    frame: frame.clone(),
                    graphics: screen.graphics.clone(),
                    scroll: screen.scroll,
                    show_cursor: false,
                },
            );
        }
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
