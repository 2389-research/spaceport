// ABOUTME: Check the #1053 failure harness index against the tests it names.
// ABOUTME: Fail when a scenario loses its command, its proof or its reason.
use super::*;
use crate::replay::Fault;
use serde::Deserialize;
use std::collections::HashSet;

/// The canonical scenario index and the note that lists each command.
const INDEX: &str = include_str!("../../../../docs/spaceport/evidence/rex-failure-scenarios.json");
const NOTE: &str = include_str!("../../../../docs/spaceport/evidence/rex-failure-harness.md");
const ACCEPTANCE: &str = include_str!("../../../../docs/spaceport/plan/acceptance.json");

#[derive(Deserialize)]
struct Index {
    format: u32,
    scenarios: Vec<Scenario>,
}

#[derive(Deserialize)]
struct Scenario {
    channel: Channel,
    command: String,
    expect: String,
    /// The replay faults a scenario proves, by [`Fault::name`].
    #[serde(default)]
    faults: Vec<String>,
    id: String,
    kind: Kind,
    #[serde(default)]
    proofs: Vec<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    rx: Vec<String>,
}

/// Where a scenario runs, and what it therefore needs.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Kind {
    Deterministic,
    Live,
    Native,
    Physical,
}

/// The channel whose interruption a scenario covers. `in-process` has none: it
/// measures a decoder directly.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Channel {
    Control,
    Data,
    InProcess,
    Native,
    Ssh,
    Watch,
}

#[derive(Deserialize)]
struct Acceptance {
    scenarios: Vec<Accepted>,
}

#[derive(Deserialize)]
struct Accepted {
    id: String,
}

fn scenario_index() -> Result<Index> {
    Ok(serde_json::from_str(INDEX)?)
}

/// The fault an index entry names, or none when the plan cannot draw that name.
/// The draw list and its own names are the one source, so a scenario cannot
/// invent a fault no replay plan holds.
fn drawable(name: &str) -> Option<Fault> {
    Fault::ALL.into_iter().find(|fault| fault.name() == name)
}

/// The filter one command hands to libtest, which is the token after `--lib`.
fn filter(command: &str) -> Option<&str> {
    let mut tokens = command.split_whitespace();
    while let Some(token) = tokens.next() {
        if token == "--lib" {
            return tokens.next();
        }
    }
    None
}

/// Whether the command selects every proof it names. A filter is either a
/// module prefix or one whole component of the proof's path, and `--exact`
/// selects only the test whose full name it is.
fn runs(command: &str, proofs: &[String]) -> bool {
    let Some(filter) = filter(command) else {
        return false;
    };
    if proofs.is_empty() {
        return false;
    }
    if command.split_whitespace().any(|token| token == "--exact") {
        return proofs.iter().any(|proof| proof == filter);
    }
    proofs
        .iter()
        .all(|proof| proof.starts_with(filter) || proof.split("::").any(|part| part == filter))
}

/// Whether this crate declares the proof, and whether it is an ignored live test.
fn declared(sources: &str, proof: &str) -> Option<bool> {
    let leaf = proof.rsplit("::").next()?;
    let at = sources.find(&format!("fn {leaf}("))?;
    Some(
        sources[..at]
            .lines()
            .rev()
            .take(3)
            .any(|line| line.trim_start().starts_with("#[ignore")),
    )
}

/// Every Rust source in this crate, so a proof is read out of the tree rather
/// than from a second list that could drift away from it.
fn sources() -> String {
    fn walk(dir: &std::path::Path, into: &mut String) {
        let entries = std::fs::read_dir(dir)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", dir.display()));
        let mut paths: Vec<std::path::PathBuf> = entries
            .map(|entry| {
                entry
                    .unwrap_or_else(|error| panic!("cannot read {}: {error}", dir.display()))
                    .path()
            })
            .collect();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                walk(&path, into);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let text = std::fs::read_to_string(&path)
                    .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
                into.push_str(&text);
                into.push('\n');
            }
        }
    }
    let mut into = String::new();
    walk(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut into,
    );
    into
}

/// The checks every entry owes whatever it runs on: one expectation, acceptance
/// scenarios the graph holds, and an id and command the note carries.
fn documented(scenario: &Scenario, accepted: &HashSet<&str>) {
    let id = scenario.id.as_str();
    assert!(!scenario.expect.is_empty(), "{id} states no expectation");
    assert!(
        !scenario.rx.is_empty(),
        "{id} serves no acceptance scenario"
    );
    for rx in &scenario.rx {
        assert!(
            accepted.contains(rx.as_str()),
            "{id} names an acceptance scenario the graph does not hold: {rx}"
        );
    }
    assert!(
        NOTE.contains(&format!("`{id}`")),
        "the harness note does not list {id}"
    );
    assert!(
        NOTE.contains(&scenario.command),
        "the harness note does not carry the command for {id}"
    );
}

/// The checks a scenario that runs offline owes: a proof this crate declares and
/// does not ignore, a command that selects it, and the replay faults it proves.
fn deterministic(scenario: &Scenario, sources: &str, proven: &mut HashSet<String>) {
    let id = scenario.id.as_str();
    assert!(
        scenario.reason.is_none(),
        "{id} runs offline and still gives a not_run reason"
    );
    for proof in &scenario.proofs {
        match declared(sources, proof) {
            Some(false) => {}
            Some(true) => panic!("{id} cites the ignored live test {proof}"),
            None => panic!("{id} cites {proof}, which this crate does not declare"),
        }
    }
    assert!(
        runs(&scenario.command, &scenario.proofs),
        "the command for {id} selects none of its proofs"
    );
    for fault in &scenario.faults {
        assert!(
            drawable(fault).is_some(),
            "{id} names the fault {fault}, which no replay plan draws"
        );
        proven.insert(fault.clone());
    }
}

/// The checks a scenario that runs elsewhere owes: a reason it did not run here,
/// and neither a proof nor a replay fault that would claim it did.
fn elsewhere(scenario: &Scenario) {
    let id = scenario.id.as_str();
    assert!(
        scenario.proofs.is_empty(),
        "{id} runs elsewhere and still cites proofs"
    );
    assert!(
        scenario.faults.is_empty(),
        "{id} runs elsewhere and still names a replay fault"
    );
    assert!(
        scenario
            .reason
            .as_deref()
            .is_some_and(|reason| !reason.is_empty()),
        "{id} gives no reason for not running"
    );
}

#[test]
fn every_scenario_names_one_documented_command() -> Result<()> {
    let index = scenario_index()?;
    assert_eq!(index.format, 1, "unsupported scenario index format");
    assert!(!index.scenarios.is_empty(), "the index lists no scenario");
    let acceptance: Acceptance = serde_json::from_str(ACCEPTANCE)?;
    let accepted: HashSet<&str> = acceptance
        .scenarios
        .iter()
        .map(|scenario| scenario.id.as_str())
        .collect();
    let sources = sources();
    let mut ids = HashSet::new();
    // The faults a deterministic scenario already proves a case for.
    let mut proven: HashSet<String> = HashSet::new();
    for scenario in &index.scenarios {
        let id = scenario.id.as_str();
        assert!(ids.insert(id), "{id} is listed twice");
        assert!(
            !id.is_empty()
                && id
                    .chars()
                    .all(|letter| letter.is_ascii_lowercase() || letter == '-'),
            "{id} is not one lowercase word of dashes"
        );
        documented(scenario, &accepted);
        if matches!(scenario.kind, Kind::Deterministic) {
            deterministic(scenario, &sources, &mut proven);
        } else {
            elsewhere(scenario);
        }
        // A decoder measured in this process cannot need a server or a window.
        if matches!(scenario.channel, Channel::InProcess) {
            assert!(
                matches!(scenario.kind, Kind::Deterministic),
                "{id} measures in process and still needs a live run"
            );
        }
    }
    // A fault a replay can draw without a scenario and a deterministic proof is a
    // failure mode nothing holds to a capture.
    for fault in Fault::ALL {
        assert!(
            proven.contains(fault.name()),
            "no deterministic scenario names the fault {} it can draw",
            fault.name()
        );
    }
    Ok(())
}

#[test]
fn the_checker_rejects_a_fault_the_plan_cannot_draw() {
    for fault in Fault::ALL {
        assert_eq!(drawable(fault.name()), Some(fault));
    }
    assert_eq!(drawable("reconnected"), None);
    assert_eq!(drawable("HalfOpen"), None);
    assert_eq!(drawable(""), None);
}

#[test]
fn the_checker_rejects_a_command_that_selects_nothing_it_names() {
    let proof = ["control::tests::settle::transport_loss_ends_the_epoch".to_owned()];
    let exact = "cargo test --lib control::tests::settle::transport_loss_ends_the_epoch -- --exact";
    assert!(runs(exact, &proof));
    assert!(runs("cargo test --lib control::tests::settle::", &proof));
    // A module prefix under --exact selects nothing at all.
    assert!(!runs(
        "cargo test --lib control::tests::settle:: -- --exact",
        &proof
    ));
    assert!(!runs("cargo test --lib control::tests::refresh::", &proof));
    assert!(!runs("cargo test --lib performance", &proof));
    assert!(!runs("cargo test --lib", &proof));
    assert!(!runs("cargo test", &proof));
    assert!(!runs("cargo test --lib control::", &[]));
    let ignored = "#[test]\n#[ignore = \"live\"]\nfn live_case() {}\n";
    assert_eq!(declared(ignored, "a::live_case"), Some(true));
    let plain = "#[test]\nfn local_case() {}\n";
    assert_eq!(declared(plain, "a::local_case"), Some(false));
    assert_eq!(declared(plain, "a::missing"), None);
}
