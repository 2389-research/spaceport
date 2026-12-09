//! A workspace whose daemon reports its own numbers: the `$name` rows a
//! `view.toml` configures read those tokens, a threshold rule colours them,
//! and a value the daemon stops reporting drops its line instead of the row.

use super::*;

/// `#f38ba8`, the hot colour these rows use.
const HOT: u32 = 0xf38ba8;

/// The spaces layout a `view.toml` configures, as the app reads that file.
fn view_layout(text: &str) -> SpaceLayout {
    SidebarLayout::from_daemon_config(&text.parse().unwrap())
        .unwrap()
        .spaces
}

/// The rows one workspace paints, from the tokens reported for it.
fn reported_rows(layout: &SpaceLayout, tokens: &[(String, String)]) -> Vec<Vec<ResolvedToken>> {
    space_rows(
        layout,
        SpaceContext {
            label: "herdr",
            branch: Some("main"),
            status: AgentStatus::Working,
            tokens,
            indented: false,
        },
        status_text,
    )
}

fn reported(cpu: &str, mem: &str) -> [(String, String); 2] {
    [
        ("cpu".to_owned(), cpu.to_owned()),
        ("mem".to_owned(), mem.to_owned()),
    ]
}

#[test]
fn reported_cpu_and_memory_paint_under_their_threshold_rules() {
    let layout = view_layout(
        r##"[ui.sidebar.spaces]
rows = [
    ["workspace", { token = "$cpu", rules = [{ lt = 20, dim = true }, { gt = 90, fg = "#f38ba8" }] }],
    [{ token = "$mem", rules = [{ gt = 90, fg = "#f38ba8" }] }],
]"##,
    );
    let rows = reported_rows(&layout, &reported("12", "96"));
    assert_eq!(texts(&rows), [vec!["herdr", "12"], vec!["96"]]);
    assert_eq!(
        rows[0][1].style,
        TokenStyle {
            fg: None,
            bold: None,
            dim: Some(true)
        },
        "below the idle threshold the number dims"
    );
    let rows = reported_rows(&layout, &reported("95", "96"));
    assert_eq!(
        rows[0][1].style,
        TokenStyle {
            fg: Some(HOT),
            bold: None,
            dim: None
        },
        "past the hot threshold the number takes the rule's colour"
    );
    assert_eq!(rows[1][0].style.fg, Some(HOT));
}

#[test]
fn a_workspace_that_stops_reporting_tokens_drops_its_lines() {
    let layout = view_layout(
        r#"[ui.sidebar.spaces]
rows = [["workspace"], [{ token = "$cpu", dim = true }], ["$mem"]]"#,
    );
    // Nothing reported: the workspace's own row stands alone.
    assert_eq!(texts(&reported_rows(&layout, &[])), [vec!["herdr"]]);
    // A partial report paints only the line the daemon sent a value for.
    let cpu = [("cpu".to_owned(), "12".to_owned())];
    let rows = reported_rows(&layout, &cpu);
    assert_eq!(texts(&rows), [vec!["herdr"], vec!["12"]]);
    assert_eq!(rows[1][0].style.dim, Some(true));
    // With every configured row gone, the workspace keeps one blank line to
    // click rather than disappearing from the list.
    let only_reported = view_layout(
        r#"[ui.sidebar.spaces]
rows = [["$cpu"], ["$mem"]]"#,
    );
    let rows = reported_rows(&only_reported, &[]);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].is_empty(), "expected one blank row, got {rows:?}");
}
