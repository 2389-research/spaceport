//! A scripted run of the garden: a few hundred ticks with the pointer and the
//! daemon's fleet moving as the script says, replayed to one number so two runs
//! are compared rather than described.
//!
//! The garden's tick is its frame: what it draws this instant comes from the
//! fleet the daemon reported, the panel's gap, the loop's seconds and where the
//! pointer rests, and from nothing before it. So a script of those inputs plays
//! to the same frames every time, and a run that draws anything else than the
//! last did is a digest that moved rather than a story about how it looks.
//!
//! The digest is read three ways: twice in one process, once in a process of its
//! own, and once against the number this target replays to ([`PINNED`]). The
//! fresh process is this test binary run again under [`CHILD`], which is the
//! only way a test sees that the run does not depend on anything the first
//! process happened to hold. The number is pinned for one target at a time
//! because the loop's sines and cosines run through the platform's own libm,
//! whose last bits differ between machines: the fresh-process test prints the
//! digest on a target with no pin, and that line is the number to record there.

use super::*;
use core::prelude::v1::test;
use spaceport_motion::AMBIENT_MAX_FPS;

/// How many ticks the script runs: five seconds of the loop at the ambient
/// rate, which is a few hundred frames of a game.
const TICKS: usize = 300;

/// How far the loop has come one tick after the last: the shortest interval the
/// ambient rate asks for.
const TICK: f32 = 1. / AMBIENT_MAX_FPS;

/// The tick the pointer comes away from a creature, and the tick it comes to
/// another one, in the script below: a test that plays one more input picks a
/// tick between them, where the fleet holds the pane. The pointer itself may
/// rest on a creature there — the script names p8 at 90 — so the extra input
/// replaces where the pointer rests, not whether it rests.
const AWAY: usize = 70;
const BACK: usize = 160;

/// One thing the pointer or the daemon did, as the garden's tick reads it.
enum Input {
    /// The pointer came onto the creature standing for this pane, where the
    /// frame before drew it.
    Onto(&'static str),
    /// The pointer left the gap.
    Away,
    /// The daemon reported another fleet.
    Fleet(Fleet),
}

/// A run of the garden's tick, scripted: how many ticks it lasts, and what the
/// pointer and the daemon did, on the tick each happened.
struct Script {
    ticks: usize,
    inputs: Vec<(usize, Input)>,
}

impl Script {
    /// An empty script of `ticks` ticks, with nothing happening.
    fn new(ticks: usize) -> Self {
        Self {
            ticks,
            inputs: Vec::new(),
        }
    }

    /// The script with `input` played on `tick`. The inputs are played in the
    /// order they are added; one added out of turn waits for the tick it names.
    fn at(mut self, tick: usize, input: Input) -> Self {
        self.inputs.push((tick, input));
        self
    }
}

/// A replay folded to one number: FNV-1a over what every tick drew, so two runs
/// are one value to compare and one line to print.
struct Digest(u64);

impl Digest {
    /// FNV-1a's offset basis and prime, the hash the garden's own placement is
    /// computed with.
    const SEED: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    fn new() -> Self {
        Self(Self::SEED)
    }

    fn value(&self) -> u64 {
        self.0
    }

    /// Folds `value` in.
    fn number(&mut self, value: u64) {
        for byte in value.to_le_bytes() {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(Self::PRIME);
        }
    }

    /// Folds `text` in, a byte at a time.
    fn text(&mut self, text: &str) {
        for byte in text.as_bytes() {
            self.number(u64::from(*byte));
        }
    }

    /// Folds a position or an alpha in as the bits they are, so nothing a frame
    /// drew is rounded away.
    fn at(&mut self, value: f32) {
        self.number(u64::from(value.to_bits()));
    }

    /// Folds one tick in: whether the stage animates and how strongly it draws,
    /// the clip the draws are cut to, every draw's numbers and ink in the order
    /// the painter takes them, and the creature each glyph stands for.
    fn fold(&mut self, garden: &Garden) {
        let frame = &garden.frame;
        self.number(u64::from(frame.stage.animate));
        self.at(frame.stage.strength);
        let clip = frame.clip();
        for value in [clip.x, clip.y, clip.w, clip.h] {
            self.at(value);
        }
        for draw in &frame.draws {
            match draw {
                Draw::Quad {
                    x,
                    y,
                    w,
                    h,
                    ink,
                    alpha,
                    ..
                } => {
                    self.number(0);
                    for value in [*x, *y, *w, *h, *alpha] {
                        self.at(value);
                    }
                    self.number(u64::from(*ink as u8));
                }
                Draw::Path {
                    points,
                    width,
                    ink,
                    alpha,
                    ..
                } => {
                    self.number(1);
                    for (x, y) in points {
                        self.at(*x);
                        self.at(*y);
                    }
                    for value in [*width, *alpha] {
                        self.at(value);
                    }
                    self.number(u64::from(*ink as u8));
                }
            }
        }
        for glyph in garden.glyphs.iter() {
            self.text(&glyph.pane);
            self.at(glyph.at.0);
            self.at(glyph.at.1);
        }
    }
}

/// The fleet the daemon reports for `agents`, each `(host, pane, status)`, in
/// the order it lists them: a host's agents one after another.
fn reported(agents: &[(&str, &str, AgentStatus)]) -> Fleet {
    Fleet::new(
        agents
            .iter()
            .map(|(endpoint, pane, status)| Creature {
                endpoint: (*endpoint).into(),
                pane: (*pane).into(),
                status: *status,
            })
            .collect(),
    )
}

/// The script this test plays: a cast of ten over two hosts, the pointer coming
/// onto a creature and leaving it, two agents changing state, one agent leaving
/// and the whole fleet going away and coming back. Every pose, the interleave
/// of two hosts and the empty garden are all in it.
fn script() -> Script {
    use AgentStatus::Working;
    script_reporting(turned(Working))
}

/// The script, with `turned` as the fleet the daemon reports at 120: the
/// sensitivity test plays one whose status differs to prove the digest reads
/// the fleet as well as the pointer.
fn script_reporting(turned: Fleet) -> Script {
    use AgentStatus::{Blocked, Done, Idle, Unknown, Working};
    let all = reported(&[
        ("local", "p0", Working),
        ("local", "p1", Idle),
        ("local", "p2", Blocked),
        ("local", "p3", Done),
        ("local", "p4", Unknown),
        ("local", "p5", Working),
        ("ssh:studio", "p6", Working),
        ("ssh:studio", "p7", Idle),
        ("ssh:studio", "p8", Blocked),
        ("ssh:studio", "p9", Working),
    ]);
    let fewer = reported(&[
        ("local", "p0", Working),
        ("local", "p1", Blocked),
        ("local", "p2", Done),
        ("local", "p3", Done),
        ("local", "p4", Idle),
        ("local", "p5", Working),
        ("ssh:studio", "p6", Working),
        ("ssh:studio", "p7", Idle),
        ("ssh:studio", "p8", Working),
    ]);
    Script::new(TICKS)
        .at(0, Input::Fleet(all.clone()))
        .at(20, Input::Onto("p2"))
        .at(AWAY, Input::Away)
        .at(90, Input::Onto("p8"))
        .at(120, Input::Fleet(turned))
        .at(BACK, Input::Onto("p5"))
        .at(200, Input::Fleet(fewer))
        .at(240, Input::Away)
        .at(270, Input::Fleet(Fleet::default()))
        .at(285, Input::Fleet(all))
}

/// The fleet the daemon reports at 120, with `p6` at `status`: one row per
/// creature, and the sensitivity test flips the one status through it.
fn turned(status: AgentStatus) -> Fleet {
    use AgentStatus::{Blocked, Done, Idle, Working};
    reported(&[
        ("local", "p0", Working),
        ("local", "p1", Blocked),
        ("local", "p2", Done),
        ("local", "p3", Done),
        ("local", "p4", Idle),
        ("local", "p5", Working),
        ("ssh:studio", "p6", status),
        ("ssh:studio", "p7", Idle),
        ("ssh:studio", "p8", Working),
        ("ssh:studio", "p9", Blocked),
    ])
}

/// Where the creature standing for `pane` was on the frame just drawn.
fn place_of(glyphs: &[Glyph], pane: &str) -> Option<(f32, f32)> {
    glyphs
        .iter()
        .find(|glyph| &*glyph.pane == pane)
        .map(|glyph| glyph.at)
}

/// The digest `script` replays to: every tick of it, from the fleet and the
/// pointer its inputs leave, in the panel the garden's shapes are pinned in
/// (`W`, `H` and `BANDS`).
fn replay(script: &Script) -> Digest {
    let mut fleet = Fleet::default();
    let mut pointer = None;
    let mut glyphs: Rc<[Glyph]> = Rc::from(Vec::new());
    let mut digest = Digest::new();
    for tick in 0..script.ticks {
        for (_, input) in script.inputs.iter().filter(|(at, _)| *at == tick) {
            match input {
                Input::Fleet(next) => fleet = next.clone(),
                Input::Away => pointer = None,
                // The pointer lands where the frame before drew the creature, as
                // it does for a hand that came to it.
                Input::Onto(pane) => pointer = place_of(&glyphs, pane),
            }
        }
        let garden = played(
            &fleet,
            W,
            H,
            tick as f32 * TICK,
            BANDS,
            crate::ambient::garden::Input {
                at: pointer,
                touch: None,
            },
            None,
        );
        digest.fold(&garden);
        glyphs = garden.glyphs;
    }
    digest
}

/// A scripted run of a few hundred ticks replays to one digest, twice over in
/// one process: the tick keeps nothing between frames but the fleet and the
/// pointer the script feeds it, so the second run draws exactly the frames of
/// the first.
///
/// Both runs' numbers are printed, and [`the_scripted_run_replays_in_a_fresh_process`]
/// compares them with a process of its own and with [`PINNED`].
#[test]
fn the_scripted_ticks_replay_to_one_digest() {
    let script = script();
    let first = replay(&script);
    let second = replay(&script);
    eprintln!(
        "REPLAY ticks={} digest={:016x} again={:016x}",
        script.ticks,
        first.value(),
        second.value()
    );
    assert_eq!(
        first.value(),
        second.value(),
        "a script replayed twice drew two runs"
    );
}

/// The digest is the frames': the same script with the pointer coming onto one
/// more creature folds to another number, so the comparison above and the pin
/// the fresh-process test holds fail when a tick draws anything else.
#[test]
fn another_input_draws_another_digest() {
    let quiet = replay(&script());
    // The script's pointer rests on p8 from tick 90, and p6 is in the fleet the
    // daemon reported at 120: coming onto it instead is one input the script's
    // own run never plays, and p6's spot is not p8's.
    let louder = replay(&script().at(140, Input::Onto("p6")));
    assert_ne!(
        quiet.value(),
        louder.value(),
        "the digest did not see the pointer come onto a creature"
    );
}

/// The digest reads the fleet too: the same script with one status in the
/// fleet the daemon reports at 120 flipped folds to another number, so a fold
/// blind to what a creature stands for fails here as the pointer test above
/// fails a fold blind to the pointer.
#[test]
fn another_status_draws_another_digest() {
    let quiet = replay(&script());
    use AgentStatus::Idle;
    let quieter = script_reporting(turned(Idle));
    assert_ne!(
        quiet.value(),
        replay(&quieter).value(),
        "the digest did not see a creature's status change"
    );
}

/// The variable the fresh-process check sets on the process it spawns: a run of
/// the same test binary that prints the digest it replays and stops there,
/// rather than spawning a process of its own.
const CHILD: &str = "SPACEPORT_GARDEN_REPLAY_DIGEST";

/// The digest this target replays [`script`] to, where it has been taken: the
/// loop's sines and cosines come from the platform's own libm, whose last bits
/// differ between machines, so each target keeps its own number rather than
/// being held to another's. A target without one prints the digest the
/// fresh-process test replays, and that line is the number to record here.
///
/// Taken on macOS arm64, over the script's 300 ticks at the ambient rate.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const PINNED: Option<u64> = Some(0xa41d_d0eb_762c_711e);

/// No pin on this target yet: the fresh-process test prints the digest it
/// replays, and that number is this target's pin.
#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
const PINNED: Option<u64> = None;

/// The name of the fresh-process check, as it is written in the list below.
const FRESH_PROCESS_CHECK: &str = "the_scripted_run_replays_in_a_fresh_process";

/// How the test harness lists the fresh-process check: a unit test is named by
/// its module inside the crate, which is [`module_path!`] without the crate's
/// own name in front.
fn listed_as() -> String {
    let module = module_path!();
    let inside = module.split_once("::").map_or(module, |(_, inside)| inside);
    format!("{inside}::{FRESH_PROCESS_CHECK}")
}

/// The digest a process printed, or `None` when it printed none.
fn digest_printed_in(printed: &str) -> Option<u64> {
    printed
        .lines()
        .find_map(|line| line.split_once("FRESH digest="))
        .and_then(|(_, hex)| u64::from_str_radix(hex.trim(), 16).ok())
}

/// The script replays to one digest in a process of its own: this test binary
/// is run again under [`CHILD`], it prints the digest of the same script, and
/// the two are compared. A run whose frames came from anything the first
/// process happened to hold — an allocator's addresses, a cached frame, a clock
/// — draws a number here that the other process did not.
///
/// The fresh process's digest is also the number [`PINNED`] holds, on a target
/// that has one: that comparison is what a redrawn shape moves, where the
/// process-to-process one only says two processes agreed.
#[test]
#[allow(
    clippy::disallowed_methods,
    reason = "2026-12-19: the fresh-process check runs this test binary, which opens no console window"
)]
fn the_scripted_run_replays_in_a_fresh_process() {
    let here = replay(&script());
    // The process this test spawns is this test with the variable set: it
    // reports the run it made and spawns nothing of its own.
    if std::env::var_os(CHILD).is_some() {
        eprintln!("FRESH digest={:016x}", here.value());
        return;
    }
    let binary = std::env::current_exe().expect("the test binary's own path");
    let spawned = std::process::Command::new(binary)
        .args(["--exact", &listed_as(), "--nocapture"])
        .env(CHILD, "1")
        .output()
        .expect("a fresh test process");
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&spawned.stdout),
        String::from_utf8_lossy(&spawned.stderr)
    );
    assert!(
        spawned.status.success(),
        "the fresh process failed:\n{printed}"
    );
    let fresh = digest_printed_in(&printed)
        .unwrap_or_else(|| panic!("the fresh process printed no digest:\n{printed}"));
    eprintln!(
        "REPLAY fresh={fresh:016x} here={:016x} pinned={}",
        here.value(),
        PINNED.map_or_else(
            || "none on this target".to_string(),
            |pin| format!("{pin:016x}")
        ),
    );
    assert_eq!(
        fresh,
        here.value(),
        "a fresh process drew another run of the same script:\n{printed}"
    );
    match PINNED {
        Some(pinned) => assert_eq!(
            here.value(),
            pinned,
            "the scripted run draws another digest: if the shapes moved on purpose, \
             take the target's pin from `REPLAY fresh=` above"
        ),
        // A target with no pin yet still runs the software and prints its
        // number; taking it is the reader's job, and the line says which.
        None => eprintln!(
            "REPLAY no pin on this target: `FRESH digest={:016x}` above is the number to record",
            fresh
        ),
    }
}
