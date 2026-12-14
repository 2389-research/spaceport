// ABOUTME: Observe one preconnected Mac Unix stream on a background thread.
// ABOUTME: End the epoch on loss or backlog and shut down the socket on quit.
use super::{Monitor, Observation};
use gpui::App;
use spaceport_rex_client::{Error, MAX_ROSTER_BYTES, Result, control};
use std::{
    fs::{self, File},
    io::Read,
    net::Shutdown,
    os::{
        fd::AsFd,
        unix::{fs::MetadataExt, net::UnixStream},
    },
    path::{Path, PathBuf},
    sync::mpsc::{self, SyncSender, TryRecvError},
    time::Duration,
};

mod device;
mod screens;
pub(crate) use device::Ready;

pub(crate) fn install(target: &spaceport_client::ConnectTarget, cx: &mut App) {
    // Only dedicated qualification builds accept the launcher without the preference.
    if !cfg!(feature = "rex-terminal-preview") && !crate::rex_feature::enabled(cx) {
        return;
    }
    let Some(path) = std::env::var_os("SPACEPORT_REX_PREVIEW") else {
        return;
    };
    // The isolated launcher's private placeholder must never start a Herdr client.
    let isolated = matches!(target, spaceport_client::ConnectTarget::Socket(socket)
        if socket == &PathBuf::from(&path).with_file_name("unbound.sock"));
    let shared = !isolated
        && cfg!(feature = "rex-terminal-preview")
        && std::env::var_os("SPACEPORT_REX_SCREENS").is_some();
    cx.set_global(if shared {
        Monitor::alongside_herdr()
    } else {
        Monitor::default()
    });
    #[cfg(feature = "rex-terminal-preview")]
    if std::env::var_os("SPACEPORT_REX_SCREENS").is_some() {
        screens::install(PathBuf::from(&path), cx);
    }
    let (send, receive) = mpsc::sync_channel(4);
    let socket = std::io::stdin()
        .as_fd()
        .try_clone_to_owned()
        .map(UnixStream::from);
    let Ok(socket) = socket else {
        cx.global_mut::<Monitor>().fail(false);
        return;
    };
    let Ok(reader) = socket.try_clone() else {
        let _ = socket.shutdown(Shutdown::Both);
        cx.global_mut::<Monitor>().fail(false);
        return;
    };
    let worker = std::thread::Builder::new()
        .name("rex-observer".into())
        .spawn(move || {
            let result = observe(&PathBuf::from(path), reader, &send);
            if let Err(error) = result {
                let _ = send.try_send(Err(error));
            }
        });
    if worker.is_err() {
        let _ = socket.shutdown(Shutdown::Both);
        cx.global_mut::<Monitor>().fail(false);
        return;
    }
    let socket = std::sync::Arc::new(socket);
    cx.on_app_quit(move |cx| {
        let socket = socket.clone();
        cx.background_executor().spawn(async move {
            let _ = socket.shutdown(Shutdown::Both);
        })
    })
    .detach();
    receive_observations(receive, cx);
}

fn receive_observations(receive: mpsc::Receiver<Result<Observation>>, cx: &mut App) {
    let timer = cx.background_executor().clone();
    let task = cx.spawn(async move |cx| {
        loop {
            timer.timer(Duration::from_millis(80)).await;
            let mut latest = None;
            let mut failure = None;
            for _ in 0..=4 {
                match receive.try_recv() {
                    Ok(Ok(frame)) => latest = Some(frame),
                    Ok(Err(error)) => {
                        failure = Some(error);
                        break;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        failure = Some(Error::Disconnected);
                        break;
                    }
                }
            }
            let ended = failure.is_some();
            if latest.is_some() || ended {
                cx.update(|cx| {
                    let monitor = cx.global_mut::<Monitor>();
                    if let Some(frame) = latest {
                        monitor.publish(frame)
                    }
                    if let Some(error) = failure {
                        monitor.fail(matches!(
                            error,
                            Error::Untrusted
                                | Error::Identity
                                | Error::Control(
                                    control::Error::Denied | control::Error::Refused(401 | 403)
                                )
                        ));
                    }
                });
            }
            if ended {
                break;
            }
        }
    });
    cx.global_mut::<Monitor>().tasks.push(task);
}

// The launcher verifies the remote login, running process and listener before
// opening the forward. No path supplied here is ever used to open a socket.
pub(super) fn observe(
    path: &Path,
    socket: UnixStream,
    send: &SyncSender<Result<Observation>>,
) -> Result<()> {
    let result = read_verified(path, &socket, send);
    // The launcher also owns descriptor zero, so a drop alone cannot end a failed setup.
    let _ = socket.shutdown(Shutdown::Both);
    result
}

fn read_verified(
    path: &Path,
    socket: &UnixStream,
    send: &SyncSender<Result<Observation>>,
) -> Result<()> {
    let pin = verified_pin(path, socket)?;
    watch(socket, &pin, send)
}

fn watch(socket: &UnixStream, pin: &[u8], send: &SyncSender<Result<Observation>>) -> Result<()> {
    control::observe(socket, pin, |roster| {
        let next = Observation::prepare(roster)?;
        send.try_send(Ok(next))
            .map_err(|_| control::Error::Backlog)?;
        Ok(true)
    })
}

pub(super) fn verified_pin(path: &Path, socket: &UnixStream) -> Result<Vec<u8>> {
    let parent = path.parent().ok_or(Error::Untrusted)?;
    let dir = fs::symlink_metadata(parent)?;
    let uid = nix::unistd::geteuid();
    if !path.is_absolute()
        || !dir.is_dir()
        || dir.uid() != uid.as_raw()
        || dir.mode() & 0o077 != 0
        || !nix::unistd::getpeereid(socket).is_ok_and(|(peer, _)| peer == uid)
    {
        return Err(Error::Untrusted);
    }
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() || meta.uid() != uid.as_raw() || meta.mode() & 0o077 != 0 {
        return Err(Error::Untrusted);
    }
    let mut pin = Vec::new();
    File::open(path)?
        .take(MAX_ROSTER_BYTES as u64 + 1)
        .read_to_end(&mut pin)?;
    if pin.len() > MAX_ROSTER_BYTES {
        return Err(Error::TooLarge);
    }
    let timeout = Some(Duration::from_secs(4));
    socket.set_read_timeout(timeout)?;
    socket.set_write_timeout(timeout)?;
    Ok(pin)
}
