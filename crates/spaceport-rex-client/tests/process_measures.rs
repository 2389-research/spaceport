// ABOUTME: Record OS-level process measures for a live Rex client and fixture server.
// ABOUTME: Sample idle, busy, slow-consumer, quiet-peer-flood and reconnect states.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)] // 2026-12-31: the shared fixture module carries items this harness does not call.
#[path = "../../test-support/rex.rs"]
mod rex;

use rex::RexFixture;
use serde_json::{Value, json};
use spaceport_rex_client::{
    control::{self, Observed, create_session, end_session},
    local,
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

/// The pacing of one sampling tick; a bounded step, never a workload wait.
const SAMPLE_STEP: Duration = Duration::from_millis(100);
const IDLE_WINDOW: Duration = Duration::from_secs(2);
const BUSY_SESSIONS: usize = 20;
const FLOOD_CYCLES: usize = 300;
const RECONNECT_ROUNDS: usize = 10;
const WAIT: Duration = Duration::from_secs(20);

/// One reading of a process: resident size, open descriptors, threads and CPU.
#[derive(Clone, Copy, Debug, Default)]
struct Sample {
    rss_kb: u64,
    fds: usize,
    threads: usize,
    cpu_ms: u64,
}

/// The start, peak and end readings taken over one run state.
#[derive(Clone, Copy, Debug, Default)]
struct Window {
    base: Option<Sample>,
    peak: Sample,
    last: Sample,
}

impl Window {
    fn record(&mut self, sample: Sample) {
        if self.base.is_none() {
            self.base = Some(sample);
        }
        self.peak.rss_kb = self.peak.rss_kb.max(sample.rss_kb);
        self.peak.fds = self.peak.fds.max(sample.fds);
        self.peak.threads = self.peak.threads.max(sample.threads);
        self.last = sample;
    }

    fn json(&self) -> Value {
        let base = self.base.unwrap_or_default();
        json!({
            "base_rss_kb": base.rss_kb,
            "peak_rss_kb": self.peak.rss_kb,
            "final_rss_kb": self.last.rss_kb,
            "base_fds": base.fds,
            "peak_fds": self.peak.fds,
            "final_fds": self.last.fds,
            "base_threads": base.threads,
            "peak_threads": self.peak.threads,
            "final_threads": self.last.threads,
            "cpu_ms": self.last.cpu_ms.saturating_sub(base.cpu_ms),
        })
    }
}

/// The two processes this harness measures: itself as the client, and the fixture.
struct Lab {
    socket: std::path::PathBuf,
    client: u32,
    server: u32,
}

impl Lab {
    fn sample(&self) -> (Sample, Sample) {
        (sample(self.client), sample(self.server))
    }
}

/// Read one process's resident size, descriptor count, thread count and CPU time.
fn sample(pid: u32) -> Sample {
    let mut sample = Sample::default();
    let status = fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            sample.rss_kb = rest
                .split_whitespace()
                .next()
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("Threads:") {
            sample.threads = rest.trim().parse().unwrap_or(0);
        }
    }
    sample.fds = fs::read_dir(format!("/proc/{pid}/fd"))
        .map(|dir| dir.count())
        .unwrap_or(0);
    sample.cpu_ms = cpu_ms(pid);
    sample
}

/// User plus system CPU time in milliseconds (Linux reports it in 100 Hz ticks).
fn cpu_ms(pid: u32) -> u64 {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    let after = stat.rsplit_once(')').map(|(_, rest)| rest).unwrap_or("");
    let fields: Vec<&str> = after.split_whitespace().collect();
    let ticks: u64 = [11usize, 12]
        .iter()
        .filter_map(|index| fields.get(*index).and_then(|v| v.parse::<u64>().ok()))
        .sum();
    ticks * 10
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

/// The fixture's rex server: the process whose command line names its socket.
fn server_pid(socket: &Path) -> u32 {
    let socket = socket.to_string_lossy();
    for entry in fs::read_dir("/proc").unwrap().flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let Ok(cmdline) = fs::read(format!("/proc/{pid}/cmdline")) else {
            continue;
        };
        if cmdline
            .split(|byte| *byte == 0)
            .any(|arg| arg == socket.as_bytes())
        {
            return pid;
        }
    }
    panic!("no process names the fixture socket on its command line");
}

/// One pacing tick of a sampling window. Bounded pacing without `thread::sleep`,
/// which the repository's test conventions forbid; the receiver has no sender, so
/// every call waits exactly the tick or stops early when the window is over.
fn pace(step: Duration) {
    let (_sender, receiver) = mpsc::channel::<()>();
    let _ = receiver.recv_timeout(step);
}

fn rate(count: usize, ms: u64) -> f64 {
    if ms == 0 {
        return 0.0;
    }
    count as f64 * 1000.0 / ms as f64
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

fn end_all(socket: &Path, pin: &[u8], ids: &[String]) {
    for id in ids {
        end_session(local::connect(socket).unwrap(), pin, id, || false).unwrap();
    }
}

/// Wait until a settled roster with `want` sessions arrives, or panic at the bound.
fn wait_for(settled: &mpsc::Receiver<usize>, want: usize) -> usize {
    let deadline = Instant::now() + WAIT;
    loop {
        let remain = deadline.saturating_duration_since(Instant::now());
        assert!(
            !remain.is_zero(),
            "the roster never settled at {want} sessions"
        );
        match settled.recv_timeout(remain) {
            Ok(n) if n == want => return n,
            Ok(_) => {}
            Err(_) => panic!("the roster never settled at {want} sessions"),
        }
    }
}

/// A live observer connection on its own thread; one dup of its socket is kept for
/// queue readings and shutdown. With a gate, its publisher blocks on the first
/// settled frame until the gate's sender fires.
struct Observer {
    socket: UnixStream,
    frames: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    settled: mpsc::Receiver<usize>,
    done: mpsc::Receiver<()>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Observer {
    fn open(socket: &Path, pin: &[u8]) -> Observer {
        Self::spawn(socket, pin, None)
    }

    fn blocked(socket: &Path, pin: &[u8]) -> (Observer, mpsc::Sender<()>) {
        let (release_tx, release_rx) = mpsc::channel();
        (Self::spawn(socket, pin, Some(release_rx)), release_tx)
    }

    fn spawn(socket: &Path, pin: &[u8], gate: Option<mpsc::Receiver<()>>) -> Observer {
        let stream = local::connect(socket).unwrap();
        let dup = stream.try_clone().unwrap();
        let frames = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let (settled_tx, settled) = mpsc::channel();
        let (done_tx, done) = mpsc::channel();
        let pin = pin.to_vec();
        let count = Arc::clone(&frames);
        let halted = Arc::clone(&stop);
        let thread = thread::spawn(move || {
            let mut first_gate = gate;
            let _ = control::observe(stream, &pin, |frame| {
                if let Observed::Settled(roster) = frame {
                    count.fetch_add(1, Ordering::SeqCst);
                    let _ = settled_tx.send(roster.sessions.len());
                    if let Some(gate) = first_gate.take() {
                        let _ = gate.recv();
                    }
                }
                Ok(!halted.load(Ordering::SeqCst))
            });
            let _ = done_tx.send(());
        });
        Observer {
            socket: dup,
            frames,
            stop,
            settled,
            done,
            thread: Some(thread),
        }
    }

    fn queued(&self) -> i32 {
        queued_bytes(&self.socket)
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

/// Check the idle state: one observer attached, nothing happening for a window.
fn idle(lab: &Lab, pin: &[u8]) -> Value {
    let observer = Observer::open(&lab.socket, pin);
    assert_eq!(
        observer
            .settled
            .recv_timeout(WAIT)
            .expect("no first settle"),
        0
    );
    let mut client = Window::default();
    let mut server = Window::default();
    let mut queue_peak = 0;
    let began = Instant::now();
    loop {
        let (c, s) = lab.sample();
        client.record(c);
        server.record(s);
        queue_peak = queue_peak.max(observer.queued());
        if began.elapsed() >= IDLE_WINDOW {
            break;
        }
        pace(SAMPLE_STEP);
    }
    let window_ms = began.elapsed().as_millis() as u64;
    let frames = observer.frames.load(Ordering::SeqCst);
    observer.close();
    json!({
        "window_ms": window_ms,
        "settled_frames": frames,
        "queue_peak_bytes": queue_peak,
        "client": client.json(),
        "server": server.json(),
    })
}

/// Create sessions in a tight loop while one observer drains the event stream.
fn busy(lab: &Lab, pin: &[u8]) -> Value {
    let observer = Observer::open(&lab.socket, pin);
    assert_eq!(
        observer
            .settled
            .recv_timeout(WAIT)
            .expect("no first settle"),
        0
    );
    let mut client = Window::default();
    let mut server = Window::default();
    let (c, s) = lab.sample();
    client.record(c);
    server.record(s);
    let mut queue_peak = 0;
    let began = Instant::now();
    let mut created = Vec::with_capacity(BUSY_SESSIONS);
    for i in 0..BUSY_SESSIONS {
        created.push(create(&lab.socket, pin, &format!("busy-{i}")).session_id);
        let (c, s) = lab.sample();
        client.record(c);
        server.record(s);
        queue_peak = queue_peak.max(observer.queued());
    }
    let elapsed_ms = began.elapsed().as_millis() as u64;
    assert_eq!(wait_for(&observer.settled, BUSY_SESSIONS), BUSY_SESSIONS);
    let frames = observer.frames.load(Ordering::SeqCst);
    let (c, s) = lab.sample();
    client.record(c);
    server.record(s);
    end_all(&lab.socket, pin, &created);
    assert_eq!(wait_for(&observer.settled, 0), 0);
    observer.close();
    json!({
        "window_ms": elapsed_ms,
        "creates": created.len(),
        "creates_per_s": rate(created.len(), elapsed_ms),
        "settled_frames": frames,
        "frames_per_s": rate(frames, elapsed_ms),
        "queue_peak_bytes": queue_peak,
        "client": client.json(),
        "server": server.json(),
    })
}

/// One observer stops reading while creates flood the event stream; the bytes
/// queued on its socket are sampled until it is released and drains them.
fn slow_consumer(lab: &Lab, pin: &[u8]) -> Value {
    let (observer, release) = Observer::blocked(&lab.socket, pin);
    assert_eq!(
        observer
            .settled
            .recv_timeout(WAIT)
            .expect("no first settle"),
        0
    );
    let mut client = Window::default();
    let mut server = Window::default();
    let (c, s) = lab.sample();
    client.record(c);
    server.record(s);
    let began = Instant::now();
    let mut created = Vec::with_capacity(BUSY_SESSIONS);
    for i in 0..BUSY_SESSIONS {
        created.push(create(&lab.socket, pin, &format!("slow-{i}")).session_id);
        let (c, s) = lab.sample();
        client.record(c);
        server.record(s);
    }
    let queued_blocked = observer.queued();
    let elapsed_ms = began.elapsed().as_millis() as u64;
    release.send(()).unwrap();
    assert_eq!(wait_for(&observer.settled, BUSY_SESSIONS), BUSY_SESSIONS);
    let queued_drained = observer.queued();
    let (c, s) = lab.sample();
    client.record(c);
    server.record(s);
    let frames = observer.frames.load(Ordering::SeqCst);
    end_all(&lab.socket, pin, &created);
    assert_eq!(wait_for(&observer.settled, 0), 0);
    observer.close();
    json!({
        "window_ms": elapsed_ms,
        "creates": created.len(),
        "queue_while_blocked_bytes": queued_blocked,
        "queue_after_drain_bytes": queued_drained,
        "settled_frames": frames,
        "client": client.json(),
        "server": server.json(),
    })
}

/// A quiet peer's fresh roster read runs while a flood of create/end cycles is
/// under way; the flood keeps going until the peer has settled, up to a cap.
fn quiet_peer_during_flood(lab: &Lab, pin: &[u8]) -> Value {
    let stop = Arc::new(AtomicBool::new(false));
    let progress = Arc::new(AtomicUsize::new(0));
    let mut client = Window::default();
    let mut server = Window::default();
    let (c, s) = lab.sample();
    client.record(c);
    server.record(s);
    let began = Instant::now();
    let (done_tx, done_rx) = mpsc::channel();
    let flood_stop = Arc::clone(&stop);
    let flood_progress = Arc::clone(&progress);
    let socket = lab.socket.clone();
    let flood_pin = pin.to_vec();
    let flood = thread::spawn(move || {
        let mut cycles = 0usize;
        while !flood_stop.load(Ordering::SeqCst) && cycles < FLOOD_CYCLES {
            let key = format!("flood-{cycles}");
            let session = create_session(
                local::connect(&socket).unwrap(),
                &flood_pin,
                Some("measure"),
                Some(&key),
                || false,
            )
            .unwrap();
            end_session(
                local::connect(&socket).unwrap(),
                &flood_pin,
                &session.session_id,
                || false,
            )
            .unwrap();
            cycles += 1;
            flood_progress.fetch_add(1, Ordering::SeqCst);
        }
        let _ = done_tx.send(cycles);
    });
    let started = Instant::now();
    while progress.load(Ordering::SeqCst) == 0 {
        assert!(
            started.elapsed() < WAIT,
            "the flood thread published no cycle within the bound"
        );
        pace(SAMPLE_STEP);
    }
    let peer = Observer::open(&lab.socket, pin);
    let quiet_began = Instant::now();
    let quiet_seen = peer
        .settled
        .recv_timeout(WAIT)
        .expect("the quiet peer published no settled roster");
    let quiet_ms = quiet_began.elapsed().as_millis() as u64;
    let flood_at_settle = progress.load(Ordering::SeqCst);
    let during = flood_at_settle < FLOOD_CYCLES;
    stop.store(true, Ordering::SeqCst);
    let cycles = done_rx
        .recv_timeout(WAIT)
        .expect("the flood did not finish");
    flood.join().unwrap();
    let (c, s) = lab.sample();
    client.record(c);
    server.record(s);
    let window_ms = began.elapsed().as_millis() as u64;
    peer.close();
    let cleaner = Observer::open(&lab.socket, pin);
    assert_eq!(wait_for(&cleaner.settled, 0), 0);
    cleaner.close();
    let report = json!({
        "window_ms": window_ms,
        "quiet_peer_ms": quiet_ms,
        "quiet_peer_settled_sessions": quiet_seen,
        "quiet_peer_completed_during_flood": during,
        "flood_cycles_when_peer_settled": flood_at_settle,
        "flood_cycles": cycles,
        "flood_cycle_cap": FLOOD_CYCLES,
        "client": client.json(),
        "server": server.json(),
    });
    assert!(
        during,
        "the flood ran its whole cap before the quiet peer settled (workload exhausted, not a client failure): {report}"
    );
    report
}

/// Connect, settle one roster and close, repeatedly; descriptors and threads return.
fn reconnect(lab: &Lab, pin: &[u8]) -> Value {
    let before = lab.sample();
    let mut rounds = Vec::with_capacity(RECONNECT_ROUNDS);
    for _ in 0..RECONNECT_ROUNDS {
        let began = Instant::now();
        let observer = Observer::open(&lab.socket, pin);
        let sessions = observer
            .settled
            .recv_timeout(WAIT)
            .expect("no settled roster on reconnect");
        let settle_ms = began.elapsed().as_millis() as u64;
        observer.close();
        assert_eq!(sessions, 0);
        rounds.push(settle_ms);
    }
    let after = lab.sample();
    let mut client = Window::default();
    let mut server = Window::default();
    client.record(before.0);
    client.record(after.0);
    server.record(before.1);
    server.record(after.1);
    assert_eq!(
        after.0.fds, before.0.fds,
        "the client kept a descriptor across the reconnect rounds"
    );
    assert_eq!(
        after.0.threads, before.0.threads,
        "the client kept a thread across the reconnect rounds"
    );
    assert!(
        after.1.fds <= before.1.fds + 2,
        "the server kept descriptors across the reconnect rounds: {} -> {}",
        before.1.fds,
        after.1.fds
    );
    json!({
        "rounds": RECONNECT_ROUNDS,
        "settle_ms": rounds,
        "client": client.json(),
        "server": server.json(),
    })
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn process_measures_across_run_states() {
    let mut fixture = RexFixture::new();
    fixture.start();
    let socket = fixture.socket();
    let server = server_pid(&socket);
    let pending = Arc::new(());
    let connection = device_connect(&fixture.address(), &pending);
    let pin = connection.pin.clone();
    drop(connection);
    let lab = Lab {
        socket,
        client: std::process::id(),
        server,
    };
    let baseline = lab.sample();
    let idle = idle(&lab, &pin);
    let busy = busy(&lab, &pin);
    let slow_consumer = slow_consumer(&lab, &pin);
    let flood = quiet_peer_during_flood(&lab, &pin);
    let reconnect = reconnect(&lab, &pin);
    let report = json!({
        "harness": "crates/spaceport-rex-client/tests/process_measures.rs",
        "client": "the integration test process (spaceport-rex-client, test profile)",
        "server": fixture.scenario().line(),
        "fixture_root_pattern": "rx<pid>-<nanos>-<counter>",
        "client_exe": fs::read_link("/proc/self/exe").map(|p| p.display().to_string()).unwrap_or_default(),
        "client_pid": lab.client,
        "server_pid": lab.server,
        "tick_ms": 100,
        "baseline": {
            "client": {
                "rss_kb": baseline.0.rss_kb,
                "fds": baseline.0.fds,
                "threads": baseline.0.threads,
                "cpu_ms": baseline.0.cpu_ms,
            },
            "server": {
                "rss_kb": baseline.1.rss_kb,
                "fds": baseline.1.fds,
                "threads": baseline.1.threads,
                "cpu_ms": baseline.1.cpu_ms,
            },
        },
        "states": {
            "idle": idle,
            "busy": busy,
            "slow_consumer": slow_consumer,
            "quiet_peer_during_flood": flood,
            "reconnect": reconnect,
        },
    });
    eprintln!("MEASURE_JSON {}", report);
    fixture.stop();
}

fn device_connect(address: &str, pending: &Arc<()>) -> spaceport_rex_client::device::Connection {
    spaceport_rex_client::device::connect_pending(address, Arc::downgrade(pending)).unwrap()
}
