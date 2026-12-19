//! The golden parity dump: one ignored test that reads a handoff package's own
//! fixture inputs and writes, for every one of them, the draws this port makes
//! there — as the NDJSON the handoff's `compare.cjs` reads.
//!
//! The handoff is authoritative for a family's geometry, so a port is checked by
//! its own comparator rather than by a translation of it: this test only says
//! what the port draws, and `compare.cjs` decides whether that is the reference
//! frame. It writes the input back unchanged beside the draws, because the
//! comparator looks a frame up by its input and never reads the port's
//! arithmetic, and because a Rust port need not reproduce JavaScript's decimal
//! formatting.
//!
//! Ignored and env-gated because the fixtures live with the handoff, not in this
//! repository. `scripts/ambient-parity.sh` unpacks nothing and installs nothing:
//! given a handoff directory it runs this dump and then the handoff's own
//! comparator, and skips itself cleanly where Node is absent.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::ambient::draw::{Draw, Ink};
use crate::ambient::fleet::Creature;
use core::prelude::v1::test;
use serde_json::{Value, json};

/// The scenes each family lays out, in the handoff's own index order: the index
/// a scene draws at is its place here, so the table says both what a fixture's
/// `scene` names and which study of the family's `counts.json` it is.
///
/// The Duty Cycle's three watch-count studies — Dunnage, Muster and Brood — have
/// no figure in this family, because the Night Shift supersedes them with three
/// of its own. Their slots stay so every ported study keeps the index its counts
/// and fixtures were measured at, and a Duty Cycle fixture of one of them is
/// skipped rather than drawn from the other family's table.
const DUTY_CYCLE: [Option<&str>; 10] = [
    Some("branchia"),
    Some("detent"),
    Some("caduceus"),
    None, // dunnage
    Some("sounding"),
    None, // muster
    None, // brood
    Some("selvage"),
    Some("umbra"),
    Some("assay"),
];

/// The Far Reach's twenty, in the handoff's own order.
const FAR_REACH: [&str; 20] = [
    "pelagia",
    "tempest",
    "snowpack",
    "roost",
    "fenlight",
    "hotwork",
    "brocade",
    "grist",
    "rinse",
    "resonance",
    "carillon",
    "stacks",
    "bunting",
    "stillwater",
    "concourse",
    "regatta",
    "buoyancy",
    "seine",
    "auger",
    "pennon",
];

/// The Night Shift's ten, in the handoff's own order: the three studies the Duty
/// Cycle hands over, plus seven of its own.
const NIGHT_SHIFT: [&str; 10] = [
    "rainfall",
    "nightline",
    "shoal",
    "dunnage",
    "landfall",
    "muster",
    "brood",
    "dispatch",
    "orchard",
    "galley",
];

/// The Nearfield's ten, in the handoff's own order: Keel, Sounder, Cantor,
/// Flashover, Transfer, Chit, Pinion, Caldera, Cascade and Ward.
const NEARFIELD: [&str; 10] = [
    "keel",
    "sounder",
    "cantor",
    "flashover",
    "transfer",
    "chit",
    "pinion",
    "caldera",
    "cascade",
    "ward",
];

/// Which family of the port draws the scene a fixture input names, and the index
/// it draws at there.
#[derive(Clone, Copy)]
enum Family {
    DutyCycle(usize),
    FarReach(usize),
    NightShift(usize),
    Nearfield(usize),
}

/// The package a run's fixtures came from. The three packages share three scene
/// names — Dunnage, Muster and Brood sit in the Duty Cycle's table and in the
/// Night Shift's — so a run that is handed a package's `fixtures` directory says
/// which one it is, and the overlapping names resolve to that package's studies.
#[derive(Clone, Copy, Debug)]
enum Scope {
    EveryFamily,
    DutyCycle,
    FarReach,
    NightShift,
    Nearfield,
}

impl Scope {
    /// The package `SPACEPORT_AMBIENT_FAMILY` names, in the spellings the parity
    /// script passes: `duty-cycle`, `far-reach`, `night-shift` and `nearfield`.
    /// Unset draws from every family, in the order the port's tables list them.
    fn named(name: Option<&str>) -> Self {
        match name {
            None => Self::EveryFamily,
            Some("duty-cycle") => Self::DutyCycle,
            Some("far-reach") => Self::FarReach,
            Some("night-shift") => Self::NightShift,
            Some("nearfield") => Self::Nearfield,
            Some(other) => panic!("no handoff family is named {other}"),
        }
    }
}

/// The study `scene` names, or none for a scene the scoped package does not own.
fn family_of(scene: &str, scope: Scope) -> Option<Family> {
    let duty_cycle = || {
        DUTY_CYCLE
            .iter()
            .position(|slot| *slot == Some(scene))
            .map(Family::DutyCycle)
    };
    let far_reach = || {
        FAR_REACH
            .iter()
            .position(|name| *name == scene)
            .map(Family::FarReach)
    };
    let night_shift = || {
        NIGHT_SHIFT
            .iter()
            .position(|name| *name == scene)
            .map(Family::NightShift)
    };
    let nearfield = || {
        NEARFIELD
            .iter()
            .position(|name| *name == scene)
            .map(Family::Nearfield)
    };
    match scope {
        Scope::DutyCycle => duty_cycle(),
        Scope::FarReach => far_reach(),
        Scope::NightShift => night_shift(),
        Scope::Nearfield => nearfield(),
        Scope::EveryFamily => night_shift()
            .or_else(far_reach)
            .or_else(duty_cycle)
            .or_else(nearfield),
    }
}

/// The frame the named family draws for `input`, read the way the handoff's own
/// fixtures write it: the panel's size, the loop's seconds, the bands its rows
/// occupy and the fleet it reports.
fn drawn(family: Family, input: &Value) -> Frame {
    let w = input["w"].as_f64().unwrap() as f32;
    let h = input["h"].as_f64().unwrap() as f32;
    let seconds = input["seconds"].as_f64().unwrap() as f32;
    let bands = input["bands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|band| {
            let band = band.as_array().unwrap();
            (
                band[0].as_f64().unwrap() as f32,
                band[1].as_f64().unwrap() as f32,
            )
        })
        .collect::<Vec<_>>();
    let statuses = input["fleet"]
        .as_array()
        .map(|fleet| {
            fleet
                .iter()
                .map(|agent| named(agent["status"].as_str().unwrap()))
                .collect::<Vec<AgentStatus>>()
        })
        .unwrap_or_default();
    match family {
        Family::DutyCycle(i) => duty_cycle::frame(i, w, h, seconds, &bands, 0.5, false),
        Family::FarReach(i) => far_reach::frame(i, w, h, seconds, &bands, &fleet(&statuses)),
        Family::NightShift(i) => night_shift::frame(i, w, h, seconds, &bands, &fleet(&statuses)),
        Family::Nearfield(i) => nearfield::frame(i, w, h, seconds, &bands, &fleet(&statuses)),
    }
}

/// The fleet the handoff's fixture lists, in the order it lists it. A scene reads
/// the census, which counts by status, so the pane each record names is the
/// record's own place and nothing else.
fn fleet(statuses: &[AgentStatus]) -> Fleet {
    Fleet::new(
        statuses
            .iter()
            .enumerate()
            .map(|(index, status)| Creature {
                endpoint: "local".into(),
                pane: format!("p{index}").into(),
                status: *status,
            })
            .collect(),
    )
}

/// The status a fixture's fleet record names: the five the rows announce, and
/// nothing else, so a name the handoff does not use fails here rather than
/// silently drawing an unknown agent.
fn named(status: &str) -> AgentStatus {
    match status {
        "blocked" => AgentStatus::Blocked,
        "working" => AgentStatus::Working,
        "idle" => AgentStatus::Idle,
        "done" => AgentStatus::Done,
        "unknown" => AgentStatus::Unknown,
        other => panic!("a fixture names a status this port has no ink for: {other}"),
    }
}

/// One draw as `compare.cjs` reads it: the primitive, the ink it asks for, its
/// opacity and its own geometry, in the order the study drew it.
fn exported(draw: &Draw) -> Value {
    match draw {
        Draw::Quad {
            x,
            y,
            w,
            h,
            ink,
            alpha,
            ..
        } => json!({
            "type": "quad", "x": x, "y": y, "w": w, "h": h,
            "alpha": alpha, "ink": ink_name(*ink),
        }),
        Draw::Path {
            points,
            width,
            ink,
            alpha,
            ..
        } => json!({
            "type": "path", "points": points, "width": width,
            "alpha": alpha, "ink": ink_name(*ink),
        }),
    }
}

/// The name `core.js` draws an ink under.
fn ink_name(ink: Ink) -> &'static str {
    match ink {
        Ink::Primary => "Primary",
        Ink::Muted => "Muted",
        Ink::Blocked => "blocked",
        Ink::Working => "working",
        Ink::Idle => "idle",
        Ink::Done => "done",
        Ink::Unknown => "unknown",
    }
}

/// Every fixture record in `dir`, in the directory's own order, each one's input
/// beside the record's own name for the scene it was measured from: a fixture
/// file is `<scene>.json` and holds `{input, sha256, alpha}` records.
fn records(dir: &std::path::Path) -> Vec<Value> {
    let mut paths = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect::<Vec<_>>();
    paths.sort();
    paths
        .iter()
        .flat_map(|path| {
            let file = std::fs::read_to_string(path).unwrap();
            let file: Vec<Value> = serde_json::from_str(&file).unwrap();
            file.into_iter().map(|record| record["input"].clone())
        })
        .collect()
}

/// The parity harness's dump: `SPACEPORT_AMBIENT_CASES` names a handoff package's
/// `fixtures` directory, `SPACEPORT_AMBIENT_DUMP` the file each input's ordered
/// draws are written to, one `{input, draws}` line per record, and
/// `SPACEPORT_AMBIENT_FAMILY` the package the fixtures came from — `duty-cycle`,
/// `far-reach`, `night-shift` or `nearfield` — so the three scene names two
/// packages share resolve to the right family. The dump is the handoff's own
/// `compare.cjs`'s input, frame by frame.
///
/// Ignored because it writes a file and reads fixtures it does not own: what the
/// family promises by itself is the rest of this module, and a parity run is
/// `scripts/ambient-parity.sh`.
#[test]
#[ignore = "a parity run against the handoff's own fixtures and comparator"]
fn the_handoff_fixtures_export_for_its_comparator() {
    let (Some(cases), Some(dump)) = (
        std::env::var_os("SPACEPORT_AMBIENT_CASES"),
        std::env::var_os("SPACEPORT_AMBIENT_DUMP"),
    ) else {
        return;
    };
    let scope = Scope::named(std::env::var("SPACEPORT_AMBIENT_FAMILY").ok().as_deref());
    let mut written = String::new();
    let (mut exported_frames, mut skipped) = (0, 0);
    for input in records(std::path::Path::new(&cases)) {
        let Some(family) = family_of(input["scene"].as_str().unwrap(), scope) else {
            skipped += 1;
            continue;
        };
        let frame = drawn(family, &input);
        let draws = frame.draws.iter().map(exported).collect::<Vec<_>>();
        written.push_str(&json!({ "input": input, "draws": draws }).to_string());
        written.push('\n');
        exported_frames += 1;
    }
    std::fs::write(dump, written).unwrap();
    eprintln!(
        "PARITY scope={scope:?} exported {exported_frames} frames, skipped {skipped} of scenes the scoped package does not own"
    );
}
