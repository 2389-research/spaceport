// ABOUTME: Give direct TLS, local sockets and SSH streams the same blocking worker interface.
// ABOUTME: Use WebPKI and a tailnet destination for HTTPS. Never fall back to plaintext.
use super::Opening;
use crate::{Error, Result};
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned, pki_types::ServerName};
use std::{
    io::{self, Read, Write},
    net::{IpAddr, Shutdown, TcpStream, ToSocketAddrs},
    os::unix::net::UnixStream,
    sync::{Arc, OnceLock},
    time::Duration,
};

pub enum Channel {
    Unix(UnixStream),
    Tls(Box<StreamOwned<ClientConnection, TcpStream>>),
}

pub(super) enum Stop {
    Unix(UnixStream),
    Tcp(TcpStream),
}
impl Drop for Stop {
    fn drop(&mut self) {
        let _ = match self {
            Self::Unix(s) => s.shutdown(Shutdown::Both),
            Self::Tcp(s) => s.shutdown(Shutdown::Both),
        };
    }
}
impl From<UnixStream> for Channel {
    fn from(stream: UnixStream) -> Self {
        Self::Unix(stream)
    }
}

fn tailnet(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(addr) => addr.octets()[0] == 100 && (64..128).contains(&addr.octets()[1]),
        IpAddr::V6(addr) => addr.segments()[..3] == [0xfd7a, 0x115c, 0xa1e0],
    }
}

impl Channel {
    pub(super) fn tls(host: &str, opening: &Opening) -> Result<Self> {
        static CONFIG: OnceLock<Arc<ClientConfig>> = OnceLock::new();
        let config = CONFIG.get_or_init(|| {
            let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
            Arc::new(
                ClientConfig::builder()
                    .with_root_certificates(roots)
                    .with_no_client_auth(),
            )
        });
        let name = ServerName::try_from(host.to_owned()).map_err(|_| Error::Untrusted)?;
        let host = host.to_owned();
        let addresses = opening.lookup(move || Ok((host.as_str(), 443).to_socket_addrs()?))?;
        let socket = opening.connect_any(addresses.filter(|addr| tailnet(addr.ip())))?;
        let timeout = Duration::from_secs(4);
        socket.set_read_timeout(Some(timeout))?;
        socket.set_write_timeout(Some(timeout))?;
        socket.set_nodelay(true)?;
        let session = ClientConnection::new(config.clone(), name).map_err(|_| Error::Untrusted)?;
        Ok(Self::Tls(Box::new(StreamOwned::new(session, socket))))
    }

    pub(super) fn stop_handle(&self) -> io::Result<Stop> {
        match self {
            Self::Unix(s) => s.try_clone().map(Stop::Unix),
            Self::Tls(s) => s.sock.try_clone().map(Stop::Tcp),
        }
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn set_nonblocking(&self, value: bool) -> io::Result<()> {
        match self {
            Self::Unix(s) => s.set_nonblocking(value),
            Self::Tls(s) => s.sock.set_nonblocking(value),
        }
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn set_read_timeout(&self, value: Option<Duration>) -> io::Result<()> {
        match self {
            Self::Unix(s) => s.set_read_timeout(value),
            Self::Tls(s) => s.sock.set_read_timeout(value),
        }
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn set_write_timeout(&self, value: Option<Duration>) -> io::Result<()> {
        match self {
            Self::Unix(s) => s.set_write_timeout(value),
            Self::Tls(s) => s.sock.set_write_timeout(value),
        }
    }
}
impl Read for Channel {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Unix(s) => s.read(buf),
            Self::Tls(s) => s.read(buf),
        }
    }
}
impl Write for Channel {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Unix(s) => s.write(buf),
            Self::Tls(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Unix(s) => s.flush(),
            Self::Tls(s) => s.flush(),
        }
    }
}
