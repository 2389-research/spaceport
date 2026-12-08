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
fn an_unclosed_tilde_fence_runs_to_the_end() {
    let lines = agent("~~~text\n::next Keep this\nlast line");
    let shown = plain(&lines);
    assert_eq!(shown[1], "  ::next Keep this");
    assert_eq!(shown[2], "  last line");
    assert_eq!(lines[1].style.fg, Some(Color::Green));
    assert_eq!(lines[2].style.fg, Some(Color::Green));
}
