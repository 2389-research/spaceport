//! App-owned main-window geometry and targets. Disk work is serialized off the
//! UI thread; shutdown freezes the complete set before GPUI releases its
//! window entities.
//!
//! On macOS GPUI reports window bounds relative to the window's own screen and
//! every display at origin (0, 0), so a position is only meaningful together
//! with its display. Each window records its display's persistent UUID and is
//! reopened on that display, falling back to the primary one when it is gone.
//!
//! Each window also records the host or Core group it showed, so the next
//! launch opens it on that same one rather than on the launch target.
use crate::app::WindowLaunch;
use crate::{SpaceportWindow, browser::CoreGroupKey};
use gpui::{App, Bounds, Context, DisplayId, Global, Pixels, Window, WindowId, point, px, size};
use serde::{Deserialize, Serialize};
use spaceport_client::ConnectTarget;
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
};
use uuid::Uuid;

const MAX_WINDOWS: usize = 64;

/// What a main window showed: the legacy host it attached to, or the Core
/// group it opened. A launch reads it back to open the window there again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum WindowTarget {
    /// The default host of this machine, whichever session that names.
    Local,
    Session {
        name: String,
        development: bool,
    },
    /// The exact client socket the window attached to.
    Socket {
        path: PathBuf,
    },
    Ssh {
        host: String,
        session: String,
    },
    Wsl {
        distro: String,
        session: String,
    },
    /// A herdr-core group, by the four identifiers that name it.
    Core {
        hub: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
        document: String,
        group: Uuid,
    },
}

impl WindowTarget {
    /// The target a legacy window attached to `target` shows.
    fn of(target: &ConnectTarget) -> Self {
        match target {
            ConnectTarget::Local => Self::Local,
            ConnectTarget::Session { name, development } => Self::Session {
                name: name.clone(),
                development: *development,
            },
            ConnectTarget::Socket(path) => Self::Socket { path: path.clone() },
            ConnectTarget::Ssh { target, session } => Self::Ssh {
                host: target.clone(),
                session: session.clone(),
            },
            ConnectTarget::Wsl { distro, session } => Self::Wsl {
                distro: distro.clone(),
                session: session.clone(),
            },
        }
    }

    /// The Core group `key` names.
    fn core(key: &CoreGroupKey) -> Self {
        Self::Core {
            hub: key.hub_core_id().to_owned(),
            machine: key.machine_id().map(str::to_owned),
            document: key.document_name().to_owned(),
            group: key.group_id(),
        }
    }

    /// The launch that opens a window here, or `None` when the record names
    /// something this launch cannot open, such as a Core group without an ID.
    pub(crate) fn launch(&self) -> Option<WindowLaunch> {
        Some(match self {
            Self::Local => WindowLaunch::Legacy(ConnectTarget::Local),
            Self::Session { name, development } => WindowLaunch::Legacy(ConnectTarget::Session {
                name: name.clone(),
                development: *development,
            }),
            Self::Socket { path } => WindowLaunch::Legacy(ConnectTarget::Socket(path.clone())),
            Self::Ssh { host, session } => WindowLaunch::Legacy(ConnectTarget::Ssh {
                target: host.clone(),
                session: session.clone(),
            }),
            Self::Wsl { distro, session } => WindowLaunch::Legacy(ConnectTarget::Wsl {
                distro: distro.clone(),
                session: session.clone(),
            }),
            Self::Core {
                hub,
                machine,
                document,
                group,
            } => WindowLaunch::Core(CoreGroupKey::new(
                hub,
                machine.as_deref(),
                document,
                *group,
            )?),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Geometry {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    display: Option<Uuid>,
    /// The host or Core group the window showed; older files have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    target: Option<WindowTarget>,
}

impl Geometry {
    fn valid(&self) -> bool {
        [self.x, self.y, self.width, self.height]
            .into_iter()
            .all(f32::is_finite)
            && self.width > 0.
            && self.height > 0.
    }

    fn bounds(&self) -> Bounds<Pixels> {
        Bounds::new(
            point(px(self.x), px(self.y)),
            size(px(self.width), px(self.height)),
        )
    }

    fn from_window(window: &Window, cx: &App, target: Option<WindowTarget>) -> Self {
        // In fullscreen GPUI supplies the normal restore rectangle.
        Self {
            display: window.display(cx).and_then(|display| display.uuid().ok()),
            target,
            ..Self::from_bounds(window.window_bounds().get_bounds())
        }
    }

    fn from_bounds(bounds: Bounds<Pixels>) -> Self {
        Self {
            x: bounds.origin.x.into(),
            y: bounds.origin.y.into(),
            width: bounds.size.width.into(),
            height: bounds.size.height.into(),
            display: None,
            target: None,
        }
    }
}

/// Each open main window's id and the target it shows now, which the freeze
/// saves in place of the one its last bounds change recorded.
fn live_targets(cx: &App) -> Vec<(WindowId, Option<WindowTarget>)> {
    cx.windows()
        .iter()
        .filter_map(|handle| handle.downcast::<SpaceportWindow>())
        .filter_map(|handle| {
            let id = handle.window_id();
            handle
                .read_with(cx, |view, _| view.window_target())
                .ok()
                .map(|target| (id, target))
        })
        .collect()
}

/// Index of the saved display among the connected ones, if it is still present.
fn saved_display(saved: Option<Uuid>, connected: &[Option<Uuid>]) -> Option<usize> {
    let saved = saved?;
    connected.iter().position(|uuid| *uuid == Some(saved))
}

/// Keeps a window on `display`, whose bounds share the window's coordinate
/// space: display-relative on macOS, global on other platforms.
fn fit(mut geometry: Geometry, display: Option<Bounds<Pixels>>) -> Geometry {
    geometry.width = geometry.width.max(640.);
    geometry.height = geometry.height.max(400.);
    if let Some(display) = display {
        let display = Geometry::from_bounds(display);
        geometry.width = geometry.width.min(display.width.max(640.));
        geometry.height = geometry.height.min(display.height.max(400.));
        geometry.x = geometry.x.clamp(
            display.x,
            display.x + (display.width - geometry.width).max(0.),
        );
        geometry.y = geometry.y.clamp(
            display.y,
            display.y + (display.height - geometry.height).max(0.),
        );
    }
    geometry
}

fn read(path: &Path) -> crate::Result<Vec<Geometry>> {
    let Some(bytes) = spaceport_state_file::read(path, 64 * 1024).map_err(crate::Error::from)?
    else {
        return Ok(Vec::new());
    };
    let windows: Vec<Geometry> = serde_json::from_slice(&bytes)?;
    if windows.len() > MAX_WINDOWS || windows.iter().any(|geometry| !geometry.valid()) {
        return Err(crate::Error::InvalidWindowState);
    }
    Ok(windows)
}

#[cfg(test)]
fn write(path: &Path, windows: &[Geometry]) -> crate::Result<()> {
    spaceport_state_file::write(path, windows).map_err(crate::Error::from)
}

type Writer = spaceport_state_file::Writer<Vec<Geometry>>;

pub(crate) struct WindowState {
    restored: VecDeque<Geometry>,
    live: Vec<(WindowId, Geometry)>,
    writer: Option<Writer>,
    quitting: bool,
}

impl Global for WindowState {}

impl WindowState {
    /// Called before starting GPUI. Fixtures never call this or install the global.
    pub(crate) fn load() -> Self {
        let path = crate::preferences::state_dir().map(|dir| dir.join("window-state.json"));
        let restored = path
            .as_ref()
            .map_or_else(Vec::new, |path| match read(path) {
                Ok(windows) => windows,
                Err(error) => {
                    tracing::warn!(%error, "Cannot restore window state");
                    Vec::new()
                }
            });
        let writer = path.and_then(|path| match Writer::start("window-state", path) {
            Ok(writer) => Some(writer),
            Err(error) => {
                tracing::warn!(%error, "Cannot start window-state worker");
                None
            }
        });
        Self {
            restored: restored.into(),
            live: Vec::new(),
            writer,
            quitting: false,
        }
    }

    /// A state restored from `windows`, for a test that writes no files.
    #[cfg(test)]
    pub(crate) fn saved(windows: Vec<(Bounds<Pixels>, Option<WindowTarget>)>) -> Self {
        Self {
            restored: windows
                .into_iter()
                .map(|(bounds, target)| Geometry {
                    target,
                    ..Geometry::from_bounds(bounds)
                })
                .collect(),
            live: Vec::new(),
            writer: None,
            quitting: false,
        }
    }

    pub(crate) fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.on_app_quit(|cx| {
            let targets = live_targets(cx);
            let writer = cx.global_mut::<Self>().shutdown(targets);
            cx.background_executor().spawn(async move {
                if let Some(writer) = writer {
                    writer.finish();
                }
            })
        })
        .detach();
    }

    /// Freezes the set, taking each open window's target as `targets` reads it
    /// now: a window told to show another host or Core group changes target
    /// without a bounds event, so the record its last bounds change saved is
    /// not the one this launch ends with.
    fn shutdown(&mut self, targets: Vec<(WindowId, Option<WindowTarget>)>) -> Option<Writer> {
        self.quitting = true;
        let mut retargeted = false;
        for (id, target) in targets {
            if let Some((_, geometry)) = self.live.iter_mut().find(|(key, _)| *key == id)
                && geometry.target != target
            {
                geometry.target = target;
                retargeted = true;
            }
        }
        if retargeted {
            self.save();
        }
        self.writer.take()
    }

    /// The targets of the windows the last launch left for the ones opening
    /// after the first, in the order `placement` hands out their bounds. The
    /// app opens those windows from deferred updates, so it reads them all
    /// here: the queue still holds every entry at that point, and a target
    /// read per window would name the first window's for each of them.
    pub(crate) fn pending_targets(cx: &App) -> Vec<Option<WindowTarget>> {
        cx.try_global::<Self>().map_or_else(Vec::new, |state| {
            state
                .restored
                .iter()
                .map(|geometry| geometry.target.clone())
                .collect()
        })
    }

    /// Chooses the next main window's bounds and the display they refer to.
    pub(crate) fn placement(
        default: Bounds<Pixels>,
        cx: &mut App,
    ) -> (Bounds<Pixels>, Option<DisplayId>) {
        if !cx.has_global::<Self>() {
            return (default, None);
        }
        let state = cx.global_mut::<Self>();
        let geometry = state.restored.pop_front().unwrap_or_else(|| {
            if let Some((_, mut geometry)) = state.live.last().cloned() {
                geometry.x += 28.;
                geometry.y += 28.;
                geometry
            } else {
                Geometry::from_bounds(default)
            }
        });
        let displays = cx.displays();
        let uuids: Vec<_> = displays.iter().map(|display| display.uuid().ok()).collect();
        // A missing display falls back to the primary one, where GPUI opens
        // windows without an explicit display.
        let display = saved_display(geometry.display, &uuids)
            .and_then(|index| displays.get(index).cloned())
            .or_else(|| cx.primary_display());
        let bounds = fit(geometry, display.as_ref().map(|display| display.bounds())).bounds();
        (bounds, display.map(|display| display.id()))
    }

    /// `bounds` on the display `window` is on, kept within it, for a window
    /// opened from that one at a place of its choosing.
    pub(crate) fn beside(
        bounds: Bounds<Pixels>,
        window: &Window,
        cx: &App,
    ) -> (Bounds<Pixels>, Option<DisplayId>) {
        let display = window.display(cx);
        let geometry = fit(
            Geometry::from_bounds(bounds),
            display.as_ref().map(|display| display.bounds()),
        );
        (geometry.bounds(), display.map(|display| display.id()))
    }

    fn save(&self) {
        if let Some(writer) = &self.writer {
            writer.save(
                self.live
                    .iter()
                    .take(MAX_WINDOWS)
                    .map(|(_, geometry)| geometry.clone())
                    .collect(),
            );
        }
    }

    fn update(&mut self, id: WindowId, geometry: Geometry) {
        if self.quitting || !geometry.valid() {
            return;
        }
        if let Some((_, old)) = self.live.iter_mut().find(|(key, _)| *key == id) {
            if *old == geometry {
                return;
            }
            *old = geometry;
        } else {
            self.live.push((id, geometry));
        }
        self.save();
    }

    fn closed(&mut self, id: WindowId) {
        if self.quitting {
            return;
        }
        self.live.retain(|(key, _)| *key != id);
        // Closing the final window quits the app: retain its last saved layout.
        if !self.live.is_empty() {
            self.save();
        }
    }

    /// Observes a new main window, saving its geometry with `initial`, the
    /// target its view shows as it was built, and then with the target
    /// `target` reads from its view on each bounds change: a window can be told
    /// to show another host or Core group, which the freeze reads again.
    pub(crate) fn observe<T: 'static>(
        window: &mut Window,
        initial: Option<WindowTarget>,
        target: impl Fn(&T) -> Option<WindowTarget> + 'static,
        cx: &mut Context<T>,
    ) {
        let id = window.window_handle().window_id();
        if !cx.has_global::<Self>() {
            return;
        }
        let geometry = Geometry::from_window(window, cx, initial);
        cx.global_mut::<Self>().update(id, geometry);
        cx.observe_window_bounds(window, move |view, window, cx| {
            let geometry = Geometry::from_window(window, cx, target(view));
            cx.global_mut::<Self>().update(id, geometry);
        })
        .detach();
        cx.on_release(move |_, cx| {
            cx.global_mut::<Self>().closed(id);
        })
        .detach();
    }
}

impl SpaceportWindow {
    /// The host or Core group this window shows, as the next launch restores
    /// it: the Core group when it opened one, else its selected host.
    pub(crate) fn window_target(&self) -> Option<WindowTarget> {
        if let Some(key) = self.selected_core_group() {
            return Some(WindowTarget::core(key));
        }
        self.legacy_new_window_target()
            .as_ref()
            .map(WindowTarget::of)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use spaceport_core_client::wire::Doc;
    use std::fs;

    fn geometry(x: f32) -> Geometry {
        Geometry {
            x,
            y: 50.,
            width: 900.,
            height: 700.,
            display: None,
            target: None,
        }
    }

    #[test]
    fn latest_complete_window_set_is_flushed_on_shutdown() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("windows.json");
        assert!(read(&path).unwrap().is_empty());
        let writer = Writer::start("window-state", path.clone()).unwrap();
        writer.save(vec![geometry(0.)]);
        let expected = vec![geometry(-1200.), geometry(300.)];
        writer.save(expected.clone());
        writer.finish();
        assert_eq!(read(&path).unwrap(), expected);
    }

    #[test]
    fn closing_one_window_removes_it_but_quitting_preserves_the_remaining_set() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("windows.json");
        let mut state = WindowState {
            restored: VecDeque::new(),
            live: Vec::new(),
            writer: Some(Writer::start("window-state", path.clone()).unwrap()),
            quitting: false,
        };
        let ids = [WindowId::from(1), WindowId::from(2), WindowId::from(3)];
        state.update(ids[0], geometry(0.));
        state.update(ids[1], geometry(-1200.));
        state.update(ids[2], geometry(300.));
        state.closed(ids[0]);
        state.update(ids[1], geometry(-1100.));
        let writer = state.shutdown(Vec::new()).unwrap();
        // GPUI releases windows after calling the quit observer.
        state.closed(ids[1]);
        state.closed(ids[2]);
        writer.finish();
        assert_eq!(read(&path).unwrap(), vec![geometry(-1100.), geometry(300.)]);
    }

    /// A window told to show another host or Core group changes target without
    /// a bounds event, so the freeze reads every open window again: the record
    /// keeps the target the window shows at the end, not the one its last
    /// bounds change saved.
    #[gpui::test]
    fn the_freeze_saves_the_target_a_window_shows_now(cx: &mut gpui::TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("windows.json");
        cx.update(|cx| {
            WindowState {
                restored: VecDeque::new(),
                live: Vec::new(),
                writer: Some(Writer::start("window-state", path.clone()).unwrap()),
                quitting: false,
            }
            .install(cx);
        });
        // Observing at open saves the socket this window opened on.
        let (view, cx) = cx.add_window_view(|window, cx| {
            let view = crate::sidebar::layout_tests::fixture_core_window(window, cx);
            let target = view.window_target();
            WindowState::observe(window, target, SpaceportWindow::window_target, cx);
            view
        });
        let group = Uuid::from_u128(12);
        let key = CoreGroupKey::new("hub-a", None, "spaceport", group)
            .unwrap_or_else(|| panic!("the group ids are valid"));
        cx.update(|_, cx| {
            let doc = Doc {
                value: serde_json::json!({"schema_version": 1, "workspaces": [
                    {"id": group, "label": "Core group"}
                ]}),
                version: 1,
            };
            crate::core_terminals::set_document_for_test_as(cx, "hub-a", doc);
        });
        view.update(cx, |view, cx| assert!(view.show_core_group(&key, cx)));
        // No bounds event follows the retarget; the freeze reads it anyway.
        gpui::TestAppContext::update(cx, |cx| {
            let targets = live_targets(cx);
            cx.global_mut::<WindowState>()
                .shutdown(targets)
                .unwrap_or_else(|| panic!("the state has a writer"))
                .finish();
        });
        assert_eq!(
            read(&path).unwrap()[0].target,
            Some(WindowTarget::core(&key)),
            "the saved record kept the target the window left"
        );
    }

    #[test]
    fn closing_the_final_window_keeps_its_geometry() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("windows.json");
        let mut state = WindowState {
            restored: VecDeque::new(),
            live: Vec::new(),
            writer: Some(Writer::start("window-state", path.clone()).unwrap()),
            quitting: false,
        };
        let id = WindowId::from(1);
        state.update(id, geometry(50.));
        state.closed(id);
        state.shutdown(Vec::new()).unwrap().finish();
        assert_eq!(read(&path).unwrap(), vec![geometry(50.)]);
    }

    #[test]
    fn invalid_or_excessive_state_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("windows.json");
        fs::write(&path, b"broken").unwrap();
        assert!(read(&path).is_err());
        let mut invalid = geometry(0.);
        invalid.width = -1.;
        write(&path, &[invalid]).unwrap();
        assert!(matches!(read(&path), Err(crate::Error::InvalidWindowState)));
        write(&path, &vec![geometry(0.); MAX_WINDOWS + 1]).unwrap();
        assert!(matches!(read(&path), Err(crate::Error::InvalidWindowState)));
        assert!(!geometry(f32::NAN).valid());
    }

    /// A window's target is saved with its geometry, and a file written
    /// before targets existed still restores its windows, without one.
    #[test]
    fn each_window_keeps_the_target_it_showed_and_older_files_still_load() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("windows.json");
        let socket = WindowTarget::Socket {
            path: "/run/herdr/one.sock".into(),
        };
        let on_socket = Geometry {
            target: Some(socket.clone()),
            ..geometry(0.)
        };
        let group = Geometry {
            target: Some(WindowTarget::Core {
                hub: "hub-a".into(),
                machine: Some("machine-a".into()),
                document: "spaceport".into(),
                group: Uuid::from_u128(9),
            }),
            ..geometry(40.)
        };
        write(&path, &[on_socket.clone(), group.clone()]).unwrap();
        assert_eq!(read(&path).unwrap(), vec![on_socket, group]);
        assert_eq!(
            read(&path).unwrap()[0].target,
            Some(socket),
            "the socket a window showed"
        );
        fs::write(
            &path,
            br#"[{"x":1,"y":2,"width":900,"height":700,"display":null}]"#,
        )
        .unwrap();
        assert_eq!(read(&path).unwrap()[0].target, None);
    }

    #[test]
    fn display_identity_round_trips_and_older_files_still_load() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("windows.json");
        let on_external = Geometry {
            display: Some(Uuid::from_u128(7)),
            ..geometry(200.)
        };
        write(&path, &[on_external.clone(), geometry(0.)]).unwrap();
        assert_eq!(read(&path).unwrap(), vec![on_external, geometry(0.)]);
        fs::write(&path, br#"[{"x":1,"y":2,"width":900,"height":700}]"#).unwrap();
        assert_eq!(read(&path).unwrap()[0].display, None);
    }

    #[test]
    fn windows_return_to_their_saved_display_or_the_primary_one() {
        let (main, external) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let connected = [Some(main), None, Some(external)];
        assert_eq!(saved_display(Some(external), &connected), Some(2));
        assert_eq!(saved_display(Some(Uuid::from_u128(3)), &connected), None);
        assert_eq!(saved_display(None, &connected), None);
    }

    #[test]
    fn display_relative_positions_are_kept_on_screen() {
        // macOS reports every display at (0, 0) in window coordinates.
        let external = Bounds::new(point(px(0.), px(0.)), size(px(2560.), px(1440.)));
        let laptop = Bounds::new(point(px(0.), px(0.)), size(px(1512.), px(982.)));
        let saved = Geometry {
            width: 1400.,
            ..geometry(1000.)
        };
        assert_eq!(fit(saved.clone(), Some(external)), saved);
        // The external display is gone: shrink and pull onto the laptop.
        let fitted = fit(saved, Some(laptop));
        assert_eq!((fitted.x, fitted.width), (112., 1400.));
        let fitted = fit(geometry(-1200.), Some(laptop));
        assert_eq!((fitted.x, fitted.y), (0., 50.));
        let tall = Geometry {
            height: 1300.,
            ..geometry(0.)
        };
        assert_eq!(fit(tall, Some(laptop)).height, 982.);
    }

    #[test]
    fn global_monitor_coordinates_are_kept_on_their_display() {
        // Other platforms report displays in one global space.
        let left = Bounds::new(point(px(-1600.), px(0.)), size(px(1600.), px(1000.)));
        assert_eq!(fit(geometry(-1200.), Some(left)), geometry(-1200.));
        let small = Geometry {
            width: 20.,
            height: 20.,
            ..geometry(-300.)
        };
        let fitted = fit(small, Some(left));
        assert_eq!((fitted.width, fitted.height), (640., 400.));
        assert_eq!(fit(geometry(5000.), None).x, 5000.);
    }
}
