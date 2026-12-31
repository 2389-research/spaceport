// ABOUTME: Measure a quiet peer's key-to-paint, roster lag and queue depth while
// ABOUTME: another connection floods one live Rex fixture with a large output program.
#![cfg(any(target_os = "macos", target_os = "linux"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)] // 2026-12-31: the shared fixture module carries items this harness does not call.
#[path = "../../test-support/rex.rs"]
mod rex;

use rex::RexFixture;
use serde_json::{Value, json};
use spaceport_backend::{ClientPaneInputEvent, SurfaceUpdate, Terminal as _};
use spaceport_rex_client::{
    control::{self, Observed, create_session, end_session},
    device, local,
};
use std::{
    fs,
    net::Shutdown,
    os::{fd::AsRawFd, unix::net::UnixStream},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

const WAIT: Duration = Duration::from_secs(20);
/// Keys measured per run state, after one warm-up key.
const KEYS: usize = 32;
/// Roster changes timed per run state.
const LAG_ROUNDS: usize = 6;
/// The flood program: about 1.3 MB of shell output into the flooded session.
const FLOOD_COMMAND: &str = "seq 1 200000\n";
const PROMPT: &str = "x";

/// What one keystroke cost and the rows it painted.
struct KeySamples {
    micros: Vec<u64>,
    max_gap_millis: u64,
}

fn painted_rows(updates: &[SurfaceUpdate]) -> usize {
    updates
        .iter()
        .map(|update| match update {
            SurfaceUpdate::Rows { rows, .. } => rows.len(),
            SurfaceUpdate::Frame(frame) => usize::from(frame.height),
            _ => 0,
        })
        .sum()
}

fn percentile(samples: &[u64], percent: f64) -> f64 {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let last = sorted.len().saturating_sub(1);
    let index = ((last as f64) * percent / 100.0).ceil() as usize;
    sorted.get(index.min(last)).copied().unwrap_or(0) as f64
}

fn summary(samples: &[u64]) -> Value {
    json!({
        "n": samples.len(),
        "p50": percentile(samples, 50.0),
        "p95": percentile(samples, 95.0),
        "max": samples.iter().copied().max().unwrap_or(0),
    })
}

/// Bytes waiting unread on a socket, read with FIONREAD without consuming them.
#[allow(unsafe_code)] // 2026-12-31: FIONREAD is the only read of queued bytes; no safe API exposes it.
fn queued_bytes(socket: &UnixStream) -> i32 {
    let mut bytes: libc::c_int = 0;
    // SAFETY: FIONREAD writes one c_int into the pointer given here.
    let result = unsafe { libc::ioctl(socket.as_raw_fd(), libc::FIONREAD, &mut bytes) };
    assert!(result == 0, "FIONREAD failed");
    bytes.max(0)
}

/// The thread count of this process (the quiet peer's client), from /proc.
fn client_threads() -> Option<usize> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    status
        .lines()
        .find_map(|line| line.strip_prefix("Threads:"))
        .and_then(|value| value.trim().parse().ok())
}

/// A dup of a socket handed to the attachment, for queue readings.
struct TerminalProbes {
    control: UnixStream,
    data: UnixStream,
}

impl TerminalProbes {
    fn queued(&self) -> i32 {
        queued_bytes(&self.control).max(queued_bytes(&self.data))
    }
}

/// Open a shared terminal attachment on one session over two fresh sockets,
/// keeping a dup of each socket to read its unread bytes.
fn open_terminal(
    socket: &Path,
    pin: &[u8],
    session: &str,
    block: &str,
    selection: &Arc<()>,
) -> (control::Terminal, TerminalProbes) {
    let control_stream = local::connect(socket).unwrap();
    let data_stream = local::connect(socket).unwrap();
    let probes = TerminalProbes {
        control: control_stream.try_clone().unwrap(),
        data: data_stream.try_clone().unwrap(),
    };
    let terminal = control::Terminal::attach_shared(
        control_stream,
        data_stream,
        pin,
        session,
        block,
        Arc::downgrade(selection),
    )
    .unwrap();
    (terminal, probes)
}

/// Consume the attachment's own restore paint before measuring anything.
fn consume_restore(terminal: &mut control::Terminal) {
    let restored = terminal.next(WAIT).unwrap();
    assert!(
        painted_rows(&restored) > 0,
        "the fixture's restore painted nothing"
    );
}

/// A quiet observer connection: one fresh stream observed on its own thread,
/// with a dup kept for queue readings and shutdown.
struct Observer {
    socket: UnixStream,
    stop: Arc<AtomicBool>,
    settled: mpsc::Receiver<usize>,
    done: mpsc::Receiver<()>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Observer {
    fn open(socket: &Path, pin: &[u8]) -> Observer {
        let stream = local::connect(socket).unwrap();
        let dup = stream.try_clone().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let (settled_tx, settled) = mpsc::channel();
        let (done_tx, done) = mpsc::channel();
        let pin = pin.to_vec();
        let halted = Arc::clone(&stop);
        let thread = thread::spawn(move || {
            let outcome = control::observe(stream, &pin, |frame| {
                if let Observed::Settled(roster) = frame {
                    eprintln!("[obs] settled {}", roster.sessions.len());
                    let _ = settled_tx.send(roster.sessions.len());
                }
                Ok(!halted.load(Ordering::SeqCst))
            });
            eprintln!("[obs] observe ended: {outcome:?}");
            let _ = done_tx.send(());
        });
        Observer {
            socket: dup,
            stop,
            settled,
            done,
            thread: Some(thread),
        }
    }

    fn queued(&self) -> i32 {
        queued_bytes(&self.socket)
    }

    /// Drop frames queued but not yet read, so a wait starts from now.
    fn drain(&self) {
        while self.settled.try_recv().is_ok() {}
    }

    /// Wait for the next settled roster.
    fn settle(&self) -> usize {
        self.settled
            .recv_timeout(WAIT)
            .expect("the quiet observer published no settled roster")
    }

    fn close(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = self.socket.shutdown(Shutdown::Both);
        self.done
            .recv_timeout(WAIT)
            .expect("the observer did not stop");
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap();
        }
    }
}

/// The deepest unread queue seen on the quiet peer's sockets in one run state.
#[derive(Default)]
struct QueueWatch {
    observer: i32,
    terminal: i32,
}

impl QueueWatch {
    fn sample(&mut self, observer: &Observer, probes: &TerminalProbes) {
        self.observer = self.observer.max(observer.queued());
        self.terminal = self.terminal.max(probes.queued());
    }

    fn json(&self) -> Value {
        json!({
            "observer_socket_bytes": self.observer,
            "terminal_socket_bytes": self.terminal,
        })
    }
}

fn create(socket: &Path, pin: &[u8], key: &str) -> control::CreatedSession {
    create_session(
        local::connect(socket).unwrap(),
        pin,
        Some("measure"),
        Some(key),
        || false,
    )
    .unwrap()
}

/// One warm-up key, then `KEYS` measured keys: input to the next painted row.
fn measure_keys(
    terminal: &mut control::Terminal,
    observer: &Observer,
    probes: &TerminalProbes,
    watch: &mut QueueWatch,
) -> KeySamples {
    terminal
        .input(&ClientPaneInputEvent::TextCommit(PROMPT.into()))
        .unwrap();
    let warm = terminal.next(WAIT).unwrap();
    assert!(painted_rows(&warm) > 0, "the warm-up key painted nothing");
    let mut micros = Vec::with_capacity(KEYS);
    let mut max_gap = 0u64;
    for _ in 0..KEYS {
        let began = Instant::now();
        terminal
            .input(&ClientPaneInputEvent::TextCommit(PROMPT.into()))
            .unwrap();
        let updates = terminal.next(WAIT).unwrap();
        let elapsed = began.elapsed();
        assert!(
            painted_rows(&updates) > 0,
            "a key painted no row while measuring"
        );
        micros.push(elapsed.as_micros() as u64);
        max_gap = max_gap.max(elapsed.as_millis() as u64);
        watch.sample(observer, probes);
    }
    KeySamples {
        micros,
        max_gap_millis: max_gap,
    }
}

/// Time a roster change (create, then end a temporary session) until the quiet
/// observer settles its next roster. Returns the lag of each change, in ms.
fn measure_roster_lag(
    socket: &Path,
    pin: &[u8],
    observer: &Observer,
    probes: &TerminalProbes,
    watch: &mut QueueWatch,
    tag: &str,
) -> Vec<u64> {
    let mut lags = Vec::with_capacity(LAG_ROUNDS * 2);
    for round in 0..LAG_ROUNDS {
        observer.drain();
        watch.sample(observer, probes);
        eprintln!("[lag] round {round} {tag}: drained, creating");
        let began = Instant::now();
        let temp = create(socket, pin, &format!("{tag}-{round}"));
        observer.settle();
        lags.push(began.elapsed().as_millis() as u64);
        watch.sample(observer, probes);
        let ended = Instant::now();
        end_session(
            local::connect(socket).unwrap(),
            pin,
            &temp.session_id,
            || false,
        )
        .unwrap();
        observer.settle();
        lags.push(ended.elapsed().as_millis() as u64);
        watch.sample(observer, probes);
    }
    lags
}

/// Read the flooded terminal's data stream until told to stop, counting what
/// the flood delivered, and report the first batch through a channel.
fn drain_flood(
    mut terminal: control::Terminal,
    stop: Arc<AtomicBool>,
    seen: Arc<AtomicUsize>,
    first_batch: mpsc::Sender<()>,
) -> thread::JoinHandle<(u64, u64)> {
    thread::spawn(move || {
        terminal
            .input(&ClientPaneInputEvent::TextCommit(FLOOD_COMMAND.into()))
            .unwrap();
        let mut batches = 0u64;
        let mut rows = 0u64;
        while !stop.load(Ordering::SeqCst) {
            let updates = match terminal.next(Duration::from_millis(50)) {
                Ok(updates) => updates,
                Err(_) => break,
            };
            let painted = painted_rows(&updates);
            if painted > 0 {
                batches += 1;
                rows += painted as u64;
                if seen.fetch_add(1, Ordering::SeqCst) == 0 {
                    let _ = first_batch.send(());
                }
            }
        }
        (batches, rows)
    })
}

fn run_state(
    socket: &Path,
    pin: &[u8],
    terminal: &mut control::Terminal,
    observer: &Observer,
    probes: &TerminalProbes,
    tag: &str,
) -> Value {
    let mut watch = QueueWatch::default();
    let keys = measure_keys(terminal, observer, probes, &mut watch);
    let lags = measure_roster_lag(socket, pin, observer, probes, &mut watch, tag);
    watch.sample(observer, probes);
    json!({
        "key_to_paint_us": summary(&keys.micros),
        "roster_lag_ms": summary(&lags),
        "max_quiet_gap_ms": keys.max_gap_millis,
        "queue_depth": watch.json(),
        "client_threads": client_threads(),
    })
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn quiet_peer_holds_up_while_one_connection_floods() {
    let mut fixture = RexFixture::new();
    fixture.start();
    let socket = fixture.socket();
    let pending = Arc::new(());
    let connection = device::connect_pending(&fixture.address(), Arc::downgrade(&pending)).unwrap();
    let pin = connection.pin.clone();
    drop(connection);

    let flood = create(&socket, &pin, "flood-0");
    let quiet = create(&socket, &pin, "quiet-0");
    let selection = Arc::new(());
    let (mut qterm, q_probes) = open_terminal(
        &socket,
        &pin,
        &quiet.session_id,
        &quiet.block_id,
        &selection,
    );
    consume_restore(&mut qterm);
    let observer = Observer::open(&socket, &pin);
    let (mut fterm, _f_probes) = open_terminal(
        &socket,
        &pin,
        &flood.session_id,
        &flood.block_id,
        &selection,
    );
    consume_restore(&mut fterm);

    let baseline = run_state(&socket, &pin, &mut qterm, &observer, &q_probes, "quiet");

    let stop = Arc::new(AtomicBool::new(false));
    let seen = Arc::new(AtomicUsize::new(0));
    let (first_tx, first_rx) = mpsc::channel();
    let flood_began = Instant::now();
    let drainer = drain_flood(fterm, Arc::clone(&stop), Arc::clone(&seen), first_tx);
    first_rx
        .recv_timeout(WAIT)
        .expect("the flood delivered no update");
    let flooded = run_state(&socket, &pin, &mut qterm, &observer, &q_probes, "flood");
    let flood_window_ms = flood_began.elapsed().as_millis() as u64;
    stop.store(true, Ordering::SeqCst);
    let (batches, rows) = drainer.join().unwrap();

    observer.close();
    end_session(
        local::connect(&socket).unwrap(),
        &pin,
        &quiet.session_id,
        || false,
    )
    .unwrap();
    end_session(
        local::connect(&socket).unwrap(),
        &pin,
        &flood.session_id,
        || false,
    )
    .unwrap();

    let report = json!({
        "harness": "crates/spaceport-rex-client/tests/flood_peer.rs",
        "server": fixture.scenario().line(),
        "transport": "unix socket in the fixture root (rx<pid>-<nanos>-<counter>)",
        "client": "the integration test process (spaceport-rex-client, test profile)",
        "flood": {
            "command": FLOOD_COMMAND.trim(),
            "batches": batches,
            "rows": rows,
            "window_ms": flood_window_ms,
        },
        "quiet_baseline": baseline,
        "during_flood": flooded,
    });
    eprintln!("FLOOD_PEER_JSON {report}");
    fixture.stop();
    assert!(batches > 0, "the flood delivered no painted update");
}

#[test]
#[ignore = "probe: does a live observer see a session created by another connection"]
fn probe_observer_events() {
    for (open_flood_terminal, type_keys) in
        [(false, false), (true, false), (true, true), (false, true)]
    {
        let mut fixture = RexFixture::new();
        fixture.start();
        let socket = fixture.socket();
        let pending = Arc::new(());
        let connection =
            device::connect_pending(&fixture.address(), Arc::downgrade(&pending)).unwrap();
        let pin = connection.pin.clone();
        drop(connection);
        let flood = create(&socket, &pin, "flood");
        let quiet = create(&socket, &pin, "quiet");
        let selection = Arc::new(());
        let (mut qterm, _q_probes) = open_terminal(
            &socket,
            &pin,
            &quiet.session_id,
            &quiet.block_id,
            &selection,
        );
        consume_restore(&mut qterm);
        let observer = Observer::open(&socket, &pin);
        let initial = observer.settle();
        let _fterm = if open_flood_terminal {
            let (mut fterm, _probes) = open_terminal(
                &socket,
                &pin,
                &flood.session_id,
                &flood.block_id,
                &selection,
            );
            consume_restore(&mut fterm);
            Some(fterm)
        } else {
            None
        };
        if type_keys {
            for _ in 0..33 {
                qterm
                    .input(&ClientPaneInputEvent::TextCommit(PROMPT.into()))
                    .unwrap();
                qterm.next(WAIT).unwrap();
            }
        }
        let mut drained = 0;
        while observer.settled.try_recv().is_ok() {
            drained += 1;
        }
        let _temp = create(&socket, &pin, "temp");
        let outcome = match observer.settled.recv_timeout(Duration::from_secs(5)) {
            Ok(n) => format!("settle {n}"),
            Err(e) => format!("no settle: {e:?}"),
        };
        eprintln!(
            "fterm={open_flood_terminal} keys={type_keys} initial={initial} drained={drained} after create: {outcome}"
        );
        observer.close();
        fixture.stop();
    }
}
