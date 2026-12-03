#![allow(clippy::unwrap_used)]

//! What a masked field tells the platform input system: mask characters in
//! place of the secret, while composition still edits the real text.

use super::*;

/// The text the input system reads for UTF-16 `range`, and the range it
/// was told that text covers.
fn read(
    input: &gpui::Entity<SearchInput>,
    range: Range<usize>,
    cx: &mut gpui::VisualTestContext,
) -> (Option<String>, Option<Range<usize>>) {
    cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            let mut actual = None;
            let text = input.text_for_range(range, &mut actual, window, cx);
            (text, actual)
        })
    })
}

fn masked_field<'a>(
    text: &str,
    cx: &'a mut gpui::TestAppContext,
) -> (gpui::Entity<SearchInput>, &'a mut gpui::VisualTestContext) {
    let (input, cx) = cx.add_window_view(|_, cx| SearchInput::new(cx));
    input.update(cx, |input, cx| {
        input.set_masked(true, cx);
        input.edit.replace(None, text, false, None, Newlines::Strip);
    });
    (input, cx)
}

#[gpui::test]
fn a_masked_field_gives_the_input_system_only_mask_characters(cx: &mut gpui::TestAppContext) {
    // An astral character is two UTF-16 units; the mask keeps the length the
    // input system counts in, so its offsets still line up.
    let (input, cx) = masked_field("pa\u{1f600}ss", cx);
    let (text, actual) = read(&input, 0..6, cx);
    assert_eq!(actual, Some(0..6));
    let text = text.unwrap_or_default();
    assert!(text.chars().all(|c| c == '*'), "{text:?}");
    assert!(!text.contains("pa") && !text.contains("ss"));
    assert_eq!(text.encode_utf16().count(), 6);
    let (part, _) = read(&input, 1..2, cx);
    assert_eq!(part.as_deref(), Some("*"));
}

#[gpui::test]
fn composition_still_edits_a_masked_field(cx: &mut gpui::TestAppContext) {
    let (input, cx) = masked_field("pw", cx);
    cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "\u{65e5}", Some(1..1), window, cx);
            assert_eq!(input.marked_text_range(window, cx), Some(2..3));
            input.replace_text_in_range(None, "\u{65e5}\u{672c}", window, cx);
            assert!(!input.is_composing());
            assert_eq!(input.text(), "pw\u{65e5}\u{672c}");
        })
    });
    let (text, _) = read(&input, 0..4, cx);
    assert_eq!(text.as_deref(), Some("****"));
}
