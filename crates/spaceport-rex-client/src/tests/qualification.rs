// ABOUTME: Check the #1072 Rex qualification matrix against the cells it must hold.
// ABOUTME: Fail on a missing cell, an unknown status, an empty command or an unanchored pass.
use super::*;
use serde::Deserialize;
use std::collections::HashSet;

/// The canonical qualification matrix, and the note that renders it.
const MATRIX: &str =
    include_str!("../../../../docs/spaceport/evidence/rex-qualification-matrix.json");

#[derive(Deserialize)]
struct Matrix {
    format: u32,
    transports: Vec<String>,
    platforms: Vec<String>,
    interactions: Vec<String>,
    cells: Vec<Cell>,
}

#[derive(Clone, Deserialize)]
struct Cell {
    transport: String,
    platform: String,
    interaction: String,
    status: Status,
    command: String,
    #[serde(default)]
    anchor: Option<String>,
    #[serde(default)]
    reason: Option<String>,
}

/// What a cell's run came to. A quarter of states, and none of them an
/// inferred pass: D81 honours a qualification only when it was run.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum Status {
    Failed,
    Passed,
    Unrun,
    Unsupported,
}

/// Whether `matrix` is a qualification matrix anything may be read from.
///
/// Every combination of the three declared lists is one cell; a status is one of
/// the four; a command is something a reader can type; a `passed` cell names the
/// anchor that carries its pass and an `unrun` or `unsupported` cell the reason
/// it did not run. `mobile` and `rollout` are not this matrix's to hold: they
/// stay with their own issues.
fn check(matrix: &Matrix) -> std::result::Result<(), String> {
    if matrix.format != 1 {
        return Err(format!(
            "unsupported qualification matrix format {}",
            matrix.format
        ));
    }
    for (what, list) in [
        ("transport", &matrix.transports),
        ("platform", &matrix.platforms),
        ("interaction", &matrix.interactions),
    ] {
        if list.is_empty() {
            return Err(format!("the matrix declares no {what}"));
        }
        let mut seen = HashSet::new();
        for value in list {
            if value.is_empty() || !seen.insert(value.as_str()) {
                return Err(format!("{what} {value:?} is empty or listed twice"));
            }
        }
    }
    for reserved in ["mobile", "rollout"] {
        if matrix.transports.iter().any(|value| value == reserved)
            || matrix.platforms.iter().any(|value| value == reserved)
            || matrix.interactions.iter().any(|value| value == reserved)
        {
            return Err(format!("{reserved} is not a cell of this matrix"));
        }
    }
    let mut cells = HashSet::new();
    for cell in &matrix.cells {
        for (what, value, list) in [
            ("transport", &cell.transport, &matrix.transports),
            ("platform", &cell.platform, &matrix.platforms),
            ("interaction", &cell.interaction, &matrix.interactions),
        ] {
            if !list.contains(value) {
                return Err(format!("{what} {value:?} is not in the declared list"));
            }
        }
        let at = format!(
            "{} × {} × {}",
            cell.transport, cell.platform, cell.interaction
        );
        if !cells.insert(at.clone()) {
            return Err(format!("{at} is listed twice"));
        }
        if cell.command.trim().is_empty() {
            return Err(format!("{at} gives no command to rerun it"));
        }
        let named =
            |value: &Option<String>| value.as_deref().is_some_and(|text| !text.trim().is_empty());
        match cell.status {
            Status::Passed => {
                if !named(&cell.anchor) {
                    return Err(format!("{at} passed and cites no anchor"));
                }
            }
            Status::Unrun | Status::Unsupported => {
                if !named(&cell.reason) {
                    return Err(format!(
                        "{at} is {} and gives no reason",
                        status_name(cell.status)
                    ));
                }
            }
            Status::Failed => {
                if !named(&cell.anchor) && !named(&cell.reason) {
                    return Err(format!("{at} failed and names no evidence or defect"));
                }
            }
        }
    }
    for transport in &matrix.transports {
        for platform in &matrix.platforms {
            for interaction in &matrix.interactions {
                let at = format!("{transport} × {platform} × {interaction}");
                if !cells.contains(&at) {
                    return Err(format!("{at} is missing"));
                }
            }
        }
    }
    Ok(())
}

fn status_name(status: Status) -> &'static str {
    match status {
        Status::Failed => "failed",
        Status::Passed => "passed",
        Status::Unrun => "unrun",
        Status::Unsupported => "unsupported",
    }
}

#[test]
fn the_matrix_covers_every_cell_and_never_infers_a_pass() -> Result<()> {
    let matrix: Matrix = serde_json::from_str(MATRIX)?;
    check(&matrix).unwrap_or_else(|why| panic!("the qualification matrix is broken: {why}"));
    Ok(())
}

#[test]
fn the_checker_refuses_a_doctored_matrix() -> Result<()> {
    let whole: Matrix = serde_json::from_str(MATRIX)?;
    let doctored = |change: &dyn Fn(&mut Matrix)| {
        let mut matrix: Matrix = serde_json::from_str(MATRIX).unwrap_or_else(|_| unreachable!());
        change(&mut matrix);
        check(&matrix)
    };
    // A cell the declared lists call for is missing.
    assert!(
        doctored(&|matrix| {
            matrix.cells.pop();
        })
        .is_err_and(|why| why.contains("missing"))
    );
    // A status outside the four: the first status in the matrix is replaced,
    // whatever it says, so the rule is still proven once no cell is `unrun`.
    let opening = "\"status\": \"";
    let at = MATRIX
        .find(opening)
        .unwrap_or_else(|| panic!("the qualification matrix has no status"));
    let start = at + opening.len();
    let end = start
        + MATRIX[start..]
            .find('"')
            .unwrap_or_else(|| panic!("the qualification matrix has an unterminated status"));
    let unknown = format!("{}probably{}", &MATRIX[..start], &MATRIX[end..]);
    assert_ne!(unknown, MATRIX, "the doctoring changed nothing");
    assert!(serde_json::from_str::<Matrix>(&unknown).is_err());
    // An empty command.
    assert!(
        doctored(&|matrix| {
            matrix.cells[0].command = String::new();
        })
        .is_err_and(|why| why.contains("no command"))
    );
    // A pass with nothing behind it.
    assert!(
        doctored(&|matrix| {
            matrix.cells[0].status = Status::Passed;
            matrix.cells[0].anchor = None;
        })
        .is_err_and(|why| why.contains("cites no anchor"))
    );
    // A run state with no reason.
    assert!(
        doctored(&|matrix| {
            matrix.cells[0].reason = None;
        })
        .is_err_and(|why| why.contains("gives no reason"))
    );
    // A cell outside the declared lists, and one listed twice.
    assert!(
        doctored(&|matrix| {
            matrix.cells[0].platform = "windows".to_owned();
        })
        .is_err_and(|why| why.contains("not in the declared list"))
    );
    assert!(
        doctored(&|matrix| {
            let twin = matrix.cells[0].clone();
            matrix.cells.push(twin);
        })
        .is_err_and(|why| why.contains("listed twice"))
    );
    // A reserved topic smuggled in as a cell, and an empty axis.
    assert!(
        doctored(&|matrix| {
            matrix.interactions.push("rollout".to_owned());
        })
        .is_err_and(|why| why.contains("not a cell of this matrix"))
    );
    assert!(
        doctored(&|matrix| {
            matrix.transports.clear();
        })
        .is_err_and(|why| why.contains("declares no transport"))
    );
    // The whole matrix still passes, so the failures above were the doctoring.
    check(&whole).unwrap_or_else(|why| panic!("the qualification matrix is broken: {why}"));
    Ok(())
}
