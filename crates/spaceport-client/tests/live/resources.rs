// ABOUTME: Samples a private Herdr 1 daemon's RSS, open descriptors, threads and CPU time.
// ABOUTME: Repeats attach, inspect and detach rounds and reports before, peak and final.

use super::*;
use spaceport_client::scrollback::{CopySearchParams, SearchDirection, TextPoint};
use std::process::{Command, Stdio};

/// Attach, inspect and detach rounds, each on its own connection: gen1 attaches
/// a surface when a client connects and detaches it when that client goes.
/// Enough that a surface, subscription or buffer left behind per round would
/// show as growth, few enough to run in seconds.
const CYCLES: usize = 96;

/// Clients attached at once. A chosen stress count, not a client bound: gen1
/// has no subscription budget the way the Core client has `MAX_IN_FLIGHT`.
const CLIENTS: usize = 16;

/// Panes added to the fixture session, one per tab, to measure what a session
/// with more metadata costs the daemon. Not a bound either; gen1's snapshot
/// carries every workspace, tab and pane, with no paging.
const TABS: usize = 16;

/// Descriptors and threads the private daemon may hold above its baseline once
/// every round released. A round that leaked its socket, surface or pty would
/// add one per round, well past this.
const SLACK: usize = 8;

/// How often a bounded wait re-reads the daemon while its closed panes reap.
const SETTLE_POLL: Duration = Duration::from_millis(50);

/// How long the daemon may take to reap what a scenario released. A closed
/// pane's thread lingers a few seconds before it goes; past this it is not
/// coming back, so the reading is retained, not settling.
const SETTLE_DEADLINE: Duration = Duration::from_secs(60);

/// One OS reading of the daemon process.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Sample {
    rss_kib: u64,
    descriptors: usize,
    threads: usize,
    cpu: Duration,
}

impl Sample {
    fn peak(self, other: Self) -> Self {
        Self {
            rss_kib: self.rss_kib.max(other.rss_kib),
            descriptors: self.descriptors.max(other.descriptors),
            threads: self.threads.max(other.threads),
            cpu: self.cpu.max(other.cpu),
        }
    }
}

/// A `ps -o time=` reading: `[[days-]hours:]minutes:seconds[.fraction]`, as
/// macOS and Linux print it.
fn cpu_time(text: &str) -> Duration {
    let (days, rest) = match text.split_once('-') {
        Some((days, rest)) => (days.parse::<u64>().unwrap(), rest),
        None => (0, text),
    };
    let parts = rest
        .split(':')
        .map(|part| part.parse::<f64>().unwrap())
        .collect::<Vec<_>>();
    let seconds = match parts[..] {
        [seconds] => seconds,
        [minutes, seconds] => minutes * 60. + seconds,
        [hours, minutes, seconds] => hours * 3600. + minutes * 60. + seconds,
        _ => panic!("unexpected `ps -o time=` value {text:?}"),
    };
    Duration::from_secs(days * 86_400) + Duration::from_secs_f64(seconds)
}

/// The descriptors `lsof` lists for `pid`. `-F f` prints one `f` line per open
/// file and no header, so counting those counts what the process holds.
#[cfg(target_os = "macos")]
fn descriptors(pid: u32) -> usize {
    let output = Command::new("lsof")
        .args(["-p", &pid.to_string(), "-F", "f"])
        .stderr(Stdio::null())
        .output()
        .unwrap();
    // `lsof` exits non-zero when it cannot read the pid; without this an exited
    // or unreadable daemon would be measured as holding no descriptor.
    assert!(
        output.status.success(),
        "lsof could not read pid {pid}: {}",
        output.status
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| line.starts_with('f'))
        .count()
}

#[cfg(target_os = "linux")]
fn descriptors(pid: u32) -> usize {
    std::fs::read_dir(format!("/proc/{pid}/fd"))
        .unwrap()
        .count()
}

/// The threads `ps -M` lists below its header line.
#[cfg(target_os = "macos")]
fn threads(pid: u32) -> usize {
    let output = Command::new("ps")
        .args(["-M", "-p", &pid.to_string()])
        .stderr(Stdio::null())
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout).lines().count() - 1
}

#[cfg(target_os = "linux")]
fn threads(pid: u32) -> usize {
    std::fs::read_dir(format!("/proc/{pid}/task"))
        .unwrap()
        .count()
}

/// Reads the daemon's resident size and cumulative CPU time, then its open
/// descriptors and threads.
fn sample(pid: u32) -> Sample {
    let output = Command::new("ps")
        .args(["-o", "rss=", "-o", "time=", "-p", &pid.to_string()])
        .stderr(Stdio::null())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    let mut fields = text.split_whitespace();
    Sample {
        rss_kib: fields.next().unwrap().parse().unwrap(),
        descriptors: descriptors(pid),
        threads: threads(pid),
        cpu: cpu_time(fields.next().unwrap()),
    }
}

/// Prints the measurement so a run records its own numbers, and holds the
/// daemon to returning to baseline.
fn settle(what: &str, baseline: Sample, peak: Sample, final_sample: Sample, elapsed: Duration) {
    let used = final_sample.cpu.saturating_sub(baseline.cpu);
    eprintln!(
        "{what} in {elapsed:?}\n  \
         baseline: {} KiB RSS, {} descriptors, {} threads, {:?} CPU\n  \
         peak:     {} KiB RSS, {} descriptors, {} threads, {:?} CPU\n  \
         final:    {} KiB RSS, {} descriptors, {} threads, {:?} CPU\n  \
         used:     {:?} CPU ({:.2}% of one core)",
        baseline.rss_kib,
        baseline.descriptors,
        baseline.threads,
        baseline.cpu,
        peak.rss_kib,
        peak.descriptors,
        peak.threads,
        peak.cpu,
        final_sample.rss_kib,
        final_sample.descriptors,
        final_sample.threads,
        final_sample.cpu,
        used,
        used.as_secs_f64() / elapsed.as_secs_f64() * 100.,
    );
    assert!(
        final_sample.descriptors <= baseline.descriptors + SLACK,
        "descriptors grew from {} to {} after {what}",
        baseline.descriptors,
        final_sample.descriptors
    );
    assert!(
        final_sample.threads <= baseline.threads + SLACK,
        "threads grew from {} to {} after {what}",
        baseline.threads,
        final_sample.threads
    );
}

/// Waits for the daemon to come back to `baseline` after a scenario released
/// everything, and returns its reading then: descriptors within [`SLACK`] and
/// no more threads than before. A released client's or pane's thread is reaped
/// a few seconds later, so an immediate reading would count a reap that is
/// still coming as retention.
fn settled(pid: u32, baseline: Sample) -> Sample {
    let deadline = Instant::now() + SETTLE_DEADLINE;
    loop {
        let reading = sample(pid);
        if reading.descriptors <= baseline.descriptors + SLACK
            && reading.threads <= baseline.threads
        {
            return reading;
        }
        assert!(
            Instant::now() < deadline,
            "the daemon never returned to baseline: {reading:?} against {baseline:?}"
        );
        thread::sleep(SETTLE_POLL);
    }
}

/// A private daemon with its first session, sampled by its own pid.
struct Fixture {
    daemon: Daemon,
    pid: u32,
}

impl Fixture {
    fn start() -> Self {
        let daemon = Daemon::start();
        let pid = daemon.child.as_ref().unwrap().id();
        Self { daemon, pid }
    }

    fn sample(&self) -> Sample {
        sample(self.pid)
    }

    /// The baseline every scenario settles back to: one warm-up round, so a
    /// surface, buffer or thread created lazily on first attach is not growth
    /// later.
    fn warm(&mut self) -> Sample {
        round(&self.daemon, self.pid);
        self.sample()
    }
}

#[test]
fn ps_cpu_time_reads_minutes_seconds_and_days() {
    assert_eq!(cpu_time("0:00.00"), Duration::ZERO);
    assert_eq!(cpu_time("0:01.50"), Duration::from_millis(1_500));
    assert_eq!(cpu_time("12:34"), Duration::from_secs(754));
    assert_eq!(cpu_time("1:00:00"), Duration::from_secs(3_600));
    assert_eq!(
        cpu_time("2-01:00:00"),
        Duration::from_secs(2 * 86_400 + 3_600)
    );
}

#[test]
#[ignore = "requires explicit HERDR_TEST_BINARY; spawns an isolated live daemon"]
fn a_private_daemon_holds_no_growth_across_attach_cycles() {
    let mut fixture = Fixture::start();
    let baseline = fixture.warm();
    let started = Instant::now();
    let mut peak = baseline;
    let mut resident = Vec::with_capacity(CYCLES);
    for _ in 0..CYCLES {
        peak = peak.peak(round(&fixture.daemon, fixture.pid));
        let released = fixture.sample();
        resident.push(released.rss_kib);
        peak = peak.peak(released);
    }
    let final_sample = settled(fixture.pid, baseline);
    let elapsed = started.elapsed();
    eprintln!("resident KiB after each of {CYCLES} rounds: {resident:?}");

    settle(
        &format!("{CYCLES} attach/inspect/detach rounds"),
        baseline,
        peak,
        final_sample,
        elapsed,
    );
    let attached = Session::open(&fixture.daemon);
    assert!(
        attached
            .snapshot
            .as_ref()
            .unwrap()
            .focused_pane_id
            .is_some(),
        "the fixture session outlives every detach"
    );
}

#[test]
#[ignore = "requires explicit HERDR_TEST_BINARY; spawns an isolated live daemon"]
fn a_private_daemon_returns_to_baseline_with_attached_clients() {
    let mut fixture = Fixture::start();
    let baseline = fixture.warm();
    let started = Instant::now();
    let sessions: Vec<Session> = (0..CLIENTS)
        .map(|_| Session::open(&fixture.daemon))
        .collect();
    let attached = fixture.sample();
    let boot = sessions[0].snapshot.as_ref().unwrap().boot_id.clone();
    for session in &sessions {
        assert_eq!(
            session.snapshot.as_ref().unwrap().boot_id,
            boot,
            "every attached client sees the one daemon's boot"
        );
    }
    for session in sessions {
        session.detach();
    }
    let final_sample = settled(fixture.pid, baseline);
    let elapsed = started.elapsed();

    settle(
        &format!("{CLIENTS} clients attached at once, then released"),
        baseline,
        baseline.peak(attached),
        final_sample,
        elapsed,
    );
    assert!(
        Session::open(&fixture.daemon)
            .snapshot
            .as_ref()
            .unwrap()
            .focused_pane_id
            .is_some()
    );
}

#[test]
#[ignore = "requires explicit HERDR_TEST_BINARY; spawns an isolated live daemon"]
fn a_private_daemon_releases_pane_metadata() {
    let mut fixture = Fixture::start();
    let baseline = fixture.warm();

    let mut session = Session::open(&fixture.daemon);
    let started = Instant::now();
    let boot = session.snapshot.as_ref().unwrap().boot_id.clone();
    let workspace = session
        .snapshot
        .as_ref()
        .unwrap()
        .focused_workspace_id
        .clone()
        .unwrap();
    let mut created = Vec::with_capacity(TABS);
    for index in 0..TABS {
        let id = session
            .client
            .handle
            .request(
                &boot,
                Method::TabCreate,
                json!({
                    "workspace_id": workspace,
                    "cwd": fixture.daemon.sandbox.dir,
                    "focus": false,
                    "label": format!("measure-{index}"),
                }),
            )
            .unwrap();
        let result = session.response(id);
        created.push(result["tab"]["tab_id"].as_str().unwrap().to_owned());
    }
    // Every tab's pane is in the snapshot before the daemon is sampled, so the
    // reading covers their ptys and metadata, not whatever arrived first.
    wait_for_tabs(&mut session, TABS + 1);
    assert_eq!(
        session.snapshot.as_ref().unwrap().panes.len(),
        TABS + 1,
        "one snapshot carries every created pane"
    );
    let grown = fixture.sample();

    for tab in created {
        let id = session
            .client
            .handle
            .request(&boot, Method::TabClose, json!({ "tab_id": tab }))
            .unwrap();
        session.response(id);
    }
    wait_for_tabs(&mut session, 1);
    assert_eq!(session.snapshot.as_ref().unwrap().panes.len(), 1);
    // Sampled with no client attached, like the other scenarios' final
    // reading, so a connection thread is not counted as pane retention.
    session.detach();
    let final_sample = settled(fixture.pid, baseline);
    let elapsed = started.elapsed();

    settle(
        &format!("{TABS} panes added to one session, then closed"),
        baseline,
        grown,
        final_sample,
        elapsed,
    );
}

/// One attach, inspect and detach round on its own connection: the surface
/// gen1 attaches at connect, one bounded read-only search of the focused
/// pane's terminal, sampled while both are open, then the connection dropped.
fn round(daemon: &Daemon, pid: u32) -> Sample {
    let mut session = Session::open(daemon);
    let boot = session.snapshot.as_ref().unwrap().boot_id.clone();
    let pane = session
        .surface
        .as_ref()
        .unwrap()
        .panes
        .iter()
        .find(|pane| pane.focused)
        .or_else(|| session.surface.as_ref().unwrap().panes.first())
        .unwrap()
        .pane_id
        .clone();
    let found = bounded_search(&mut session, &boot, &pane);
    assert_eq!(found["pane_id"], pane.as_str());
    assert!(
        found["matches"]
            .as_array()
            .is_some_and(|window| !window.is_empty()),
        "the bounded search returned a match window: {found}"
    );
    let open = sample(pid);
    session.detach();
    open
}

/// Runs the read-only search the daemon answers from its own terminal: a
/// bounded window of matches plus the total it counted, never the pane's
/// history. A pane still being written answers `stale_content`, so the search
/// asks again against the newer settled revision, as copy mode does.
fn bounded_search(session: &mut Session, boot: &str, pane: &str) -> Value {
    let deadline = Instant::now() + TIMEOUT;
    let mut asked = None;
    loop {
        let revision = pane_revision(session, pane);
        if spaceport_client::scrollback::content_settled(revision) && asked != Some(revision) {
            asked = Some(revision);
            let id = session
                .client
                .handle
                .copy_search(
                    boot,
                    &CopySearchParams {
                        pane_id: pane.to_owned(),
                        query: "LIVE".to_owned(),
                        direction: SearchDirection::Backward,
                        cursor: TextPoint { row: 0, col: 0 },
                        content_revision: revision,
                        previous: None,
                    },
                )
                .unwrap();
            let response = session.response_value(id);
            let found = response.get("error").is_none()
                && response["result"]["matches"]
                    .as_array()
                    .is_some_and(|window| !window.is_empty());
            if found {
                return response["result"].clone();
            }
            // A pane the daemon calls stale, or one still painting its prompt,
            // answers without a match. Ask again once its content moves on.
            match response.get("error") {
                None => {}
                Some(error)
                    if error.get("code").and_then(Value::as_str) == Some("stale_content") => {}
                Some(_) => panic!("{response}"),
            }
        }
        assert!(
            Instant::now() < deadline,
            "the fixture prompt never became searchable"
        );
        session.until("newer pane content", |event| {
            matches!(event, ClientEvent::Surface(surface)
                if pane_revision_in(surface, pane) != revision)
        });
    }
}

/// Waits until the snapshot this session holds lists `count` tabs. The last
/// response's event loop may already have stored that snapshot, so a wait for
/// a further event would never end.
fn wait_for_tabs(session: &mut Session, count: usize) {
    if session.snapshot.as_ref().unwrap().tabs.len() == count {
        return;
    }
    session.until(
        "expected tab count",
        |event| matches!(event, ClientEvent::Snapshot(snapshot) if snapshot.tabs.len() == count),
    );
}

fn pane_revision(session: &Session, pane: &str) -> u64 {
    pane_revision_in(session.surface.as_ref().unwrap(), pane)
}

fn pane_revision_in(surface: &PaneSurfaceFrame, pane: &str) -> u64 {
    surface
        .panes
        .iter()
        .find(|open| open.pane_id == pane)
        .unwrap()
        .content_revision
}
