// ABOUTME: Pins ID-02: distinct suffixes, their extension, their retention and the tie code.
// ABOUTME: Covers the base-32 code, reordering, filtering and a shared full digest.
use super::*;

use allocator::Owner;
use collision::{SHORTEST, Suffixes, code, settle};
use hash::owner_hash;
use label::Label;

/// The scope the owners below are keyed in.
const SCOPE: &str = "spaceport-demo";

/// One pane's label, as ID-01 built it.
fn label(headline: &str, host: &str, tab: Option<usize>) -> Label {
    Label {
        compact: String::new(),
        headline: headline.to_owned(),
        host: host.to_owned(),
        tab,
        unnamed: false,
    }
}

/// The label two panes read alike: one name, one host, one tab.
fn alike() -> Label {
    label("tinyboi", "AT", Some(1))
}

fn owner(id: &str) -> Owner {
    Owner::new(SCOPE, id)
}

fn digest(id: &str) -> u32 {
    owner_hash(SCOPE, id)
}

/// Each owner with the code the window gave it, so two orders are compared as
/// answers about owners rather than about positions.
fn answers(entries: &[(Owner, Label)], codes: &[Option<String>]) -> Vec<(String, Option<String>)> {
    let mut answers: Vec<(String, Option<String>)> = entries
        .iter()
        .zip(codes)
        .map(|((owner, _), code)| (owner.id.clone(), code.clone()))
        .collect();
    answers.sort();
    answers
}

#[test]
fn a_code_is_base_32_and_extends_itself() {
    assert_eq!(SHORTEST, 2);
    assert_eq!(code(0, SHORTEST), "00");
    assert_eq!(code(u32::MAX, 3), "ZZZ");
    assert!(code(digest("pane-11"), 3).starts_with(&code(digest("pane-11"), SHORTEST)));
    // A request shorter than two is answered at two, and seven characters hold
    // every bit of the digest.
    assert_eq!(code(0, 0).chars().count(), SHORTEST);
    assert_eq!(code(0, 99).chars().count(), 7);
    for byte in code(u32::MAX, 7).bytes() {
        assert!(b"0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(&byte));
    }
}

/// ID-02's example: two panes called `tinyboi` on `AT` in tab 1 take a middle
/// dot and two base-32 characters derived from their own stable keys.
#[test]
fn two_panes_with_one_name_host_and_tab_gain_distinct_suffixes() {
    let entries = [(owner("pane-1"), alike()), (owner("pane-2"), alike())];
    let codes = Suffixes::new().resolve(&entries);
    assert_eq!(
        entries[0].1.shown(codes[0].as_deref()),
        "AT tinyboi #1 \u{b7} 6M"
    );
    assert_eq!(
        entries[1].1.shown(codes[1].as_deref()),
        "AT tinyboi #1 \u{b7} 53"
    );
    assert_eq!(
        entries[0].1.normalized(),
        entries[1].1.normalized(),
        "the two labels read alike before a suffix"
    );
}

#[test]
fn a_unique_label_holds_no_suffix() {
    let entries = [(owner("pane-1"), alike())];
    assert_eq!(Suffixes::new().resolve(&entries), vec![None]);
}

/// ID-01's Tab row, at the point the suffix is allocated: a label the sidebar
/// shows no tab number for takes a suffix even when it names its pane and
/// nothing else reads alike. The same label beside a tab number holds none.
#[test]
fn a_label_without_a_tab_number_takes_a_suffix() {
    let tabless = label("tinyboi", "AT", None);
    let tabbed = label("indigo", "AT", Some(1));
    assert!(tabless.needs_suffix());
    assert!(!tabbed.needs_suffix());
    let entries = [(owner("pane-1"), tabless), (owner("pane-2"), tabbed)];
    let codes = Suffixes::new().resolve(&entries);
    assert_eq!(codes[0].as_deref(), Some("6M"));
    assert_eq!(codes[1], None);
}

/// A title that reads like another pane's finished label is told apart by its
/// own code rather than by the label comparison: the mimic has no tab number,
/// so ID-01's omitted-tab rule gives it a suffix. The settling pass is the
/// bound behind that and is pinned on its own below.
#[test]
fn a_title_that_mimics_a_suffixed_label_is_told_apart_by_its_own_code() {
    let entries = [
        (owner("pane-1"), alike()),
        (owner("pane-2"), label("tinyboi #1 \u{b7} 6M", "AT", None)),
    ];
    assert_ne!(
        entries[0].1.normalized(),
        entries[1].1.normalized(),
        "the mimic is not a label collision on its own"
    );
    let codes = Suffixes::new().resolve(&entries);
    // pane-1 reads alike with nobody and shows its tab, so it holds no code.
    assert_eq!(codes[0], None);
    // pane-2 has no tab number, so it takes the shortest code of its own key.
    assert_eq!(
        codes[1].as_deref(),
        Some(code(digest("pane-2"), SHORTEST).as_str())
    );
    let first = entries[0].1.shown(codes[0].as_deref());
    let second = entries[1].1.shown(codes[1].as_deref());
    assert_ne!(first, second, "{first} reads {}", second);
}

/// The settling pass on its own: two entries whose shown texts collide are
/// separated by extending the later owner's code, which a retained code and a
/// title read as text can produce.
#[test]
fn the_settling_pass_extends_a_code_that_reads_like_another_text() {
    let entries = [(owner("pane-1"), alike()), (owner("pane-2"), alike())];
    let mut codes = vec![Some("6M".to_owned()), Some("6M".to_owned())];
    settle(&entries, &mut codes);
    assert_eq!(codes[0].as_deref(), Some("6M"));
    assert_eq!(
        codes[1].as_deref(),
        Some(code(digest("pane-2"), SHORTEST + 1).as_str())
    );
}

/// A label that is only the caller's word for an unnamed pane takes a suffix
/// even when nothing reads alike.
#[test]
fn an_unnamed_label_takes_its_own_suffix() {
    let mut unnamed = alike();
    unnamed.unnamed = true;
    let codes = Suffixes::new().resolve(&[(owner("pane-1"), unnamed)]);
    assert_eq!(codes[0].as_deref(), Some("6M"));
}

/// The code extends while the collision lasts: two keys whose codes start
/// alike take two and then three characters.
#[test]
fn a_code_extends_while_the_collision_persists() {
    let entries = [(owner("pane-11"), alike()), (owner("pane-32"), alike())];
    let codes = Suffixes::new().resolve(&entries);
    let shared = code(digest("pane-11"), SHORTEST);
    assert_eq!(codes[0].as_deref(), Some(shared.as_str()));
    let extended = code(digest("pane-32"), SHORTEST + 1);
    assert_eq!(codes[1].as_deref(), Some(extended.as_str()));
}

/// Reordering, resizing, filtering and folding all leave a suffix where it was:
/// the window answers about the owners, never about the list.
#[test]
fn suffixes_survive_reordering_resizing_filtering_and_folding() {
    let entries = [
        (owner("pane-1"), alike()),
        (owner("pane-2"), alike()),
        (owner("pane-3"), label("indigo", "AT", Some(1))),
    ];
    let mut suffixes = Suffixes::new();
    let first = suffixes.resolve(&entries);
    // Drawn again at another size, and then with the one distinct pane
    // filtered out of the comparison, the alike panes keep their suffixes.
    assert_eq!(
        answers(&entries, &suffixes.resolve(&entries)),
        answers(&entries, &first)
    );
    assert_eq!(
        answers(&entries[..2], &suffixes.resolve(&entries[..2])),
        answers(&entries[..2], &first[..2])
    );
    // The same set in another order, and in a window that never drew the first
    // order, answers the same way.
    let mut reversed = entries.to_vec();
    reversed.reverse();
    assert_eq!(
        answers(&reversed, &suffixes.resolve(&reversed)),
        answers(&entries, &first)
    );
    assert_eq!(
        answers(&reversed, &Suffixes::new().resolve(&reversed)),
        answers(&entries, &first)
    );
}

/// An allocated suffix stays while its pane exists, even once nothing reads
/// alike: a neighbour closing does not take a suffix a reader has learned off
/// the screen. A window that never drew the neighbour allocates none.
#[test]
fn a_pane_keeps_its_code_after_its_neighbour_leaves() {
    let entries = [(owner("pane-1"), alike()), (owner("pane-2"), alike())];
    let mut suffixes = Suffixes::new();
    let kept = suffixes.resolve(&entries)[0]
        .clone()
        .expect("two alike labels take a suffix");
    let survivor = [(owner("pane-1"), alike())];
    assert_eq!(suffixes.resolve(&survivor), vec![Some(kept)]);
    assert_eq!(Suffixes::new().resolve(&survivor), vec![None]);
}

/// A suffix already on screen is kept when a pane joins that would have taken
/// it: the collision resolves around the code the reader has seen.
#[test]
fn an_allocated_suffix_is_kept_when_a_neighbour_joins() {
    let later = owner("pane-32");
    let other = owner("pane-1");
    let mut suffixes = Suffixes::new();
    let first = suffixes.resolve(&[(later.clone(), alike()), (other.clone(), alike())]);
    assert_eq!(
        first[0].as_deref(),
        Some(code(digest("pane-32"), SHORTEST).as_str())
    );
    let entries = [
        (owner("pane-11"), alike()),
        (later, alike()),
        (other, alike()),
    ];
    let codes = suffixes.resolve(&entries);
    // `pane-11` sorts first and reads alike, but `pane-32` keeps its code.
    assert_eq!(
        codes[1].as_deref(),
        Some(code(digest("pane-32"), SHORTEST).as_str())
    );
    assert_eq!(
        codes[0].as_deref(),
        Some(code(digest("pane-11"), SHORTEST + 1).as_str())
    );
    // A window that never drew `pane-32` first answers in canonical order.
    let fresh = Suffixes::new().resolve(&entries);
    assert_eq!(
        fresh[0].as_deref(),
        Some(code(digest("pane-11"), SHORTEST).as_str())
    );
    assert_eq!(
        fresh[1].as_deref(),
        Some(code(digest("pane-32"), SHORTEST + 1).as_str())
    );
}

/// Two keys whose owner hash is the same full 32-bit digest, found by search:
/// no length of a derived code tells them apart (PRD H-02 compares the scoped
/// keys even when `H` matches).
const TIE_A: &str = "pane-1075680";
const TIE_B: &str = "pane-780897";

#[test]
fn a_full_digest_tie_takes_a_reserved_local_code() {
    assert_eq!(digest(TIE_A), digest(TIE_B));
    let entries = [(owner(TIE_A), alike()), (owner(TIE_B), alike())];
    let codes = Suffixes::new().resolve(&entries);
    assert_eq!(codes[0].as_deref(), Some("aa"));
    assert_eq!(codes[1].as_deref(), Some("ab"));
    // A reserved code is lowercase, which no derived code can be.
    assert!(codes.iter().all(|code| {
        code.as_deref()
            .is_some_and(|code| code.chars().all(char::is_lowercase))
    }));
    let reversed = [(owner(TIE_B), alike()), (owner(TIE_A), alike())];
    assert_eq!(
        answers(&reversed, &Suffixes::new().resolve(&reversed)),
        answers(&entries, &codes)
    );
}
