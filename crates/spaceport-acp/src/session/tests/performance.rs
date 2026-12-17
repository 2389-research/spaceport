//! What the conversation's busiest paths cost, measured on the deterministic
//! harness with no socket, process or clock wait.
//!
//! The `PERF` lines these tests print are the numbers C7c records in
//! `docs/spaceport/evidence/acp-c7c-perf.md` and the budgets C0c records in
//! `docs/spaceport/evidence/acp-c0c-baseline.md`; the shapes match
//! `crates/spaceport-gpui/src/performance.rs`, which reports the native frame
//! costs. A run only reports unless a budget is given, exactly as the native
//! benchmark reads `HERDR_PERF_P95_MS`, so ordinary CI enters no wall-clock
//! gate and `just test-chat-perf` asserts the recorded budgets.
use super::*;
use spaceport_chat_protocol::encode_frame;
use std::time::{Duration, Instant};

/// The updates one measured turn streams: the top of the range C7c covers, so
/// each measured projection carries the longest transcript a turn builds.
const LONG_TURN: usize = 2000;

/// The changes a flood sends: far more than the room the client behind holds,
/// so the session gives its connection up instead of buffering for it.
const FLOOD: usize = 400;

/// The room the client behind is given, in undelivered messages.
const BEHIND: usize = 4;

/// The room a GUI link gives its receiver (`spaceport_chat_core::MAX_EVENTS`),
/// so a catch-up of `AWAY` changes fits as the program writes it.
const CATCH_UP: usize = spaceport_chat_core::MAX_EVENTS;

/// The changes the agent streams while the client is away, inside `CATCH_UP`
/// so the replay of them arrives whole.
const AWAY: usize = 512;

/// Commands one measured round trip repeats, inside `MAX_QUEUED` prompts so
/// no prompt waits for a turn that never ends.
const ROUND_TRIPS: usize = 32;

/// The budget knobs this suite reads, named as the recorded budgets in
/// `docs/spaceport/evidence/acp-c0c-baseline.md` and `just test-chat-perf`
/// pass them. The variable names are the public surface; the values are not,
/// because a value is one machine's, and the note records what this one ran.
const UPDATE_BUDGET: &str = "SPACEPORT_ACP_PERF_UPDATE_US";
const RECONNECT_BUDGET: &str = "SPACEPORT_ACP_PERF_RECONNECT_US";
const COMMAND_BUDGET: &str = "SPACEPORT_ACP_PERF_COMMAND_US";
const SNAPSHOT_BYTES_BUDGET: &str = "SPACEPORT_ACP_PERF_SNAPSHOT_BYTES";

/// One path's samples, in microseconds, in the order they were taken.
struct Samples {
    label: &'static str,
    micros: Vec<f64>,
}

impl Samples {
    fn new(label: &'static str) -> Self {
        Self {
            label,
            micros: Vec::with_capacity(LONG_TURN),
        }
    }

    fn push(&mut self, elapsed: Duration) {
        self.micros.push(micros(elapsed));
    }

    /// Prints one line per path and answers the p95, which is the number a
    /// budget is compared with.
    fn report(&mut self) -> f64 {
        assert!(!self.micros.is_empty(), "{} measured nothing", self.label);
        self.micros.sort_by(f64::total_cmp);
        let at = |percent: usize| {
            self.micros[(self.micros.len() * percent)
                .div_ceil(100)
                .saturating_sub(1)]
        };
        let total: f64 = self.micros.iter().sum();
        let p95 = at(95);
        eprintln!(
            "PERF {} n={} us p50={:.1} p95={p95:.1} max={:.1} total={total:.1}",
            self.label,
            self.micros.len(),
            at(50),
            self.micros[self.micros.len() - 1],
        );
        p95
    }
}

fn micros(elapsed: Duration) -> f64 {
    elapsed.as_secs_f64() * 1_000_000.0
}

/// The budget this run was given for `variable`, if any. The recorded values
/// are in `docs/spaceport/evidence/acp-c0c-baseline.md`, so a run without one
/// measures and does not claim.
fn budget(variable: &str) -> Option<f64> {
    std::env::var(variable).ok().map(|value| {
        value.parse().unwrap_or_else(|_| {
            panic!("{variable} is not a number: {value:?}");
        })
    })
}

/// Compares `measured` with the budget `variable` carries, naming the cell and
/// both numbers so a failing run says which budget it missed.
fn within(variable: &str, cell: &str, measured: f64, units: &str) {
    let Some(budget) = budget(variable) else {
        return;
    };
    eprintln!("PERF {cell} measured={measured:.1}{units} budget={budget:.1}{units}");
    assert!(
        measured <= budget,
        "{cell} costs {measured:.1} {units}, over the {budget:.1} {units} budget in {variable}"
    );
}

/// The same comparison for the memory cell, a size in bytes.
fn within_bytes(variable: &str, cell: &str, measured: usize) {
    let Some(budget) = budget(variable) else {
        return;
    };
    eprintln!("PERF {cell} bytes={measured} budget_bytes={budget:.0}");
    assert!(
        measured as f64 <= budget,
        "{cell} is {measured} bytes, over the {budget:.0} byte budget in {variable}"
    );
}

fn report_size(label: &str, bytes: usize) {
    eprintln!("PERF {label} bytes={bytes}");
}

/// Applies what the connection delivered since the last call, one message at a
/// time, timing each apply. Answers whether anything arrived.
fn apply_delivered(client: &mut Client, samples: &mut Samples) -> bool {
    let Some(inbox) = &client.inbox else {
        return false;
    };
    let delivered = drain(inbox);
    for message in delivered.iter().cloned() {
        let start = Instant::now();
        client.session.receive(message).unwrap();
        samples.push(start.elapsed());
    }
    !delivered.is_empty()
}

/// Attaches the client again and applies everything the connection carried,
/// answering how long that took and whether the catch-up came as a snapshot
/// rather than as replayed changes.
fn catch_up(host: &mut Harness, client: &mut Client, since: Option<Cursor>) -> (Duration, bool) {
    client.session.begin();
    let start = Instant::now();
    client.inbox = Some(host.subscribe_bounded(client.conn, false, since, false, CATCH_UP));
    let delivered = drain(client.inbox.as_ref().expect("a connection carries it"));
    let mut snapshot = false;
    for message in delivered {
        snapshot |= matches!(message, ServerMessage::Snapshot { .. });
        client.session.receive(message).unwrap();
    }
    (start.elapsed(), snapshot)
}

/// A turn of `LONG_TURN` updates on a client that keeps up, leaving both halves
/// of the conversation at the end of that turn.
fn a_long_turn() -> (Harness, Client) {
    let mut host = ready();
    let turn = prompt(&mut host, 0, "count the files");
    let mut client = host.connect(1, UNDELIVERED);
    let mut apply = Samples::new("chat turn apply");
    for step in 0..LONG_TURN {
        let text = format!(" word {step}");
        host.agent_says(&text);
        apply_delivered(&mut client, &mut apply);
    }
    host.respond(turn, json!({"stopReason": "end_turn"}));
    apply_delivered(&mut client, &mut apply);
    (host, client)
}

/// Streaming: what one update of a long turn costs the program to project and
/// the client to apply, at the largest transcript that turn builds.
#[test]
fn a_long_turn_project_and_apply_cost_is_measured() {
    let mut host = ready();
    let turn = prompt(&mut host, 0, "count the files");
    let mut client = host.connect(1, UNDELIVERED);
    let mut project = Samples::new("chat turn project");
    let mut apply = Samples::new("chat turn apply");
    for step in 0..LONG_TURN {
        let text = format!(" word {step}");
        let start = Instant::now();
        host.agent_says(&text);
        project.push(start.elapsed());
        assert!(
            apply_delivered(&mut client, &mut apply),
            "step {step} delivered no change"
        );
    }
    host.respond(turn, json!({"stopReason": "end_turn"}));
    apply_delivered(&mut client, &mut apply);
    assert_eq!(
        client.session.transcript(),
        host.transcript(),
        "the client shows the whole turn"
    );
    let entries = client.session.transcript().entries.len();
    assert_eq!(
        entries, 3,
        "the prompt, the reply it streamed, and the turn summary"
    );
    let project_p95 = project.report();
    let apply_p95 = apply.report();
    eprintln!("PERF chat turn updates={LONG_TURN} entries={entries}");
    within(UPDATE_BUDGET, "chat turn project", project_p95, "us");
    within(UPDATE_BUDGET, "chat turn apply", apply_p95, "us");
}

/// Reconnect: the catch-up cost of coming back to a transcript that grew while
/// the client was away, once as replayed changes and once as a whole snapshot.
#[test]
fn a_reconnect_replay_and_a_snapshot_fallback_are_measured() {
    let (mut host, mut client) = a_long_turn();
    let since = client.session.since();
    client.lost(&mut host);
    // The agent keeps working while the connection is down.
    for step in 0..AWAY {
        host.agent_says(&format!(" away {step}"));
    }

    let (replay, snapshot) = catch_up(&mut host, &mut client, since);
    assert!(
        !snapshot,
        "the log still covers the cursor, so the changes were replayed"
    );
    assert_eq!(client.session.transcript(), host.transcript());
    eprintln!(
        "PERF chat reconnect replay us={:.1} changes={AWAY}",
        micros(replay)
    );
    within(
        RECONNECT_BUDGET,
        "chat reconnect replay",
        micros(replay),
        "us",
    );

    let (whole, snapshot) = catch_up(&mut host, &mut client, None);
    assert!(snapshot, "a client with no position gets a snapshot");
    assert_eq!(client.session.transcript(), host.transcript());
    eprintln!("PERF chat reconnect snapshot us={:.1}", micros(whole));
    within(
        RECONNECT_BUDGET,
        "chat reconnect snapshot",
        micros(whole),
        "us",
    );

    let frame = encode_frame(&ServerMessage::Snapshot {
        cursor: Cursor {
            epoch: host.session.epoch,
            seq: host.session.seq,
        },
        transcript: Box::new(host.transcript().clone()),
    })
    .expect("a transcript of one long turn encodes");
    report_size("chat snapshot frame", frame.len());
    report_size("chat reconnect log", host.session.log_bytes);
    within_bytes(SNAPSHOT_BYTES_BUDGET, "chat snapshot frame", frame.len());
    within_bytes(
        SNAPSHOT_BYTES_BUDGET,
        "chat reconnect log",
        host.session.log_bytes,
    );
}

/// Event-queue pressure: a flood past the room a client behind was given drops
/// its connection, and what taking the same flood costs a client that keeps up,
/// plus how long the dropped client then takes to catch up.
#[test]
fn a_flood_past_a_client_room_drops_it_and_its_recovery_is_measured() {
    let mut host = ready();
    prompt(&mut host, 0, "count the files");
    let mut watching = host.connect(1, UNDELIVERED);
    let mut behind = host.connect(2, BEHIND);
    let mut flood = Samples::new("chat flood project");
    let mut apply = Samples::new("chat flood watch apply");
    for step in 0..FLOOD {
        let text = format!(" word {step}");
        let start = Instant::now();
        host.agent_says(&text);
        flood.push(start.elapsed());
        apply_delivered(&mut watching, &mut apply);
    }
    assert_eq!(
        host.transcript().clients,
        1,
        "the session gave the client behind up rather than buffer for it"
    );
    let held = drain(behind.inbox.as_ref().expect("a connection carries it")).len();
    // The queue-pressure budget needs no clock: the session holds no more than
    // the room it gave the client, and the change it could not take is the
    // whole of what it kept.
    assert!(
        held <= BEHIND,
        "{held} messages held in a room for {BEHIND}"
    );
    assert_eq!(watching.session.transcript(), host.transcript());

    let since = behind.session.since();
    behind.lost(&mut host);
    let (recovery, snapshot) = catch_up(&mut host, &mut behind, since);
    assert!(
        !snapshot,
        "the log still covers what the client held, so the changes were replayed"
    );
    assert_eq!(behind.session.transcript(), host.transcript());
    let flood_p95 = flood.report();
    let apply_p95 = apply.report();
    eprintln!(
        "PERF chat flood updates={FLOOD} behind_room={BEHIND} held={held} \
         recovery_us={:.1}",
        micros(recovery)
    );
    within(UPDATE_BUDGET, "chat flood project", flood_p95, "us");
    within(UPDATE_BUDGET, "chat flood watch apply", apply_p95, "us");
    within(
        RECONNECT_BUDGET,
        "chat flood recovery",
        micros(recovery),
        "us",
    );
}

/// Command latency, headless half: what a composed prompt costs from submit to
/// the client's own acknowledgement, through the program's own queue. A
/// keystroke-to-pixel latency is native and is not measured here.
#[test]
fn a_command_round_trip_is_measured() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    let mut round = Samples::new("chat command round trip");
    let mut apply = Samples::new("chat command apply");
    for _ in 0..ROUND_TRIPS {
        let start = Instant::now();
        let message = client.send(Command::Prompt {
            text: "count the files".to_owned(),
            attachments: Vec::new(),
        });
        client.write(&mut host, message);
        apply_delivered(&mut client, &mut apply);
        round.push(start.elapsed());
        let turn = host.last_request("session/prompt")["id"].as_i64().unwrap();
        host.respond(turn, json!({"stopReason": "end_turn"}));
        apply_delivered(&mut client, &mut apply);
    }
    assert_eq!(client.session.transcript(), host.transcript());
    assert!(
        client.session.rejection().is_none(),
        "the program refused a command: {:?}",
        client.session.rejection()
    );
    let round_p95 = round.report();
    let apply_p95 = apply.report();
    within(COMMAND_BUDGET, "chat command round trip", round_p95, "us");
    within(COMMAND_BUDGET, "chat command apply", apply_p95, "us");
}
