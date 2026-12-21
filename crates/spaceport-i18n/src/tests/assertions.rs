use crate::assertions::assert_no_wire_words;
use std::fmt;

#[derive(Debug)]
struct Said(&'static str);

impl fmt::Display for Said {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

/// A `Display` sentence a person reads may name no wire word.
#[test]
fn display_text_without_wire_words_passes() {
    assert_no_wire_words(&[Said("The pane closed.")]);
}

/// A `Display` sentence that names a wire word fails the check.
#[test]
#[should_panic(expected = "surface in")]
fn a_wire_word_in_display_text_fails() {
    assert_no_wire_words(&[Said("The surface closed.")]);
}
