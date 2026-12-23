// ABOUTME: Observe verified Rex devices and the Mac fixture on background threads.
// ABOUTME: End the epoch on loss or backlog and shut down the socket on quit.
use super::{Monitor, Observation, recovery};
use gpui::App;
#[cfg(any(target_os = "macos", test))]
use spaceport_control_protocol::protocol::rex::Failure;
#[cfg(target_os = "macos")]
use spaceport_rex_client::MAX_ROSTER_BYTES;
use spaceport_rex_client::{Error, Result, control};
use spaceport_rex_runtime::{
    device::DeviceKey,
    epoch::Epoch,
    subscription::{Delivered, Feed, Publisher, open},
};
#[cfg(target_os = "macos")]
use std::{
    fs::{self, File},
    net::Shutdown,
    os::unix::net::UnixStream,
    os::{fd::AsFd, unix::fs::MetadataExt},
    path::{Path, PathBuf},
};
use std::{
    io::Read,
    // The screen channel in `screens` takes these through `use super::*`.
    sync::mpsc::{self, SyncSender, TryRecvError},
    time::Duration,
};

mod device;
mod screens;
pub(crate) use device::Ready;
#[cfg(test)]
mod tests;

/// One roster as it reaches the window, or the diagnosis that ended the
/// connection it came from.
type Delivery = Delivered<Observation, Error>;

#[cfg(target_os = "macos")]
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
    let monitor = if shared {
        Monitor::alongside_herdr()
    } else {
        Monitor::default()
    };
    monitor.register(cx);
    // The fleet may already hold devices the catalog opened, and registering a
    // view no longer replaces the one in front as the window's global did, so
    // bring the preview surface forward and let the registry park the previous
    // view: the preview surface is the one device this launch shows.
    Monitor::foreground(None, cx);
    #[cfg(feature = "rex-terminal-preview")]
    if std::env::var_os("SPACEPORT_REX_SCREENS").is_some() {
        screens::install(PathBuf::from(&path), cx);
    }
    // The preview socket is this observer's device: the runtime mints the
    // generation and hands back the handoff with it, so the monitor holds the
    // one epoch this connection's rosters carry.
    let (epoch, send, receive) = open(DeviceKey::new(&path.to_string_lossy()));
    Monitor::current_mut(cx).session.connect(epoch);
    let socket = std::io::stdin()
        .as_fd()
        .try_clone_to_owned()
        .map(UnixStream::from);
    let Ok(socket) = socket else {
        Monitor::current_mut(cx).fail(Failure::Unreachable);
        return;
    };
    let Ok(reader) = socket.try_clone() else {
        let _ = socket.shutdown(Shutdown::Both);
        Monitor::current_mut(cx).fail(Failure::Unreachable);
        return;
    };
    let worker = std::thread::Builder::new()
        .name("rex-observer".into())
        .spawn(move || {
            let result = observe(&PathBuf::from(path), reader, &send);
            if let Err(error) = result {
                let _ = send.publish(Delivered::Ended(error));
            }
        });
    if worker.is_err() {
        let _ = socket.shutdown(Shutdown::Both);
        Monitor::current_mut(cx).fail(Failure::Unreachable);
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
    receive_observations(receive, None, cx);
}

pub(super) fn receive_observations(
    receive: Feed<Observation, Error>,
    target: Option<String>,
    cx: &mut App,
) {
    let device = target.clone();
    let timer = cx.background_executor().clone();
    let task = cx.spawn(async move |cx| {
        loop {
            timer.timer(Duration::from_millis(80)).await;
            let delivered = match receive.latest() {
                Some(delivered) => Some(delivered),
                // The observer that filled this handoff is gone without saying
                // why: this connection is over all the same. A contended slot
                // and an empty one both read as `None`, so ask the slot once
                // more before ending: a final complete roster the publisher
                // filled after this take must be taken, not synthesized over.
                None if receive.closed() => Some(match receive.latest() {
                    Some(delivered) => delivered,
                    None => Delivery::Ended(Error::Disconnected),
                }),
                None => None,
            };
            let ended = matches!(delivered, Some(Delivery::Ended(_)));
            let mut ours = true;
            // A device no window shows keeps applying events at once; only its
            // silent reconciliation waits longer, so the observer is told on
            // this wake whether a window still shows the device's surface.
            let shown = cx.update(|cx| {
                let Some(monitor) = Monitor::find_mut(device.as_deref(), cx) else {
                    // A delivery for a device the fleet no longer holds is
                    // dropped, never put back as a record of its own.
                    ours = false;
                    return false;
                };
                let shown = monitor.visible() && monitor.surface.is_some();
                let Some(delivered) = delivered else {
                    return shown;
                };
                // A delivery stamped with a generation this device has left is
                // dropped before it reaches a cell, a selection or a receipt
                // (RX04), and its connection's end is not this device's loss.
                if !monitor.session.accept(&receive) {
                    ours = false;
                    return shown;
                }
                match delivered {
                    Delivery::Roster(frame) => {
                        monitor.publish(frame);
                        // Every verified roster is what the inbox keeps, so a
                        // change made while the window shows another device is
                        // still found later.
                        let device = monitor.fleet_device();
                        let instance = monitor
                            .observation
                            .as_ref()
                            .and_then(Observation::instance_id)
                            .map(str::to_owned);
                        crate::rex::attention::Attention::note(cx, device, instance.as_deref());
                    }
                    Delivery::Ended(error) => {
                        #[cfg(feature = "integration-test")]
                        eprintln!("Rex observer stopped: {error}");
                        recovery::lost(device.as_deref(), error, cx);
                    }
                }
                shown
            });
            receive.show(shown);
            if ended {
                if ours {
                    // The epoch is over: nothing is replayed, and the next
                    // attempt is the retry curve's own, on this device alone.
                    cx.update(|cx| recovery::arm(device.clone(), cx));
                }
                break;
            }
        }
    });
    if let Some(monitor) = Monitor::find_mut(target.as_deref(), cx) {
        monitor.tasks.push(task);
    }
}

// The launcher verifies the remote login, running process and listener before
// opening the forward. No path supplied here is ever used to open a socket.
#[cfg(target_os = "macos")]
pub(super) fn observe(
    path: &Path,
    socket: UnixStream,
    send: &Publisher<Observation, Error>,
) -> Result<()> {
    let result = read_verified(path, &socket, send);
    // The launcher also owns descriptor zero, so a drop alone cannot end a failed setup.
    let _ = socket.shutdown(Shutdown::Both);
    result
}

#[cfg(target_os = "macos")]
fn read_verified(
    path: &Path,
    socket: &UnixStream,
    send: &Publisher<Observation, Error>,
) -> Result<()> {
    let pin = verified_pin(path, socket)?;
    watch(socket, &pin, send)
}

fn watch(
    socket: impl Read + std::io::Write,
    pin: &[u8],
    send: &Publisher<Observation, Error>,
) -> Result<()> {
    control::observe_with(
        socket,
        pin,
        || {
            if send.shown() {
                control::Visibility::Shown
            } else {
                control::Visibility::Hidden
            }
        },
        |observed| send_observed(observed, send),
    )
}

fn send_observed(
    observed: control::Observed<'_>,
    send: &Publisher<Observation, Error>,
) -> Result<bool> {
    // A scan abandoned for a moving layout repeats no roster. The last complete
    // frame stands, so its streams and the input bound to them stay as they were.
    let control::Observed::Settled(roster) = observed else {
        return Ok(true);
    };
    send.publish(Delivered::Roster(Observation::prepare(roster)?))
        .map_err(|_| Error::Disconnected)?;
    Ok(true)
}

#[cfg(target_os = "macos")]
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
