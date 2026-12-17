//! What projecting one Rex session's split tree costs the observer: the reply
//! decode and the pane geometry the GUI paints from it.
//!
//! The `PERF` lines these tests print are the numbers
//! `docs/spaceport/evidence/rex-p1-perf-baselines.md` records. The observer
//! projects every session's view once per settled scan, so this cell is the
//! per-workspace cost of a roster read that no traffic measure covers.
use super::*;
use crate::tests::perf::{Samples, budget_micros, report_size};
use serde_json::Value;
use std::time::Instant;

/// The panes one projected session holds: a workspace a few agents opened.
const PANES: usize = 40;

/// Projections per measured cell.
const PROJECTIONS: usize = 64;

/// A split tree over `ids`, halving them so every branch has both children the
/// decoder requires. The rects repeat the server's own f32 arithmetic, because
/// the decoder compares each leaf with the rect it computes from its parent.
fn tree(ids: &[&str], rect: [f32; 4]) -> Value {
    if let [id] = ids {
        return json!({"rect": rect, "block_id": id});
    }
    let half = ids.len() / 2;
    let ratio = half as f32 / ids.len() as f32;
    let mut before = rect;
    before[2] *= ratio;
    let mut after = rect;
    after[0] += before[2];
    after[2] -= before[2];
    json!({
        "rect": rect,
        "split": {
            "direction": "horizontal",
            "ratio": ratio,
            "before": tree(&ids[..half], before),
            "after": tree(&ids[half..], after),
        }
    })
}

/// One `session.view` reply: a single window holding one tiled layer of `PANES`
/// panes, in the shape revision 31 publishes them.
fn view() -> Result<Vec<u8>> {
    let names: Vec<String> = (0..PANES).map(|pane| format!("block:{pane}")).collect();
    let ids: Vec<&str> = names.iter().map(String::as_str).collect();
    let blocks: Vec<Value> = ids.iter().map(|id| json!({"block_id": id})).collect();
    serde_json::to_vec(&json!({
        "active_window_id": "window",
        "revision": 8,
        "session_id": "session:fixture",
        "windows": [{
            "focused_block_id": "block:0",
            "label": "window",
            "layers": [{
                "blocks": blocks,
                "bounds": [0., 0., 1., 1.],
                "kind": "tiled",
                "layer_id": "layer",
                "layout": tree(&ids, [0., 0., 1., 1.]),
            }],
            "window_id": "window",
        }],
    }))
    .map_err(crate::Error::Malformed)
}

/// The panes one reply projects, decoded fresh each time as the observer does.
fn project(bytes: &[u8]) -> Result<usize> {
    let view: View = serde_json::from_slice(bytes)?;
    Ok(view.placements(&mut Scan::default())?.len())
}

/// Pane projection: what one session's view costs from the reply's first byte to
/// the placed panes the GUI reads.
#[test]
fn pane_projection_is_measured() -> Result<()> {
    let bytes = view()?;
    report_size("session view reply", bytes.len());
    // One warm-up projection, so no sample pays for a first allocation.
    assert_eq!(project(&bytes)?, PANES);
    let mut projection = Samples::new("pane projection", PROJECTIONS);
    for _ in 0..PROJECTIONS {
        let start = Instant::now();
        assert_eq!(project(&bytes)?, PANES);
        projection.push(start.elapsed());
    }
    let p95 = projection.report();
    eprintln!("PERF rex pane projection panes={PANES} projections={PROJECTIONS}");
    let Some(budget) = budget_micros("SPACEPORT_REX_PERF_PROJECTION_US") else {
        return Ok(());
    };
    assert!(
        p95 <= budget,
        "projecting a session costs {p95:.1} us at p95, over the {budget:.1} us budget"
    );
    eprintln!("PERF rex PASS pane projection budget_us={budget:.1}");
    Ok(())
}
