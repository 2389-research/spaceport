// ABOUTME: Checks the login gate: how many sign-ins run at once, and when the
// ABOUTME: budget of a command that waited for one starts. Gate files hold logins.
use super::*;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::mpsc,
};

/// How long a test waits for a decision or an answer that should arrive at
/// once. Only a stuck run reaches it.
const TIMEOUT: Duration = Duration::from_secs(10);

/// A registry on a clock the test moves, whose gate decisions arrive on a
/// channel, and whose stand-in `ssh` logs in only once the test opens a host's
/// gate file. Opening every gate when the bench drops is also the way out of a
/// run that failed half way and left a login blocked.
struct Bench {
    registry: Arc<Registry>,
    clock: FakeClock,
    events: mpsc::Receiver<Event>,
    seen: Seen,
    targets: Vec<String>,
    dir: PathBuf,
}

/// Every gate decision a test has received, oldest first.
#[derive(Default)]
struct Seen {
    started: Vec<Key>,
    queued: Vec<Key>,
    ended: Vec<Key>,
}

/// A command running on its own thread; its answer arrives on the channel.
struct Running(mpsc::Receiver<Option<Channel>>);

impl Running {
    /// The command's answer, failing the run rather than waiting forever.
    fn channel(self) -> Option<Channel> {
        self.0
            .recv_timeout(TIMEOUT)
            .unwrap_or_else(|_| panic!("no answer in {TIMEOUT:?}"))
    }
}

/// A clock that only moves when the test says, so a login's budget runs out
/// without waiting for it.
#[derive(Clone)]
struct FakeClock {
    base: Instant,
    /// Microseconds after `base`.
    offset: Arc<AtomicU64>,
}

impl FakeClock {
    fn new() -> Self {
        Self {
            base: Instant::now(),
            offset: Arc::new(AtomicU64::new(0)),
        }
    }

    fn now(&self) -> Instant {
        self.base + Duration::from_micros(self.offset.load(Ordering::SeqCst))
    }

    /// Moves the clock `by` further than it now shows.
    fn advance(&self, by: Duration) {
        let micros = u64::try_from(by.as_micros()).unwrap_or(u64::MAX);
        self.offset.fetch_add(micros, Ordering::SeqCst);
    }

    fn clock(&self) -> Clock {
        let clock = self.clone();
        Clock(Arc::new(move || clock.now()))
    }
}

impl Bench {
    fn new(name: &str, targets: &[&str]) -> Self {
        let dir =
            std::env::temp_dir().join(format!("herdr-mux-logins-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let clock = FakeClock::new();
        let (events, receiver) = mpsc::channel();
        let mut registry = Registry::with_clock(gate_program(&dir), IDLE, clock.clock());
        match Arc::get_mut(&mut registry) {
            Some(registry) => registry.events = Some(events),
            // Nothing else holds it: it was made a line ago.
            None => unreachable!("a fresh registry is not shared"),
        }
        Self {
            registry,
            clock,
            events: receiver,
            seen: Seen::default(),
            targets: targets.iter().map(|target| (*target).to_owned()).collect(),
            dir,
        }
    }

    /// Runs one command for `target`, with `budget` of its own from now.
    fn open(&self, target: &str, budget: Duration) -> Running {
        let registry = self.registry.clone();
        let target = target.to_owned();
        let deadline = self.clock.now() + budget;
        let (answer, waiting) = mpsc::channel();
        thread::spawn(move || {
            let channel = registry.open(&target, Lane::Quick, deadline, || false);
            let _ = answer.send(channel);
        });
        Running(waiting)
    }

    /// Waits until every decision it has received satisfies `ready`, taking
    /// one decision at a time into `seen`.
    fn until(&mut self, mut ready: impl FnMut(&Seen) -> bool) {
        while !ready(&self.seen) {
            match self.next() {
                Event::Started(key) => self.seen.started.push(key),
                Event::Queued(key) => self.seen.queued.push(key),
                Event::Ended(key) => self.seen.ended.push(key),
            }
        }
    }

    /// The next gate decision.
    fn next(&self) -> Event {
        self.events
            .recv_timeout(TIMEOUT)
            .unwrap_or_else(|_| panic!("no gate decision in {TIMEOUT:?}"))
    }

    /// Lets `target`'s login become ready.
    fn release(&self, target: &str) {
        fs::write(self.dir.join(format!("gate-{target}")), b"").unwrap();
    }

    fn release_all(&self) {
        for target in &self.targets {
            self.release(target);
        }
    }

    /// Every line the stand-in `ssh` wrote, in the order it wrote them.
    fn logged(&self) -> Vec<(String, String)> {
        fs::read_to_string(self.dir.join("log"))
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.rsplit_once(' '))
            .map(|(target, phase)| (target.to_owned(), phase.to_owned()))
            .collect()
    }

    /// The targets whose login started, in order.
    fn begun(&self) -> Vec<String> {
        self.logged()
            .into_iter()
            .filter_map(|(target, phase)| (phase == "begin").then_some(target))
            .collect()
    }

    /// The most logins that ran at once, as this process's stand-in `ssh` saw
    /// them: one runs from its `begin` line until its socket appears.
    fn most_at_once(&self) -> usize {
        let mut running = 0usize;
        let mut most = 0;
        for (_, phase) in self.logged() {
            if phase == "begin" {
                running += 1;
                most = most.max(running);
            } else {
                running = running.saturating_sub(1);
            }
        }
        most
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        self.release_all();
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// A stand-in for `ssh` that logs when a login starts and when it is ready,
/// waiting for its host's gate file in between, so the test decides which
/// logins run. Readiness is the control socket appearing, as for a real
/// master. A host whose name starts `fail` refuses instead of logging in.
fn gate_program(dir: &Path) -> PathBuf {
    let program = dir.join("ssh");
    fs::write(
        &program,
        format!(
            r#"#!/bin/sh
case $1 in
    -O) exit 255;;
    -G) exit 0;;
esac
for arg; do
    case $arg in ControlPath=*) socket=${{arg#ControlPath=}};; esac
    target=$arg
done
echo "$target begin" >> '{dir}/log'
case $target in fail*) exit 255;; esac
while [ ! -e '{dir}/gate-'"$target" ]; do sleep 0.01; done
echo "$target ready" >> '{dir}/log'
: > "$socket"
exec sleep 30
"#,
            dir = dir.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
    program
}

#[test]
fn at_most_four_logins_run_at_once() {
    let targets = ["h0", "h1", "h2", "h3", "h4", "h5", "h6", "h7"];
    let mut bench = Bench::new("four", &targets);
    let commands: Vec<Running> = targets
        .iter()
        .map(|target| bench.open(target, TIMEOUT))
        .collect();
    // Four logins run and the other four commands wait for a slot, so no fifth
    // login starts while none of the four has ended.
    bench.until(|seen| seen.started.len() == MAX_LOGINS && seen.queued.len() == MAX_LOGINS);
    assert_eq!(bench.registry.logins(), MAX_LOGINS);
    // A slot frees and exactly one waiting command takes it.
    bench.release(&bench.seen.started[0].0);
    bench.until(|seen| seen.started.len() == MAX_LOGINS + 1);
    let fifth = &bench.seen.started[MAX_LOGINS].0;
    assert!(
        !bench.seen.started[..MAX_LOGINS]
            .iter()
            .any(|key| &key.0 == fifth),
        "{fifth} was already logging in"
    );
    assert_eq!(bench.registry.logins(), MAX_LOGINS);
    // The rest of the queue drains as their slots free.
    bench.release_all();
    let channels: Vec<Option<Channel>> = commands.into_iter().map(Running::channel).collect();
    assert!(channels.iter().all(Option::is_some));
    assert_eq!(bench.begun().len(), targets.len());
    let most = bench.most_at_once();
    assert!(most <= MAX_LOGINS, "{most} logins ran at once");
    assert_eq!(bench.registry.logins(), 0);
}

#[test]
fn a_queued_login_gets_its_budget_from_admission() {
    let mut bench = Bench::new("admission", &["h0", "h1", "h2", "h3", "late"]);
    let gated: Vec<Running> = ["h0", "h1", "h2", "h3"]
        .iter()
        .map(|target| bench.open(target, TIMEOUT))
        .collect();
    bench.until(|seen| seen.started.len() == MAX_LOGINS);
    // The fifth command's own two seconds cover only its wait for a slot.
    let late = bench.open("late", Duration::from_secs(2));
    bench.until(|seen| seen.queued.len() == 1);
    assert_eq!(bench.seen.queued[0].0, "late");
    // A slot frees a second in, and its login's budget starts there.
    bench.clock.advance(Duration::from_secs(1));
    bench.release("h0");
    bench.until(|seen| seen.started.len() == MAX_LOGINS + 1);
    assert_eq!(bench.seen.started[MAX_LOGINS].0, "late");
    // Eight seconds past the command's own deadline, with its login still
    // starting: a budget measured from the request would give up here.
    bench.clock.advance(Duration::from_secs(9));
    bench.registry.poke();
    bench.release_all();
    let late = late.channel();
    for command in gated {
        assert!(command.channel().is_some());
    }
    assert!(
        late.is_some(),
        "the login kept the budget it was admitted with"
    );
}

#[test]
fn a_queued_command_gives_up_at_its_own_deadline() {
    let mut bench = Bench::new("own-deadline", &["h0", "h1", "h2", "h3", "extra"]);
    let gated: Vec<Running> = ["h0", "h1", "h2", "h3"]
        .iter()
        .map(|target| bench.open(target, TIMEOUT))
        .collect();
    bench.until(|seen| seen.started.len() == MAX_LOGINS);
    let extra = bench.open("extra", Duration::from_secs(1));
    bench.until(|seen| seen.queued.len() == 1);
    // No slot frees, so its own second runs out and it connects directly.
    bench.clock.advance(Duration::from_secs(2));
    bench.registry.poke();
    assert!(extra.channel().is_none());
    // The four logins still hold their slots, and it started none.
    assert_eq!(bench.registry.logins(), MAX_LOGINS);
    assert!(!bench.begun().iter().any(|target| target == "extra"));
    bench.release_all();
    for command in gated {
        assert!(command.channel().is_some());
    }
}

#[test]
fn a_failed_login_hands_its_slot_back() {
    let mut bench = Bench::new("failed", &["h0", "h1", "h2", "fail", "h4"]);
    let commands: Vec<Running> = ["h0", "h1", "h2", "fail"]
        .iter()
        .map(|target| bench.open(target, TIMEOUT))
        .collect();
    bench.until(|seen| seen.started.len() == MAX_LOGINS && seen.ended.len() == 1);
    // The refused login ended at once and gave its slot back. The slot's
    // counter drops when the login's process is reaped, which can lag the
    // ended event on a loaded machine, so wait for the count itself.
    assert_eq!(bench.seen.ended[0].0, "fail");
    wait_until(|| bench.registry.logins() == MAX_LOGINS - 1);
    // The next command takes it with no other login let go.
    let fifth = bench.open("h4", TIMEOUT);
    bench.until(|seen| seen.started.len() == MAX_LOGINS + 1);
    assert_eq!(bench.seen.started[MAX_LOGINS].0, "h4");
    assert_eq!(bench.registry.logins(), MAX_LOGINS);
    bench.release_all();
    let mut channels: Vec<Option<Channel>> = commands.into_iter().map(Running::channel).collect();
    channels.push(fifth.channel());
    // The refused host has no master; every other command shares one.
    assert_eq!(
        channels.iter().filter(|channel| channel.is_some()).count(),
        4
    );
    assert_eq!(bench.registry.logins(), 0);
}

#[test]
fn a_targets_waiting_commands_share_one_login_slot() {
    let mut bench = Bench::new("shared-slot", &["devbox"]);
    let commands: Vec<Running> = (0..3).map(|_| bench.open("devbox", TIMEOUT)).collect();
    // The first command's login holds the key's one slot; the others wait on
    // that login rather than for a slot of their own.
    bench.until(|seen| seen.started.len() == 1);
    assert_eq!(bench.registry.logins(), 1);
    bench.release_all();
    let channels: Vec<Channel> = commands
        .into_iter()
        .map(|command| command.channel().unwrap())
        .collect();
    assert_eq!(bench.begun(), ["devbox"]);
    assert!(
        channels
            .iter()
            .all(|channel| channel.socket == channels[0].socket)
    );
    assert_eq!(bench.registry.logins(), 0);
}
