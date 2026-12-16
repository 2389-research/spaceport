// ABOUTME: Exercises which drafts one quit keeps when a tie decides the last room.
// ABOUTME: Visits the same windows in both orders, at the count and byte limits.
use super::*;

/// One window at the quit boundary: the chat it shows, whose composer holds
/// `text` and which is owed `owed` prompts carrying those same words.
fn window(target: &Target, text: &str, owed: usize) -> (Chats, Drafted) {
    let mut chats = chats_showing(target);
    for _ in 0..owed {
        chats
            .pane_mut(&target.pane_id)
            .unwrap()
            .outbox
            .restore(held(&sent(text, &[], NOW), target));
    }
    (chats, drafted(target, text))
}

/// Fits one quit pass: every window contributes at `NOW`, in the order `order`
/// names, and nothing fits until the last one has contributed.
fn quit_pass(store: &mut Store, windows: &mut [(Chats, Drafted)], order: &[usize]) {
    store.begin_quit_batch();
    for index in order {
        let (chats, drafted) = &mut windows[*index];
        chats
            .save_drafts(store, std::slice::from_ref(&*drafted), NOW)
            .unwrap();
    }
    store.merge_quit_batch(NOW).unwrap();
}

/// Saves what each of `seats` holds before the quit pass visits anything, as
/// the polls of a launch that is still running would have, and answers them.
fn presave(store: &mut Store, seats: &[Target], text: &str, owed: usize) {
    for seat in seats {
        let (mut chats, drafted) = window(seat, text, owed);
        chats
            .save_drafts(store, std::slice::from_ref(&drafted), NOW)
            .unwrap();
    }
}

/// The records the file at `path` holds, as the next launch reads them, ordered
/// so two runs compare as the same set.
fn saved(path: &Path) -> Vec<(Target, String)> {
    let saved: Vec<_> = draft_store::parse(&fs::read(path).unwrap(), NOW)
        .unwrap()
        .into_iter()
        .map(|record| (record.target, record.draft))
        .collect();
    by_pane(saved)
}

/// The seats a store holds before a quit saves more than the file has room for.
fn seats(count: usize) -> Vec<Target> {
    (0..count)
        .map(|index| target(&format!("saved-{index}"), A))
        .collect()
}

#[test]
fn a_quit_at_the_count_limit_keeps_one_set_whatever_window_it_visits_first() {
    let forward = count_limited(&[0, 1]);
    let reverse = count_limited(&[1, 0]);
    assert_eq!(forward.len(), MAX_RETAINED);
    assert_eq!(forward, reverse);
}

/// What one quit keeps of two windows when the store already holds a record
/// for every pane the file may keep but one, all stamped alike.
fn count_limited(order: &[usize]) -> Vec<(Target, String)> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let mut store = Store::at(Some(path.clone()), NOW);
    presave(&mut store, &seats(MAX_RETAINED - 1), "saved", 0);
    let mut windows = [
        window(&target("p1", A), "first", 0),
        window(&target("p2", A), "second", 0),
    ];
    quit_pass(&mut store, &mut windows, order);
    store.finish();
    saved(&path)
}

#[test]
fn a_quit_at_the_count_limit_separates_two_revisions_of_one_target() {
    let forward = two_revisions(&[0, 1]);
    let reverse = two_revisions(&[1, 0]);
    assert_eq!(forward.len(), MAX_RETAINED);
    // Both windows show one chat holding words of its own, so a key naming the
    // target alone would leave the file keeping whichever window came first.
    assert_eq!(forward, reverse);
}

/// What one quit keeps of two windows on one chat, when the file has room for
/// one record more.
fn two_revisions(order: &[usize]) -> Vec<(Target, String)> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let mut store = Store::at(Some(path.clone()), NOW);
    presave(&mut store, &seats(MAX_RETAINED - 1), "saved", 0);
    let chat = target("p1", A);
    let mut windows = [window(&chat, "first", 0), window(&chat, "second", 0)];
    quit_pass(&mut store, &mut windows, order);
    store.finish();
    saved(&path)
}

#[test]
fn a_quit_at_the_byte_limit_keeps_one_set_whatever_window_it_visits_first() {
    let forward = byte_limited(&[0, 1]);
    let reverse = byte_limited(&[1, 0]);
    assert_eq!(forward, reverse);
}

/// What one quit keeps when two saved records already fill most of the file
/// and each window holds more than the room they leave.
fn byte_limited(order: &[usize]) -> Vec<(Target, String)> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let mut store = Store::at(Some(path.clone()), NOW);
    let long = "x".repeat(MAX_TEXT_BYTES);
    let seats = seats(2);
    presave(&mut store, &seats, &long, MAX_UNANSWERED);
    let mut windows = [
        window(&target("p1", A), &long, MAX_UNANSWERED),
        window(&target("p2", A), &long, MAX_UNANSWERED),
    ];
    let candidates = seats.len() + windows.len();
    quit_pass(&mut store, &mut windows, order);
    store.finish();
    let saved = saved(&path);
    assert!(
        saved.len() < candidates,
        "the file had room for every record: {}",
        saved.len()
    );
    saved
}
