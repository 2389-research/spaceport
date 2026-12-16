use super::*;

/// `count` distinct tags, each as long as a tag may be.
fn longest(count: usize) -> Vec<String> {
    "abcdefghij"
        .chars()
        .take(count)
        .map(|letter| format!("{letter}{}", "x".repeat(MAX_TAG_CHARS - 1)))
        .collect()
}

#[test]
fn eight_tags_of_the_longest_length_are_within_the_limits() {
    let tags = longest(MAX_TAGS);
    assert!(tags.iter().all(|tag| tag.chars().count() == MAX_TAG_CHARS));
    assert!(within_limits(&tags));
    assert!(within_limits(longest(MAX_TAGS - 1)));
}

#[test]
fn a_tag_past_the_count_is_refused_and_a_repeated_one_is_not() {
    let tags = longest(MAX_TAGS);
    assert!(!within_limits(
        tags.iter().map(String::as_str).chain(["one more"])
    ));

    let mut repeated = longest(MAX_TAGS);
    repeated.push(repeated[0].to_uppercase());
    assert!(within_limits(&repeated), "two spellings are one tag");
}

#[test]
fn a_tag_keeps_its_whitespace_collapsed_before_the_length_counts() {
    let longest = "x".repeat(MAX_TAG_CHARS);
    assert!(within_limits([&*longest]));
    assert!(!within_limits([format!("{longest}x")]));

    // Whitespace collapses first, so only the words count.
    let spaced = format!("  {}   {}  ", "x".repeat(MAX_TAG_CHARS - 6), "y".repeat(5));
    assert_eq!(
        normalized(&spaced).unwrap().chars().count(),
        MAX_TAG_CHARS,
        "the words alone reach the limit"
    );
    assert!(within_limits([spaced]));

    // A word with a control character drops, so it adds no length.
    let dropped = format!("keep {}\u{7}{}", "x".repeat(MAX_TAG_CHARS), "z".repeat(5));
    assert!(within_limits([dropped]));
}

#[test]
fn empty_tags_do_not_use_a_place() {
    let mut tags = longest(MAX_TAGS);
    tags.push(String::new());
    tags.push("   ".to_owned());
    assert!(within_limits(&tags));
}
