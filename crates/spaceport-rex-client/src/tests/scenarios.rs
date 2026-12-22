// ABOUTME: Check the #1053 failure harness index against the tests it names.
// ABOUTME: Fail when a scenario loses its command, its proof or its reason.
use super::*;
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
        if let Kind::Deterministic = scenario.kind {
            assert!(
                scenario.reason.is_none(),
                "{id} runs offline and still gives a not_run reason"
            );
            for proof in &scenario.proofs {
                match declared(&sources, proof) {
                    Some(false) => {}
                    Some(true) => panic!("{id} cites the ignored live test {proof}"),
                    None => panic!("{id} cites {proof}, which this crate does not declare"),
                }
            }
            assert!(
                runs(&scenario.command, &scenario.proofs),
                "the command for {id} selects none of its proofs"
            );
        } else {
            assert!(
                scenario.proofs.is_empty(),
                "{id} runs elsewhere and still cites proofs"
            );
            assert!(
                scenario
                    .reason
                    .as_deref()
                    .is_some_and(|reason| !reason.is_empty()),
                "{id} gives no reason for not running"
            );
        }
        // A decoder measured in this process cannot need a server or a window.
        if let Channel::InProcess = scenario.channel {
            assert!(
                matches!(scenario.kind, Kind::Deterministic),
                "{id} measures in process and still needs a live run"
            );
        }
    }
    Ok(())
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

/// Every fault a seeded plan can draw names the #1053 scenario that proves it,
/// and that scenario cites at least one proof this crate declares and does not
/// ignore. A new fault cannot land without a case.
#[test]
fn every_fault_names_a_scenario_with_a_non_ignored_proof() -> Result<()> {
    let index = scenario_index()?;
    let sources = sources();
    for fault in replay::Fault::ALL {
        let id = fault.scenario();
        let scenario = index
            .scenarios
            .iter()
            .find(|scenario| scenario.id == id)
            .unwrap_or_else(|| panic!("{fault:?} names {id}, which the index does not hold"));
        assert!(
            matches!(scenario.kind, Kind::Deterministic),
            "{id} proves {fault:?} and runs nowhere this suite can"
        );
        assert!(!scenario.proofs.is_empty(), "{id} cites no proof");
        for proof in &scenario.proofs {
            match declared(&sources, proof) {
                Some(false) => {}
                Some(true) => panic!("{id} cites the ignored live test {proof}"),
                None => panic!("{id} cites {proof}, which this crate does not declare"),
            }
        }
    }
    Ok(())
}
