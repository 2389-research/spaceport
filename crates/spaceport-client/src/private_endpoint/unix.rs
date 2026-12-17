//! The Unix endpoint: a socket file in a private directory.
//!
//! Reads and writes go through shared references to one socket, as they do
//! through the Windows pipe, so a connection costs one descriptor however
//! many ends of it threads hold. `dup`ing an end per thread made one chat
//! socket five descriptors, which reaches the limit macOS gives a process
//! after about fifty chats.

use std::{
    fs,
    io::{self, Read, Write},
    net::Shutdown,
    os::{
        fd::{AsFd, BorrowedFd},
        unix::{
            fs::PermissionsExt,
            net::{UnixListener, UnixStream},
        },
    },
    path::Path,
    sync::Arc,
    time::Duration,
};

pub struct Listener(UnixListener);

/// The bytes `sockaddr_un::sun_path` holds, its trailing NUL included: 104
/// on macOS and 108 on Linux.
#[cfg(target_os = "macos")]
pub const SOCKET_PATH_LIMIT: usize = 104;
#[cfg(not(target_os = "macos"))]
pub const SOCKET_PATH_LIMIT: usize = 108;

/// Fails naming the length limit when `address` cannot fit a socket address.
/// The system's own bind failure says only that the path is too long, not how
/// long it may be.
pub fn check_socket_path(address: &Path) -> io::Result<()> {
    let length = address.as_os_str().len();
    if length < SOCKET_PATH_LIMIT {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        format!(
            "the socket path is {length} bytes; Unix socket addresses hold at most {SOCKET_PATH_LIMIT} bytes including the trailing NUL"
        ),
    ))
}

impl Listener {
    /// Listens at `address`, making its directory private to the user. An
    /// existing file there is left alone and the bind fails.
    pub fn bind(address: &Path) -> io::Result<Self> {
        check_socket_path(address)?;
        if let Some(parent) = address.parent() {
            fs::create_dir_all(parent)?;
            fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
        }
        let listener = UnixListener::bind(address)?;
        fs::set_permissions(address, fs::Permissions::from_mode(0o600))?;
        Ok(Self(listener))
    }

    pub fn accept(&self) -> io::Result<Connection> {
        Ok(Connection(self.0.accept()?.0))
    }
}

pub(super) fn release(address: &Path) {
    let _ = fs::remove_file(address);
}

pub struct Connection(UnixStream);

impl Connection {
    /// Connects to `address`. A socket connects at once or not at all, so
    /// `timeout` only bounds a pipe on Windows.
    pub fn connect(address: &Path, _timeout: Duration) -> io::Result<Self> {
        check_socket_path(address)?;
        Ok(Self(UnixStream::connect(address)?))
    }

    pub fn split(self) -> io::Result<(Reader, Writer, Closer)> {
        let socket = Arc::new(self.0);
        Ok((
            Reader(Arc::clone(&socket)),
            Writer(Arc::clone(&socket)),
            Closer(socket),
        ))
    }
}

pub struct Reader(Arc<UnixStream>);

impl Reader {
    /// Bounds each read; `None` waits as long as it takes.
    pub fn set_timeout(&mut self, timeout: Option<Duration>) -> io::Result<()> {
        self.0.set_read_timeout(timeout)
    }
}

impl Read for Reader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&*self.0).read(buf)
    }
}

impl AsFd for Reader {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

pub struct Writer(Arc<UnixStream>);

impl Write for Writer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&*self.0).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&*self.0).flush()
    }
}

impl AsFd for Writer {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

pub struct Closer(Arc<UnixStream>);

impl Closer {
    /// Ends the connection both ways: the reader sees the end of the stream
    /// and further writes fail. Shutting down is a property of the socket, so
    /// every end sees it.
    pub fn close(&self) {
        let _ = self.0.shutdown(Shutdown::Both);
    }

    pub fn try_clone(&self) -> io::Result<Self> {
        Ok(Self(Arc::clone(&self.0)))
    }
}

impl AsFd for Closer {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}
