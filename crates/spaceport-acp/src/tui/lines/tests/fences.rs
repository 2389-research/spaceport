use super::*;

fn agent(text: &str) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    agent_text(&mut lines, text, 60);
    lines
}

#[test]
fn a_tilde_fence_keeps_directive_looking_lines_verbatim() {
    let lines = agent("~~~text\n::next Keep this\n```\n:::effect\n~~~\nafter");
    let shown = plain(&lines);
    assert_eq!(shown[1], "  ::next Keep this");
    assert_eq!(shown[2], "  ```");
    assert_eq!(shown[3], "  :::effect");
    assert_eq!(shown[5], "  after");
    assert!(shown.iter().all(|line| !line.contains("~~~")));
    assert_eq!(lines[1].style.fg, Some(Color::Green));
    assert_eq!(lines[2].style.fg, Some(Color::Green));
    assert_eq!(lines[3].style.fg, Some(Color::Green));
}

#[test]
fn a_backtick_fence_still_renders_as_code() {
    let lines = agent("```text\n::next Keep this\n```\nafter");
    let shown = plain(&lines);
    assert_eq!(shown[1], "  ::next Keep this");
    assert_eq!(shown[3], "  after");
    assert!(shown.iter().all(|line| !line.contains("```")));
    assert_eq!(lines[1].style.fg, Some(Color::Green));
}

#[test]
fn a_backtick_in_the_info_makes_the_line_inline_code_not_a_fence() {
    assert!(Fence::open("```just ci```").is_none());
    assert!(Fence::open("``` `x`").is_none());
    assert!(Fence::open("```rust").is_some());
    assert!(Fence::open("   ```rust").is_some());
    assert!(Fence::open("    ```rust").is_none());
    assert!(Fence::open("``").is_none());
    // A tilde fence keeps its info, backticks and all.
    assert!(Fence::open("~~~ a`b").is_some());
}

#[test]
fn a_reply_opening_with_inline_code_is_prose_not_a_fence() {
    let lines = agent("```just ci``` runs every check.\nThen read the log.");
    assert_eq!(
        plain(&lines),
        ["  just ci runs every check.", "  Then read the log."]
    );
    assert!(lines.iter().all(|line| line.style.fg != Some(Color::Green)));
}

#[test]
fn inline_code_mid_reply_leaves_later_lines_as_prose() {
    let lines = agent("Here:\n```cargo test``` is enough\nand this line is prose");
    assert_eq!(
        plain(&lines),
        [
            "  Here:",
            "  cargo test is enough",
            "  and this line is prose"
        ]
    );
    assert!(lines.iter().all(|line| line.style.fg != Some(Color::Green)));
}

#[test]
fn a_tilde_fence_still_accepts_backticks_in_its_info() {
    let lines = agent("~~~`x`\n::next Keep this\n~~~\nafter");
    let shown = plain(&lines);
    assert_eq!(shown[1], "  ::next Keep this");
    assert_eq!(shown[3], "  after");
    assert_eq!(lines[1].style.fg, Some(Color::Green));
}

#[test]
fn a_four_backtick_fence_still_holds_three_backticks_as_code() {
    let lines = agent("````text\n```\n````\nafter");
    let shown = plain(&lines);
    assert_eq!(shown[1], "  ```");
    assert_eq!(shown[3], "  after");
    assert_eq!(lines[1].style.fg, Some(Color::Green));
}

#[test]
fn an_unclosed_tilde_fence_runs_to_the_end() {
    let lines = agent("~~~text\n::next Keep this\nlast line");
    let shown = plain(&lines);
    assert_eq!(shown[1], "  ::next Keep this");
    assert_eq!(shown[2], "  last line");
    assert_eq!(lines[1].style.fg, Some(Color::Green));
    assert_eq!(lines[2].style.fg, Some(Color::Green));
}
