// ABOUTME: Bind a private Mac window to its explicitly created Rex terminals.
// ABOUTME: Keep the interactive worker separate from passive observation and Herdr.
use super::{Health, Key, Monitor, worker::verified_pin};
use crate::{
    SpaceportWindow,
    cli::LaunchMode,
    core_terminals::{CoreTerminalView, worker},
    i18n::fl,
};
use anyhow::{Context as _, Result, bail, ensure};
use gpui::{prelude::*, *};
use spaceport_backend::{Backend, Role, Size, TerminalId};
use spaceport_client::ConnectTarget;
use spaceport_rex_client::{Error, control::Terminal};
use std::{
    fs,
    io::Read,
    os::unix::{
        fs::{FileTypeExt, MetadataExt},
        net::UnixStream,
    },
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

#[cfg(feature = "integration-test")]
#[path = "desktop/capture.rs"]
mod capture;

#[cfg(test)]
mod tests;

pub(crate) struct Fixture(PathBuf);
impl Global for Fixture {}

impl Fixture {
    pub(crate) fn from_launch(target: &ConnectTarget, mode: &LaunchMode) -> Result<Option<Self>> {
        let Some(request) = std::env::var_os("SPACEPORT_REX_TERMINAL") else {
            return Ok(None);
        };
        let pin =
            PathBuf::from(std::env::var_os("SPACEPORT_REX_PREVIEW").context("missing Rex pin")?);
        Self::select(
            target,
            &pin,
            mode,
            request.to_str().context("invalid terminal request")?,
        )
        .map(Some)
    }

    fn select(
        target: &ConnectTarget,
        pin: &Path,
        mode: &LaunchMode,
        request: &str,
    ) -> Result<Self> {
        match (mode, request) {
            (LaunchMode::Normal, "interactive") => {}
            #[cfg(feature = "integration-test")]
            (LaunchMode::Integration, "desktop") => {}
            _ => bail!("terminal request does not match launch mode"),
        }
        let root = pin.parent().context("missing private directory")?;
        ensure!(
            pin == root.join("identity.json")
                && root.parent() == Some(Path::new("/private/tmp"))
                && root
                    .file_name()
                    .is_some_and(|n| n.as_encoded_bytes().starts_with(b"rx."))
                && matches!(target,ConnectTarget::Socket(path) if path==&root.join("unbound.sock")),
            "not an isolated desktop run"
        );
        Ok(Self(root.to_owned()))
    }
}

struct Attachment {
    root: PathBuf,
    session: String,
    block: TerminalId,
    // The worker owns this until both terminal streams have closed.
    _lifetime: mpsc::Sender<()>,
}

#[derive(serde::Deserialize)]
struct Created {
    session_id: String,
    initial_windows: [CreatedWindow; 1],
}
#[derive(serde::Deserialize)]
struct CreatedWindow {
    block_ids: [TerminalId; 1],
}

impl Attachment {
    fn load(root: PathBuf, lifetime: mpsc::Sender<()>) -> Result<(Self, Option<Self>)> {
        let owner = nix::unistd::geteuid().as_raw();
        let dir = fs::symlink_metadata(&root)?;
        ensure!(
            dir.is_dir() && dir.uid() == owner && dir.mode() & 0o077 == 0,
            "unsafe fixture root"
        );
        let meta = fs::symlink_metadata(root.join("fixture.sock"))?;
        ensure!(
            meta.file_type().is_socket() && meta.uid() == owner,
            "unexpected fixture listener"
        );
        let path = root.join("targets.json");
        let meta = fs::symlink_metadata(&path)?;
        ensure!(
            meta.is_file() && meta.uid() == owner && meta.len() <= 65536,
            "invalid fixture target"
        );
        let mut bytes = Vec::new();
        fs::File::open(path)?.take(65537).read_to_end(&mut bytes)?;
        ensure!(bytes.len() <= 65536, "oversized fixture target");
        Self::decode(root, lifetime, &bytes)
    }

    fn decode(
        root: PathBuf,
        lifetime: mpsc::Sender<()>,
        bytes: &[u8],
    ) -> Result<(Self, Option<Self>)> {
        let targets: Vec<Created> = serde_json::from_slice(bytes)?;
        ensure!(
            (1..=2).contains(&targets.len()),
            "expected one or two shell receipts"
        );
        let mut attachments = targets.into_iter().map(
            |Created {
                 session_id,
                 initial_windows: [CreatedWindow { block_ids: [block] }],
             }| Self {
                root: root.clone(),
                session: session_id,
                block,
                _lifetime: lifetime.clone(),
            },
        );
        let first = attachments.next().context("missing shell")?;
        let other = attachments.next();
        ensure!(
            other
                .as_ref()
                .is_none_or(|b| b.session != first.session && b.block != first.block),
            "duplicate shell"
        );
        Ok((first, other))
    }

    fn key(&self) -> Key {
        (self.session.as_str().into(), self.block.as_str().into())
    }
}

fn allows(monitor: &Monitor, key: &Key) -> bool {
    monitor.session.health() == Health::Live
        && monitor.observation.as_ref().is_some_and(|o| {
            o.rows
                .iter()
                .any(|row| row.key == *key && row.state.is_some() && !row.detached)
        })
}

impl Backend for Attachment {
    type Terminal = Terminal;
    type Error = Error;

    fn attach(
        &self,
        id: &TerminalId,
        size: Size,
        role: Role,
    ) -> spaceport_rex_client::Result<Terminal> {
        if id != &self.block || role != Role::Active {
            return Err(Error::Identity);
        }
        let path = self.root.join("fixture.sock");
        let pin = self.root.join("identity.json");
        let control = UnixStream::connect(&path)?;
        let identity = verified_pin(&pin, &control)?;
        let data = UnixStream::connect(&path)?;
        if verified_pin(&pin, &data)? != identity {
            return Err(Error::Identity);
        }
        Terminal::attach(control, data, &identity, &self.session, id.as_str(), size)
    }
}

pub(crate) struct Pane {
    pub(crate) key: Key,
    pub(crate) view: Entity<CoreTerminalView>,
    mailbox: Arc<worker::Mailbox>,
}

impl Drop for Pane {
    fn drop(&mut self) {
        self.mailbox.stop();
    }
}

impl Pane {
    fn open(
        backend: Attachment,
        host: &SpaceportWindow,
        cx: &mut Context<SpaceportWindow>,
    ) -> Result<Self> {
        let key = backend.key();
        ensure!(allows(Monitor::current(cx), &key), "Rex target changed");
        let id = backend.block.clone();
        let link = worker::spawn(backend, id.clone(), Size::new(80, 24)?, Role::Active)?;
        let mailbox = link.mailbox.clone();
        let view = super::input::terminal_view(host, id, link, cx);
        Ok(Self { key, view, mailbox })
    }

    fn poll(&self, cx: &mut Context<SpaceportWindow>) {
        if !allows(Monitor::current(cx), &self.key) {
            self.mailbox.stop();
        }
        // The cursor blinks on its own clock, which an idle pane's daemon
        // sends no frames to tick.
        self.view.update(cx, |v, cx| v.poll_blink(cx));
        if self.view.read(cx).changed() && self.view.update(cx, |v, cx| v.poll(cx)) {
            cx.notify();
        }
    }

    pub(crate) fn state(&self, cx: &App) -> Health {
        let view = self.view.read(cx);
        if !allows(Monitor::current(cx), &self.key)
            || self.mailbox.stopped()
            || view.failure().is_some()
            || view.ended()
        {
            Health::Stale
        } else if view.live_frame().is_some() {
            Health::Live
        } else {
            Health::Connecting
        }
    }

    pub(crate) fn status(&self, cx: &App) -> String {
        let state = match self.state(cx) {
            Health::Live => fl!("sidebar-rex-live"),
            Health::Connecting => fl!("sidebar-rex-connecting"),
            _ => fl!("sidebar-rex-stale"),
        };
        format!("Rex · {state}")
    }
}

pub(crate) struct Terminals {
    pub(crate) active: Pane,
    other: Option<Pane>,
}

impl Terminals {
    pub(crate) fn poll(&self, cx: &mut Context<SpaceportWindow>) {
        self.active.poll(cx);
        if let Some(other) = &self.other {
            other.poll(cx);
        }
    }

    pub(crate) fn find(&self, key: &Key) -> Option<&Pane> {
        std::iter::once(&self.active)
            .chain(&self.other)
            .find(|pane| &pane.key == key)
    }

    pub(crate) fn focus(
        &mut self,
        key: &Key,
        window: &mut Window,
        cx: &mut Context<SpaceportWindow>,
    ) -> bool {
        if !self
            .find(key)
            .is_some_and(|pane| pane.state(cx) == Health::Live)
        {
            return false;
        }
        let surface = window.window_handle().window_id();
        if !Monitor::current_mut(cx).select(key, surface) {
            return false;
        }
        if self.active.key != *key
            && let Some(other) = &mut self.other
        {
            std::mem::swap(&mut self.active, other);
        }
        window.focus(&self.active.view.read(cx).focus_handle().clone(), cx);
        // A hidden pane no longer renders, so report its blur here.
        if let Some(other) = &self.other {
            other.view.update(cx, |view, _| view.report_focus(window));
        }
        self.active
            .view
            .update(cx, |view, _| view.report_focus(window));
        cx.notify();
        true
    }
}

async fn wait_for_target(
    first: &Attachment,
    other: Option<&Attachment>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let first = first.key();
    let other = other.map(Attachment::key);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let ready = cx.update(|cx| {
            let monitor = Monitor::current(cx);
            match monitor.session.health() {
                Health::Connecting => Ok(false),
                Health::Live
                    if allows(monitor, &first)
                        && other.as_ref().is_none_or(|key| allows(monitor, key)) =>
                {
                    Ok(true)
                }
                _ => bail!("Rex fixture does not match the observed terminal"),
            }
        })?;
        if ready {
            return Ok(());
        }
        ensure!(Instant::now() < deadline, "Rex observation timed out");
        cx.background_executor()
            .timer(Duration::from_millis(16))
            .await;
    }
}

pub(crate) fn start(
    handle: WindowHandle<SpaceportWindow>,
    mode: LaunchMode,
    failed: std::rc::Rc<std::cell::Cell<bool>>,
    cx: &mut App,
) {
    let root = cx.global::<Fixture>().0.clone();
    cx.spawn(async move |cx| {
        let result = attach(handle, root.clone(), cx).await;
        #[cfg(feature = "integration-test")]
        if mode == LaunchMode::Integration {
            let outcome = match result {
                Ok(closed) => exercise(handle, root, closed, cx).await,
                Err(error) => Err(error),
            };
            crate::smoke::conclude(
                "Rex desktop",
                "native input, output, resize and detach",
                outcome,
            );
        }
        debug_assert_eq!(mode, LaunchMode::Normal);
        match result {
            Ok(closed) => cx.update(|cx| {
                let mut closed = Some(closed);
                cx.on_app_quit(move |cx| {
                    let closed = closed.take();
                    cx.background_executor().spawn(async move {
                        if let Some(closed) = closed {
                            let _ = closed.recv_timeout(Duration::from_secs(1));
                        }
                    })
                })
                .detach();
            }),
            Err(error) => {
                tracing::error!(%error, "Rex terminal attachment failed");
                failed.set(true);
                cx.update(|cx| cx.quit());
            }
        }
    })
    .detach();
}

async fn attach(
    handle: WindowHandle<SpaceportWindow>,
    root: PathBuf,
    cx: &mut AsyncApp,
) -> Result<mpsc::Receiver<()>> {
    let (lifetime, closed) = mpsc::channel();
    let (first, other) = cx
        .background_spawn(async move { Attachment::load(root, lifetime) })
        .await?;
    wait_for_target(&first, other.as_ref(), cx).await?;
    handle.update(cx, |host, window, cx| -> Result<()> {
        let active = Pane::open(first, host, cx)?;
        let other = other
            .map(|backend| Pane::open(backend, host, cx))
            .transpose()?;
        window.focus(&active.view.read(cx).focus_handle().clone(), cx);
        let surface = window.window_handle().window_id();
        Monitor::current_mut(cx).select(&active.key, surface);
        host.rex_terminal = Some(Terminals { active, other });
        cx.notify();
        Ok(())
    })??;
    Ok(closed)
}

#[cfg(feature = "integration-test")]
async fn exercise(
    handle: WindowHandle<SpaceportWindow>,
    root: PathBuf,
    closed: mpsc::Receiver<()>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let shots = root.join("shots");
    let result = capture::exercise(handle, &shots, cx).await;
    handle.update(cx, |host, _, cx| {
        host.rex_terminal = None;
        cx.notify();
    })?;
    let detached = cx
        .background_spawn(async move { closed.recv_timeout(Duration::from_secs(6)) })
        .await;
    ensure!(
        matches!(detached, Err(mpsc::RecvTimeoutError::Disconnected)),
        "terminal worker did not detach"
    );
    result
}
