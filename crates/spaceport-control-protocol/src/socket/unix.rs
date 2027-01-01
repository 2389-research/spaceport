//! The control channel on Unix: a socket file in the user's private state
//! directory, readable by the user alone.
use std::{
    fs::{self, DirBuilder},
    io::{self, Read, Write},
    os::unix::{
        fs::{DirBuilderExt as _, FileTypeExt as _, MetadataExt as _, PermissionsExt as _},
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    time::Duration,
};

pub(super) type Identity = (u64, u64);

pub(super) fn address(state: &Path) -> crate::Result<PathBuf> {
    Ok(state.join("control.sock"))
}

pub(super) struct Listener {
    socket: UnixListener,
    identity: Identity,
}

impl Listener {
    /// Binds `path`, replacing a stale socket owned by this user that no
    /// process answers on. Another live server keeps its socket and this one
    /// does not start. Regular files, symlinks, and foreign paths are never
    /// removed.
    pub(super) fn bind(path: &Path) -> crate::Result<Self> {
        spaceport_client::private_endpoint::check_socket_path(path)?;
        if let Some(parent) = path.parent() {
            ensure_private_dir(parent)?;
        }
        let socket = match UnixListener::bind(path) {
            Ok(listener) => listener,
            Err(error) if error.kind() == io::ErrorKind::AddrInUse => {
                let meta = fs::symlink_metadata(path)?;
                let uid = nix::unistd::geteuid().as_raw();
                if !meta.file_type().is_socket() || meta.uid() != uid {
                    return Err(io::Error::new(
                        io::ErrorKind::AddrInUse,
                        format!("{} is not a socket owned by this user", path.display()),
                    )
                    .into());
                }
                match UnixStream::connect(path) {
                    Ok(_) => {
                        return Err(crate::Error::SocketInUse {
                            path: path.to_owned(),
                        });
                    }
                    Err(connect_error)
                        if connect_error.kind() == io::ErrorKind::ConnectionRefused =>
                    {
                        fs::remove_file(path)?;
                        UnixListener::bind(path)?
                    }
                    Err(connect_error) => return Err(connect_error.into()),
                }
            }
            Err(error) => return Err(error.into()),
        };
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
        let meta = fs::symlink_metadata(path)?;
        let identity = (meta.dev(), meta.ino());
        Ok(Self { socket, identity })
    }

    pub(super) fn identity(&self) -> Identity {
        self.identity
    }

    pub(super) fn accept(&self) -> io::Result<Connection> {
        let (stream, _) = self.socket.accept()?;
        verify_peer(&stream)?;
        Ok(Connection(stream))
    }
}

/// Verifies `dir` is a directory (or a symlink owned by `uid` pointing to a
/// directory) owned by `uid` and tightens its mode to `0o700`.
pub(super) fn verify_private_dir(dir: &Path, uid: u32) -> io::Result<()> {
    let link_meta = fs::symlink_metadata(dir)?;
    let meta = if link_meta.file_type().is_symlink() {
        if link_meta.uid() != uid {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} is not owned by this user", dir.display()),
            ));
        }
        fs::metadata(dir).map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("{} does not point to an existing directory", dir.display()),
                )
            } else {
                error
            }
        })?
    } else {
        link_meta
    };
    if !meta.file_type().is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("{} is not a directory", dir.display()),
        ));
    }
    if meta.uid() != uid {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("{} is not owned by this user", dir.display()),
        ));
    }
    if meta.mode() & 0o777 != 0o700 {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// Ensures `dir` is a directory (or a user-owned symlink to one) owned by the
/// current user with mode `0o700`.
fn ensure_private_dir(dir: &Path) -> io::Result<()> {
    if dir.as_os_str().is_empty() {
        return Ok(());
    }
    let uid = nix::unistd::geteuid().as_raw();
    match verify_private_dir(dir, uid) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
            verify_private_dir(dir, uid)
        }
        Err(error) => Err(error),
    }
}

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly",
))]
fn peer_uid(stream: &UnixStream) -> io::Result<u32> {
    nix::unistd::getpeereid(stream)
        .map(|(uid, _)| uid.as_raw())
        .map_err(io::Error::from)
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn peer_uid(stream: &UnixStream) -> io::Result<u32> {
    use nix::sys::socket::{getsockopt, sockopt::PeerCredentials};
    getsockopt(stream, PeerCredentials)
        .map(|credentials| credentials.uid())
        .map_err(io::Error::from)
}

pub(super) fn check_peer_uid(peer: u32, expected: u32) -> io::Result<()> {
    if peer != expected {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("control socket peer uid {peer} does not match expected uid {expected}"),
        ));
    }
    Ok(())
}

fn verify_peer(stream: &UnixStream) -> io::Result<()> {
    check_peer_uid(peer_uid(stream)?, nix::unistd::geteuid().as_raw())
}

/// Removes the socket file when the app quits, only if `path` is still a
/// socket owned by this user.
pub(super) fn release(path: &Path) {
    let uid = nix::unistd::geteuid().as_raw();
    if fs::symlink_metadata(path)
        .is_ok_and(|meta| meta.file_type().is_socket() && meta.uid() == uid)
    {
        let _ = fs::remove_file(path);
    }
}

/// Removes the socket file only if `path` is still the exact bound socket
/// owned by this user.
pub(super) fn release_bound(path: &Path, identity: Identity) {
    let uid = nix::unistd::geteuid().as_raw();
    if fs::symlink_metadata(path).is_ok_and(|meta| {
        meta.file_type().is_socket() && meta.uid() == uid && (meta.dev(), meta.ino()) == identity
    }) {
        let _ = fs::remove_file(path);
    }
}

pub(super) struct Connection(UnixStream);

impl Connection {
    pub(super) fn prepare(&mut self, timeout: Duration) -> io::Result<()> {
        self.set_read_timeout(timeout)?;
        self.0.set_write_timeout(Some(timeout))
    }

    pub(super) fn set_read_timeout(&self, timeout: Duration) -> io::Result<()> {
        self.0
            .set_read_timeout(Some(timeout.max(Duration::from_micros(1))))
    }

    /// Switches to nonblocking reads while the UI answers, so
    /// [`Self::peer_closed`] can look without waiting.
    pub(super) fn watch(&self, watching: bool) -> io::Result<()> {
        self.0.set_nonblocking(watching)
    }

    /// A request is one line only. EOF, another byte, or an I/O error ends
    /// it; WouldBlock means the peer is still waiting.
    pub(super) fn peer_closed(&self) -> bool {
        !matches!((&self.0).read(&mut [0]), Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted))
    }
}

impl Read for &Connection {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&self.0).read(buf)
    }
}

impl Write for &Connection {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&self.0).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&self.0).flush()
    }
}

/// Connects to the server at `path`; `io_timeout` bounds sending.
pub(super) fn connect(
    path: &Path,
    io_timeout: Duration,
    read_timeout: Duration,
) -> crate::Result<Connection> {
    let stream = UnixStream::connect(path).map_err(|source| crate::Error::Unavailable {
        path: path.to_owned(),
        source,
    })?;
    stream.set_write_timeout(Some(io_timeout))?;
    stream.set_read_timeout(Some(read_timeout.max(Duration::from_micros(1))))?;
    Ok(Connection(stream))
}
