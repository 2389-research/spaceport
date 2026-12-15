// ABOUTME: Checks chat behavior against synthetic transcript fixtures.
// ABOUTME: Keeps lifecycle and rendering expectations explicit at the test boundary.
//! A tool call stays quiet beside the reply: a muted title without its
//! code ticks, cut after a couple of lines.

use super::*;

fn call(title: &str) -> Entry {
    Entry {
        id: EntryId(1),
        kind: EntryKind::Tool(Tool {
            call_id: "c".to_owned(),
            content: Vec::new(),
            kind: ToolKind::Execute,
            locations: Vec::new(),
            parent: None,
            started_ms: None,
            status: ToolStatus::Completed,
            title: title.to_owned(),
            detail: None,
        }),
    }
}

/// The same call, carrying what its agent said about it.
fn with_detail(title: &str, detail: ToolDetail) -> Entry {
    let Entry {
        id,
        kind: EntryKind::Tool(mut tool),
    } = call(title)
    else {
        unreachable!("a call is a tool entry")
    };
    tool.detail = Some(Box::new(detail));
    Entry {
        id,
        kind: EntryKind::Tool(tool),
    }
}

#[test]
fn a_command_title_is_muted_and_loses_its_ticks() {
    let lines = entry(&call("`git status --short`"), 40, true);
    assert_eq!(plain(&lines)[0], "✓ git status --short");
    assert_eq!(lines[0].spans[0].style.fg, Some(Color::Green));
    assert_eq!(lines[0].spans[1].style.fg, Some(Color::DarkGray));
    assert!(
        !lines[0].spans[1]
            .style
            .add_modifier
            .contains(Modifier::BOLD)
    );
}

#[test]
fn ticks_inside_a_title_are_kept() {
    let lines = plain(&entry(&call("`a` then `b`"), 40, true));
    assert_eq!(lines[0], "✓ `a` then `b`");
}

#[test]
fn a_long_command_is_cut_after_two_lines() {
    let title = format!("`{}`", "word ".repeat(40));
    let lines = plain(&entry(&call(&title), 30, true));
    assert_eq!(lines.len(), TITLE_LINES + 1, "{lines:?}");
    let last = &lines[TITLE_LINES - 1];
    assert!(last.ends_with('…'), "{last}");
    assert!(last.chars().count() <= 30, "{last}");
}

#[test]
fn a_call_with_nothing_else_to_show_shows_what_it_was_given() {
    let detail = ToolDetail {
        input: Some(ToolPayload {
            cut: false,
            text: "{\n  \"widget\": 3\n}".to_owned(),
        }),
        ..ToolDetail::default()
    };
    let lines = plain(&entry(&with_detail("teleport", detail), 40, true));
    assert_eq!(lines[1], "  │ {");
    assert_eq!(lines[2], "  │   \"widget\": 3");
    assert_eq!(lines[3], "  │ }");
}

#[test]
fn a_call_that_shows_its_output_keeps_its_input_quiet() {
    let mut shown = with_detail(
        "Read",
        ToolDetail {
            input: Some(ToolPayload {
                cut: false,
                text: "hidden input".to_owned(),
            }),
            ..ToolDetail::default()
        },
    );
    let EntryKind::Tool(tool) = &mut shown.kind else {
        unreachable!("a call is a tool entry");
    };
    tool.content = vec![ToolContent::Text {
        text: "shown output".to_owned(),
    }];
    let lines = plain(&entry(&shown, 40, true));
    assert!(lines.iter().any(|line| line.contains("shown output")));
    assert!(!lines.iter().any(|line| line.contains("hidden input")));
}

#[test]
fn a_cut_payload_and_an_exit_status_are_marked() {
    let detail = ToolDetail {
        exit_code: Some(2),
        input: Some(ToolPayload {
            cut: true,
            text: "pressed".to_owned(),
        }),
        ..ToolDetail::default()
    };
    let lines = plain(&entry(&with_detail("Run", detail), 40, true));
    assert_eq!(lines[1], "  exit 2");
    assert_eq!(lines[2], "  │ pressed");
    assert_eq!(lines[3], "  │ … cut");
}

#[test]
fn a_payload_past_a_few_lines_says_how_many_are_left_out() {
    let detail = ToolDetail {
        input: Some(ToolPayload {
            cut: false,
            text: (1..=TOOL_LINES + 2)
                .map(|index| format!("line {index}"))
                .collect::<Vec<_>>()
                .join("\n"),
        }),
        ..ToolDetail::default()
    };
    let lines = plain(&entry(&with_detail("teleport", detail), 40, true));
    assert_eq!(lines[TOOL_LINES + 1], "  │ … 2 more lines");
}
