// ABOUTME: Samples a private Core's RSS, open descriptors, threads and CPU time.
// ABOUTME: Repeats attach, inspect and release rounds and reports before, peak and final.

use super::*;

/// Attach, inspect and release rounds on one connection. Enough that a route
/// or buffer left open per round would show as growth, few enough to run in
/// seconds.
const CYCLES: usize = 96;

/// Connections opened, used and dropped one after another at the same socket,
/// the way the app reconnects after the Core restarts.
const RECONNECTS: usize = 12;

/// Subscriptions held at once. The same count as the client's `MAX_IN_FLIGHT`
/// (`connection.rs`), but not the same resource: a stream leaves `pending` once
/// its answer arrives, so held routes never fill that budget.
const STREAMS: usize = 64;

/// Descriptors and threads the private Core may hold above its baseline once
/// every round released. A round that leaked its socket, attachment or
/// subscription would add one per round, well past this.
const SLACK: usize = 8;

/// One OS reading of the Core process.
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
    // or unreadable Core would be measured as holding no descriptor.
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

/// Reads the Core's resident size and cumulative CPU time, then its open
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
/// Core to returning to baseline.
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

/// A private Core running one fixture terminal, sampled by its own pid.
struct Fixture {
    sandbox: Sandbox,
    address: String,
    pid: u32,
}

impl Fixture {
    fn start() -> Self {
        let binary = std::env::var_os("HERDR_CORE_TEST_BINARY").expect("HERDR_CORE_TEST_BINARY");
        let mut sandbox = Sandbox::start(binary);
        let core = sandbox.connect();
        let pid = sandbox.spawned().id();
        let argv = ["sh".to_owned(), "-c".to_owned(), "sleep 60".to_owned()];
        let address = core
            .run(&Run {
                argv: &argv,
                ..Run::default()
            })
            .unwrap()
            .address;
        Self {
            sandbox,
            address,
            pid,
        }
    }

    fn core(&self) -> Core {
        self.sandbox.connect()
    }

    fn sample(&self) -> Sample {
        sample(self.pid)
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
#[ignore = "needs HERDR_CORE_TEST_BINARY"]
fn a_private_core_holds_no_growth_across_attach_and_inspection_cycles() {
    let fixture = Fixture::start();
    let core = fixture.core();
    // One round before the baseline, so a record or buffer created lazily on
    // first use is not counted as growth.
    round(&core, &fixture.address, fixture.pid);

    let baseline = fixture.sample();
    let started = Instant::now();
    let mut peak = baseline;
    let mut final_sample = baseline;
    let mut resident = Vec::with_capacity(CYCLES);
    for _ in 0..CYCLES {
        peak = peak.peak(round(&core, &fixture.address, fixture.pid));
        final_sample = fixture.sample();
        resident.push(final_sample.rss_kib);
        peak = peak.peak(final_sample);
    }
    let elapsed = started.elapsed();
    eprintln!("resident KiB after each of {CYCLES} rounds: {resident:?}");

    settle(
        &format!("{CYCLES} attach/inspect/release rounds"),
        baseline,
        peak,
        final_sample,
        elapsed,
    );
    assert_eq!(
        core.terminal_get(&fixture.address).unwrap().state,
        crate::wire::TerminalState::Live,
        "the fixture terminal outlives every detach"
    );
}

#[test]
#[ignore = "needs HERDR_CORE_TEST_BINARY"]
fn a_private_core_returns_to_baseline_across_reconnects() {
    let fixture = Fixture::start();
    // One connection before the baseline, for the same reason as one round.
    {
        let core = fixture.core();
        round(&core, &fixture.address, fixture.pid);
    }
    let baseline = fixture.sample();
    let started = Instant::now();
    let mut peak = baseline;
    let mut final_sample = baseline;
    for _ in 0..RECONNECTS {
        let core = fixture.core();
        peak = peak.peak(round(&core, &fixture.address, fixture.pid));
        drop(core);
        final_sample = fixture.sample();
        peak = peak.peak(final_sample);
    }
    let elapsed = started.elapsed();

    settle(
        &format!("{RECONNECTS} connect/attach/inspect/release/reconnect rounds"),
        baseline,
        peak,
        final_sample,
        elapsed,
    );
    assert_eq!(
        fixture.core().terminal_get(&fixture.address).unwrap().state,
        crate::wire::TerminalState::Live,
        "the fixture terminal outlives every disconnect"
    );
}

#[test]
#[ignore = "needs HERDR_CORE_TEST_BINARY"]
fn a_private_core_holds_sixty_four_subscription_streams() {
    let fixture = Fixture::start();
    let core = fixture.core();
    // One subscription before the baseline, for the same reason as one round.
    drop(core.subscribe().unwrap());

    let baseline = fixture.sample();
    let started = Instant::now();
    let subscriptions: Vec<_> = (0..STREAMS).map(|_| core.subscribe().unwrap()).collect();
    let full = fixture.sample();
    for subscription in &subscriptions {
        assert_eq!(subscription.terminals.len(), 1);
    }
    drop(subscriptions);
    let final_sample = fixture.sample();
    let elapsed = started.elapsed();

    settle(
        &format!("{STREAMS} subscriptions open at once, then released"),
        baseline,
        baseline.peak(full),
        final_sample,
        elapsed,
    );
    assert_eq!(core.list(false).unwrap().terminals.len(), 1);
}

/// One attach, inspect and release round: an attachment, a subscription, a
/// listing and a stored document read, sampled while all of them are open,
/// then released.
fn round(core: &Core, address: &str, pid: u32) -> Sample {
    let attachment = core
        .attach(&Attach {
            cols: 80,
            rows: 24,
            terminal: address,
            ..Attach::default()
        })
        .unwrap();
    let subscription = core.subscribe().unwrap();
    assert_eq!(core.list(false).unwrap().terminals.len(), 1);
    assert_eq!(core.doc_get("herdr-ui-live", None).unwrap().version, 0);
    let open = sample(pid);
    drop(attachment);
    drop(subscription);
    open
}
