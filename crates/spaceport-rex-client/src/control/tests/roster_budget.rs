// ABOUTME: Measure the calls and bytes each roster size costs the observer.
// ABOUTME: Show a changed session re-reads alone while a quiet device waits for its cadence.
use super::support::{Peer, paired};
use super::*;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

// The roster sizes the card models: one terminal per session, so a full
// catalog pass costs two catalog calls and five calls per session.
const SIZES: [usize; 4] = [5, 20, 50, 100];
// One step of the fake clock: a third of the shown cadence, so a quiet device
// crosses no cadence until the idle window the test asserts.
const STEP_SECS: u64 = 10;

type Held = (String, u64);
type Call = (String, Option<String>);

fn roster() -> Result<Roster> {
    Roster::decode(
        br#"{"account":"account","api_revision":31,
        "endpoint":"unix:///run/user/1000/rex/server.sock","host_id":"host",
        "instance_id":"instance",
        "principal":{"gid":1000,"kind":"peer","transport":"unix","uid":1000},
        "rex_version":"1.0.1","sessions":[]}"#,
    )
}

fn sessions(count: usize) -> Vec<Held> {
    (0..count)
        .map(|index| (format!("s{index:03}"), 1))
        .collect()
}

fn block(session: &str) -> String {
    format!("block-{session}")
}

fn names(method: &str, target: &str) -> Call {
    (method.to_owned(), Some(target.to_owned()))
}

// The fixture labels a session by its revision, so a change the observer sees
// in a published roster is the one the server holds.
fn view(session: &str, revision: u64) -> Value {
    let block = block(session);
    json!({
        "session_id":session, "revision":revision, "active_window_id":"window",
        "label":format!("{session}@{revision}"),
        "windows":[{"window_id":"window","label":"window","focused_block_id":block,
            "layers":[{"layer_id":"layer","bounds":[0,0,1,1],
                "layout":{"rect":[0,0,1,1],"block_id":block},
                "blocks":[{"block_id":block,"creator_name":crate::TERMINAL}]}]}]
    })
}

/// What changes after the first catalog pass settles.
#[derive(Clone, Copy)]
enum Change {
    /// Nothing changes; the device is quiet.
    Stable,
    /// One session's view moves, announced at its new revision.
    View(usize),
    /// A notice at the revision already held, then one real view change.
    StaleThenView(usize),
    /// One session's label changes without an event naming it.
    Silent(usize),
}

#[derive(Default)]
struct Traffic {
    calls: Vec<Call>,
    reply_bytes: usize,
    request_bytes: usize,
}

struct Server {
    catalogs: usize,
    change: Option<Change>,
    events: u64,
    sessions: Vec<Held>,
}

impl Server {
    fn new(sessions: Vec<Held>, change: Change) -> Self {
        Self {
            catalogs: 0,
            change: Some(change),
            events: 0,
            sessions,
        }
    }

    fn answer(
        &mut self,
        method: &str,
        payload: &Value,
    ) -> std::result::Result<Value, &'static str> {
        let target = payload["session_id"].as_str();
        match method {
            "session.attach_all" | "session.list" => {
                self.catalogs += 1;
                let sessions: Vec<Value> = self
                    .sessions
                    .iter()
                    .map(|(id, _)| json!({"session_id":id}))
                    .collect();
                Ok(json!({"sessions":sessions}))
            }
            "session.list_clients" => Ok(json!({"clients":[]})),
            "session.list_blocks" => {
                let Some(id) = target else {
                    return Err("not_found");
                };
                Ok(json!({"blocks":[{"block_id":block(id),
                    "creator_name":crate::TERMINAL, "host_id":null, "label":"",
                    "placement":"placed", "window_id":"window"}]}))
            }
            "session.view" => {
                let Some(id) = target else {
                    return Err("not_found");
                };
                let revision = self
                    .sessions
                    .iter()
                    .find(|(held, _)| held == id)
                    .map(|(_, revision)| *revision)
                    .ok_or("session_not_found")?;
                Ok(view(id, revision))
            }
            crate::api::STATUS => Ok(json!({"records":[]})),
            _ => Err("method_not_found"),
        }
    }

    // Send the one event the scripted change names, at the connection order.
    fn notice(&mut self, peer: &mut Peer, index: usize, revision: u64) -> Result<()> {
        self.events += 1;
        let id = self.sessions[index].0.clone();
        let event = json!({"type":"event","seq":self.events,
            "payload":{"type":"session_event","payload":{"session_id":id,
                "event":{"type":"session_view_changed","payload":{"revision":revision}}}}});
        peer.send(Message::text(event.to_string()))
            .map_err(Error::from)?;
        Ok(())
    }

    // Apply the scripted change once the first catalog pass has settled.
    fn inject(&mut self, peer: &mut Peer) -> Result<()> {
        let Some(change) = self.change.take() else {
            return Ok(());
        };
        match change {
            Change::Stable => {}
            Change::Silent(index) => self.sessions[index].1 += 1,
            Change::View(index) => {
                self.sessions[index].1 += 1;
                let revision = self.sessions[index].1;
                self.notice(peer, index, revision)?;
            }
            Change::StaleThenView(index) => {
                let held = self.sessions[index].1;
                self.notice(peer, index, held)?;
                self.sessions[index].1 += 1;
                let revision = self.sessions[index].1;
                self.notice(peer, index, revision)?;
            }
        }
        Ok(())
    }
}

// Answer every request until the client closes, counting calls and bytes. Each
// reply carries the number of events already sent, the status replay boundary.
fn serve(mut peer: Peer, mut server: Server) -> Result<Traffic> {
    let mut traffic = Traffic::default();
    loop {
        let packet = match peer.read() {
            Ok(packet) => packet,
            Err(_) => return Ok(traffic),
        };
        let text = packet.into_data();
        traffic.request_bytes += text.len();
        let request: Value = serde_json::from_slice(&text)?;
        let Some(id) = request["id"].as_str() else {
            return Ok(traffic);
        };
        let method = request["method"].as_str().unwrap_or_default();
        let target = request["payload"]["session_id"].as_str();
        traffic
            .calls
            .push((method.to_owned(), target.map(str::to_owned)));
        let seq = server.events;
        let reply = match server.answer(method, &request["payload"]) {
            Ok(payload) => json!({"type":"response","id":id,"seq":seq,"payload":payload}),
            Err(code) => {
                json!({"type":"response","id":id,"seq":seq,"error":{"code":code,"status":404}})
            }
        };
        let reply = reply.to_string();
        traffic.reply_bytes += reply.len();
        peer.send(Message::text(reply)).map_err(Error::from)?;
        // The last read of a catalog pass is its second catalog request.
        if server.catalogs == 2 {
            server.inject(&mut peer)?;
        }
    }
}

struct Run {
    frames: Vec<Value>,
    stamps: Vec<u64>,
    traffic: Traffic,
}

// Drive one connection over the fixture. Every read of the clock advances it
// one `STEP_SECS` step, so the cadence runs on the fixture's step and no test
// waits on a wall clock. `idle` is how many idle windows the observer sees
// before the socket is read, and `settled` closes the epoch at that frame.
fn observe(
    sessions: Vec<Held>,
    change: Change,
    visibility: Visibility,
    idle: usize,
    settled: usize,
) -> Result<Run> {
    let (mut control, peer) = paired()?;
    control.idle = idle;
    let server = std::thread::spawn(move || serve(peer, Server::new(sessions, change)));
    let ticks = Arc::new(AtomicU64::new(0));
    let clock = ticks.clone();
    let mut now = move || {
        let tick = clock.fetch_add(1, Ordering::Relaxed) + 1;
        Duration::from_secs(STEP_SECS * tick)
    };
    let mut frames = Vec::new();
    let mut stamps = Vec::new();
    let observed = ticks.clone();
    control.follow_with(
        roster()?,
        &mut |frame| {
            if let Observed::Settled(roster) = frame {
                frames.push(serde_json::to_value(roster)?);
                stamps.push(observed.load(Ordering::Relaxed));
            }
            Ok(frames.len() < settled)
        },
        &|| visibility,
        &mut now,
    )?;
    drop(control);
    let traffic = match server.join() {
        Ok(Ok(traffic)) => traffic,
        Ok(Err(error)) => panic!("the fixture server failed: {error}"),
        Err(_) => panic!("the fixture server panicked"),
    };
    Ok(Run {
        frames,
        stamps,
        traffic,
    })
}

fn full_pass(sessions: Vec<Held>) -> Result<Value> {
    observe(sessions, Change::Stable, Visibility::Shown, 0, 1)?
        .frames
        .pop()
        .ok_or(crate::Error::Identity)
}

#[test]
fn a_hidden_device_waits_four_times_longer_between_catalog_passes() {
    assert_eq!(Visibility::Shown.reconcile_after(), Duration::from_secs(30));
    assert_eq!(
        Visibility::Hidden.reconcile_after(),
        Visibility::Shown.reconcile_after() * 4
    );
}

#[::std::prelude::v1::test]
fn a_catalog_pass_costs_the_model_calls_for_each_roster_size() -> Result<()> {
    for size in SIZES {
        let run = observe(sessions(size), Change::Stable, Visibility::Shown, 0, 1)?;
        assert_eq!(run.frames.len(), 1);
        let calls = &run.traffic.calls;
        let count = |method: &str| calls.iter().filter(|(name, _)| name == method).count();
        // The card's model: two catalog calls, four calls per session and one
        // status call per terminal, with one terminal per session.
        assert_eq!(calls.len(), 2 + 5 * size, "size {size}");
        assert_eq!(count("session.attach_all"), 1, "size {size}");
        assert_eq!(count("session.list"), 1, "size {size}");
        assert_eq!(count("session.view"), 2 * size, "size {size}");
        assert_eq!(count("session.list_clients"), size, "size {size}");
        assert_eq!(count("session.list_blocks"), size, "size {size}");
        assert_eq!(count(crate::api::STATUS), size, "size {size}");
        assert!(run.traffic.reply_bytes > 0 && run.traffic.request_bytes > 0);
        eprintln!(
            "BUDGET pass size={size} calls={} reply_bytes={} request_bytes={}",
            calls.len(),
            run.traffic.reply_bytes,
            run.traffic.request_bytes
        );
    }
    Ok(())
}

#[::std::prelude::v1::test]
fn one_changed_session_re_reads_only_that_session_at_each_size() -> Result<()> {
    for size in SIZES {
        let index = size - 1;
        let id = format!("s{index:03}");
        let mut changed = sessions(size);
        changed[index].1 += 1;
        let full = full_pass(changed)?;
        let initial = observe(sessions(size), Change::Stable, Visibility::Shown, 0, 1)?;
        // A hidden device applies the event at once as well: no cadence waits.
        for visibility in [Visibility::Shown, Visibility::Hidden] {
            let run = observe(sessions(size), Change::View(index), visibility, 0, 2)?;
            let calls = &run.traffic.calls;
            // The initial catalog pass, then five calls for the named session
            // alone, whatever the roster size.
            assert_eq!(calls.len(), 2 + 5 * size + 5, "size {size}");
            assert_eq!(
                calls[2 + 5 * size..],
                [
                    names("session.view", &id),
                    names("session.list_clients", &id),
                    names("session.list_blocks", &id),
                    names("session.view", &id),
                    names(crate::api::STATUS, &id),
                ],
                "size {size} {visibility:?}"
            );
            assert_eq!(run.frames[1], full, "size {size} {visibility:?}");
            let rescan_reply = run
                .traffic
                .reply_bytes
                .saturating_sub(initial.traffic.reply_bytes);
            let rescan_request = run
                .traffic
                .request_bytes
                .saturating_sub(initial.traffic.request_bytes);
            eprintln!(
                "BUDGET change size={size} visibility={visibility:?} calls=5 reply_bytes={rescan_reply} request_bytes={rescan_request} full_pass_reply_bytes={}",
                initial.traffic.reply_bytes
            );
        }
    }
    Ok(())
}

#[::std::prelude::v1::test]
fn a_notice_at_the_held_revision_costs_no_read() -> Result<()> {
    for size in SIZES {
        let index = 0;
        let mut changed = sessions(size);
        changed[index].1 += 1;
        let full = full_pass(changed)?;
        let run = observe(
            sessions(size),
            Change::StaleThenView(index),
            Visibility::Shown,
            0,
            2,
        )?;
        let id = format!("s{index:03}");
        let calls = &run.traffic.calls;
        // The stale notice re-read nothing, so the one real change still costs
        // the five calls of one session: the held revision is the cache.
        assert_eq!(calls.len(), 2 + 5 * size + 5, "size {size}");
        assert_eq!(
            calls[2 + 5 * size..],
            [
                names("session.view", &id),
                names("session.list_clients", &id),
                names("session.list_blocks", &id),
                names("session.view", &id),
                names(crate::api::STATUS, &id),
            ],
            "size {size}"
        );
        assert_eq!(run.frames[1], full, "size {size}");
    }
    Ok(())
}

#[::std::prelude::v1::test]
fn a_quiet_device_reconciles_on_the_cadence_and_a_hidden_one_waits_four_times_longer() -> Result<()>
{
    for size in SIZES {
        let index = 0;
        let mut changed = sessions(size);
        changed[index].1 += 1;
        // The independent full pass: a cold connection over the changed state.
        let full = full_pass(changed)?;
        let initial = observe(sessions(size), Change::Stable, Visibility::Shown, 0, 1)?;
        for visibility in [Visibility::Shown, Visibility::Hidden] {
            let cadence = visibility.reconcile_after();
            // Each idle window is one clock step, and the due check runs once
            // per read, so the check after `steps` idle windows crosses it.
            let steps = cadence.as_secs() / STEP_SECS;
            let run = observe(
                sessions(size),
                Change::Silent(index),
                visibility,
                (steps - 1) as usize,
                2,
            )?;
            assert_eq!(run.frames.len(), 2, "size {size} {visibility:?}");
            // The silent change no event named is caught by the cadence pass.
            assert_eq!(run.frames[1], full, "size {size} {visibility:?}");
            // Exactly two catalog passes: the initial one and the one the
            // cadence bought. No catalog call ran while the quiet windows passed.
            assert_eq!(
                run.traffic.calls.len(),
                2 * (2 + 5 * size),
                "size {size} {visibility:?}"
            );
            // One clock read per pass, then the due checks: the first pass
            // stamps 1 and the cadence pass stamps one past the crossing check.
            assert_eq!(run.stamps, [1, steps + 2], "size {size} {visibility:?}");
            let waited = Duration::from_secs((run.stamps[1] - run.stamps[0]) * STEP_SECS);
            assert!(waited > cadence, "size {size} {visibility:?}: {waited:?}");
            let cadence_reply = run
                .traffic
                .reply_bytes
                .saturating_sub(initial.traffic.reply_bytes);
            let cadence_request = run
                .traffic
                .request_bytes
                .saturating_sub(initial.traffic.request_bytes);
            eprintln!(
                "BUDGET quiet size={size} visibility={visibility:?} cadence_s={} calls_per_pass={} pass_reply_bytes={} cadence_reply_bytes={cadence_reply} cadence_request_bytes={cadence_request}",
                cadence.as_secs(),
                2 + 5 * size,
                initial.traffic.reply_bytes
            );
        }
    }
    Ok(())
}

#[::std::prelude::v1::test]
fn a_new_generation_reads_every_session_instead_of_reusing_the_cache() -> Result<()> {
    // Two generations of the same device: the second never carries a session
    // over from the first, so a reconnect converges on a full pass.
    for size in SIZES {
        let first = observe(sessions(size), Change::Stable, Visibility::Shown, 0, 1)?;
        let second = observe(sessions(size), Change::Stable, Visibility::Shown, 0, 1)?;
        assert_eq!(first.traffic.calls.len(), 2 + 5 * size);
        assert_eq!(second.traffic.calls.len(), 2 + 5 * size);
        assert_eq!(first.frames, second.frames);
    }
    Ok(())
}
