//! `rex inspect`, `rex sanitize` and `rex replay`, answered by this process
//! from one recorded control fixture, with no app and no Rex server.
use super::Output;
use crate::cli::control::{ReplayPlan, RexReplayCommand};
use spaceport_rex_client::replay::{
    Fault, Fixture, Mismatch, Outcome, Plan, Report, Snapshot, replay, sanitize,
};
use std::{fmt::Write as _, path::Path};

pub(crate) fn rex_replay(command: RexReplayCommand) -> crate::Result<Output> {
    match command {
        RexReplayCommand::Inspect { path } => inspect(&path),
        RexReplayCommand::Sanitize { path, out } => sanitize_capture(&path, out.as_deref()),
        RexReplayCommand::Replay { path, plan } => play(&path, &plan),
    }
}

/// Read one capture, naming the file when it cannot be read or does not decode.
fn read(path: &Path) -> crate::Result<Fixture> {
    let bytes = std::fs::read(path).map_err(|source| crate::Error::FixtureRead {
        path: path.to_owned(),
        source,
    })?;
    Ok(Fixture::decode(&bytes)?)
}

fn inspect(path: &Path) -> crate::Result<Output> {
    let summary = read(path)?.summary();
    Output::data(summary.to_string().trim_end(), &summary)
}

/// Redact the capture and print it, or write it where the caller asked.
fn sanitize_capture(path: &Path, out: Option<&Path>) -> crate::Result<Output> {
    let committed = sanitize(&read(path)?)?;
    let captured = serde_json::to_string_pretty(&committed)?;
    match out {
        Some(out) => {
            std::fs::write(out, &captured).map_err(|source| crate::Error::FixtureWrite {
                path: out.to_owned(),
                source,
            })?;
            let summary = committed.summary();
            Output::data(
                format!(
                    "Wrote {} (frames: {}, sessions: {})",
                    out.display(),
                    summary.frames,
                    summary.sessions
                ),
                &serde_json::json!({ "fixture": summary, "path": out.display().to_string() }),
            )
        }
        // The sanitized capture is the answer: printing it is how a caller
        // commits one without a second file.
        None => Output::data(captured, &committed),
    }
}

fn play(path: &Path, choice: &ReplayPlan) -> crate::Result<Output> {
    let fixture = read(path)?;
    let plan = match choice {
        ReplayPlan::Clean => Plan::Clean,
        ReplayPlan::At { checkpoint, fault } => Plan::at(checkpoint, *fault),
        ReplayPlan::Seeded(seed) => Plan::seeded(&fixture, *seed)?,
    };
    let report = replay(&fixture, &plan)?;
    let output = Output::data(
        report_text(&fixture, &report),
        &report_data(&fixture, &report),
    )?;
    Ok(if report.converged() {
        output
    } else {
        output.refused()
    })
}

/// What one replay showed, for a person: the plan, the result, and where the
/// client first diverged from the capture.
fn report_text(fixture: &Fixture, report: &Report) -> String {
    let mut text = format!(
        "fixture: {}\nplan: {}\n",
        fixture.name,
        plan_text(&report.plan)
    );
    match &report.outcome {
        Outcome::Converged => text.push_str("outcome: converged\n"),
        Outcome::Ended(error) => {
            let _ = writeln!(text, "outcome: ended: {error}");
        }
        Outcome::Roster { actual, expected } => {
            let _ = writeln!(
                text,
                "outcome: roster mismatch\nexpected: {}\nactual: {}",
                roster(expected),
                roster(actual)
            );
        }
        Outcome::Write(Mismatch::Frame(index)) => {
            let _ = writeln!(
                text,
                "outcome: the client wrote past the capture at frame {index}"
            );
        }
        Outcome::Write(Mismatch::Unexpected) => {
            text.push_str("outcome: the client wrote a frame the capture does not hold\n");
        }
    }
    let _ = writeln!(
        text,
        "published: {}, writes: {}, handshakes: {}, receipts: {}, refused: {}",
        report.published.len(),
        report.writes,
        report.handshakes,
        report.receipts,
        report.refused
    );
    text.trim_end().to_owned()
}

/// The same read for a script: one document naming the plan, the outcome and
/// the first divergence with the seed that drew it.
fn report_data(fixture: &Fixture, report: &Report) -> serde_json::Value {
    serde_json::json!({
        "converged": report.converged(),
        "divergence": divergence(&report.outcome),
        "fixture": fixture.summary(),
        "handshakes": report.handshakes,
        "outcome": outcome_word(&report.outcome),
        "plan": plan_data(&report.plan),
        "published": report.published.len(),
        "receipts": report.receipts,
        "refused": report.refused,
        "writes": report.writes,
    })
}

fn plan_text(plan: &Plan) -> String {
    match plan {
        Plan::Clean => "clean".to_owned(),
        Plan::Inject {
            checkpoint,
            fault,
            seed,
        } => format!("{} at {checkpoint} (seed {seed})", fault_word(*fault)),
    }
}

fn plan_data(plan: &Plan) -> serde_json::Value {
    match plan {
        Plan::Clean => serde_json::json!({ "kind": "clean" }),
        Plan::Inject {
            checkpoint,
            fault,
            seed,
        } => {
            let mut data = serde_json::json!({
                "checkpoint": checkpoint,
                "fault": fault.name(),
                "kind": "inject",
                "seed": seed,
            });
            // A truncated frame's cut is part of the plan the report names.
            if let Fault::Truncate { bytes } = fault {
                data["bytes"] = serde_json::json!(bytes);
            }
            data
        }
    }
}

/// A fault as a sentence fragment; only a truncated frame carries a number.
fn fault_word(fault: Fault) -> String {
    match fault {
        Fault::Truncate { bytes } => format!("truncate to {bytes} bytes"),
        other => other.name().to_owned(),
    }
}

fn outcome_word(outcome: &Outcome) -> &'static str {
    match outcome {
        Outcome::Converged => "converged",
        Outcome::Ended(_) => "ended",
        Outcome::Roster { .. } => "roster",
        Outcome::Write(_) => "write",
    }
}

fn divergence(outcome: &Outcome) -> serde_json::Value {
    match outcome {
        Outcome::Converged => serde_json::Value::Null,
        Outcome::Ended(error) => serde_json::json!({ "error": error.to_string(), "kind": "ended" }),
        Outcome::Roster { actual, expected } => {
            serde_json::json!({ "actual": actual, "expected": expected, "kind": "roster" })
        }
        Outcome::Write(Mismatch::Frame(index)) => {
            serde_json::json!({ "frame": index, "kind": "write" })
        }
        Outcome::Write(Mismatch::Unexpected) => {
            serde_json::json!({ "frame": null, "kind": "write" })
        }
    }
}

/// A roster as one line: each session's identity, revision and block count.
fn roster(snapshot: &Snapshot) -> String {
    let sessions: Vec<String> = snapshot
        .sessions
        .iter()
        .map(|session| {
            format!(
                "{} revision {} with {} blocks",
                session.session_id,
                session.revision,
                session.blocks.len()
            )
        })
        .collect();
    if sessions.is_empty() {
        "no sessions".to_owned()
    } else {
        sessions.join("; ")
    }
}

#[cfg(test)]
mod tests;
