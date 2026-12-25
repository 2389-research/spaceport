// ABOUTME: Publishes redacted OSC 7501 evidence as temporary Herdr pane metadata.
// ABOUTME: Coalesces rapid updates and expires evidence if the launcher disappears.
use super::{Error, Evidence, TOKEN, Token};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    sync::{
        Arc, Mutex, PoisonError,
        mpsc::{self, RecvTimeoutError, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};

pub(super) struct Publisher {
    latest: Arc<Mutex<Option<Evidence>>>,
    wake: SyncSender<()>,
    worker: thread::JoinHandle<Result<(), Error>>,
}

impl Publisher {
    pub(super) fn start() -> Result<Self, Error> {
        let target = Target {
            socket: socket_path()?,
            pane: std::env::var("HERDR_PANE_ID")
                .ok()
                .filter(|s| !s.is_empty())
                .ok_or(Error::Pane)?,
        };
        let (wake, receiver) = mpsc::sync_channel(1);
        let latest = Arc::new(Mutex::new(None));
        let shared = latest.clone();
        let worker = thread::Builder::new()
            .name("osc7501".into())
            .spawn(move || {
                let mut published = false;
                loop {
                    match receiver.recv_timeout(Duration::from_secs(15)) {
                        Err(RecvTimeoutError::Disconnected) => {
                            return if published { target.send(None) } else { Ok(()) };
                        }
                        Err(RecvTimeoutError::Timeout) if !published => continue,
                        _ => {}
                    }
                    let report = *shared.lock().unwrap_or_else(PoisonError::into_inner);
                    if target.send(report).is_err() {
                        super::pty::warn(b"Spaceport could not publish OSC 7501 evidence\n");
                        return target.send(None);
                    }
                    published = report.is_some();
                    // One metadata write per burst. Keep the PTY moving throughout.
                    thread::park_timeout(Duration::from_millis(100));
                }
            })?;
        Ok(Self {
            latest,
            wake,
            worker,
        })
    }

    pub(super) fn update(&self, value: Option<Evidence>) {
        *self.latest.lock().unwrap_or_else(PoisonError::into_inner) = value;
        let _ = self.wake.try_send(());
    }

    pub(super) fn close(self) {
        drop(self.wake);
        self.worker.thread().unpark();
        if !matches!(self.worker.join(), Ok(Ok(()))) {
            super::pty::warn(
                b"Spaceport could not clear OSC 7501 evidence. It expires within 45 seconds.\n",
            );
        }
    }
}

struct Target {
    pane: String,
    socket: PathBuf,
}

impl Target {
    fn send(&self, report: Option<Evidence>) -> Result<(), Error> {
        let token = report
            .map(|r| -> Token { (r.state, r.kind, r.progress, r.observed_ms, r.previous) })
            .map(|fields| serde_json::to_string(&fields))
            .transpose()?;
        let request = json!({
            "id": TOKEN, "method": "pane.report_metadata",
            "params": {"pane_id": self.pane, "source": TOKEN, "ttl_ms": 45000,
                       "tokens": {(TOKEN): token}}
        });
        self.call(request).map(|_| ())
    }

    fn call(&self, request: Value) -> Result<Value, Error> {
        use socket2::{Domain, SockAddr, Socket, Type};
        let socket = Socket::new(Domain::UNIX, Type::STREAM, None)?;
        let timeout = Duration::from_millis(500);
        socket.connect_timeout(&SockAddr::unix(&self.socket)?, timeout)?;
        let mut stream = UnixStream::from(socket);
        stream.set_write_timeout(Some(timeout))?;
        writeln!(stream, "{request}")?;
        let mut reader = BufReader::new(stream);
        let deadline = Instant::now() + timeout;
        let mut line = Vec::new();
        loop {
            let remaining = deadline
                .checked_duration_since(Instant::now())
                .ok_or(Error::Refused)?;
            reader.get_ref().set_read_timeout(Some(remaining))?;
            let chunk = reader.fill_buf()?;
            if chunk.is_empty() || line.len() + chunk.len() > 256 * 1024 {
                return Err(Error::Refused);
            }
            if let Some(end) = chunk.iter().position(|b| *b == b'\n') {
                line.extend_from_slice(&chunk[..end]);
                break;
            }
            line.extend_from_slice(chunk);
            let count = chunk.len();
            reader.consume(count);
        }
        let response: Value = serde_json::from_slice(&line)?;
        if response["id"] != TOKEN
            || response.get("error").is_some()
            || response.get("result").is_none()
        {
            return Err(Error::Refused);
        }
        Ok(response)
    }
}

fn socket_path() -> Result<PathBuf, Error> {
    std::env::var_os("HERDR_SOCKET_PATH")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or(Error::Pane)
}

pub(super) fn show(pane: &std::ffi::OsStr) -> Result<(), Error> {
    let pane = pane.to_str().filter(|p| !p.is_empty()).ok_or(Error::Pane)?;
    let target = Target {
        pane: pane.into(),
        socket: socket_path()?,
    };
    let reply = target.call(json!({"id":TOKEN, "method":"pane.get", "params":{"pane_id":pane}}))?;
    let row = &reply["result"]["pane"];
    if row["pane_id"] != pane {
        return Err(Error::Refused);
    }
    let status: spaceport_backend::AgentStatus =
        serde_json::from_value(row["agent_status"].clone())?;
    let report = row["tokens"][TOKEN].as_str().and_then(super::from_token);
    println!("{}", json!({"status":status, "osc7501":report}));
    Ok(())
}
