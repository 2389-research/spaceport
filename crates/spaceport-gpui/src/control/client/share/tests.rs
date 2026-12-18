//! `share`: the rows the surface prints, the counts a peer may show, and the
//! answers for a refused record, no peer, and the switch off.
#![allow(clippy::unwrap_used)]
use super::super::exit;
use super::*;
use spaceport_control_protocol::presence::{Presence, PresenceRecord, SigningKey, Tier};

/// The moment the fixtures are issued, and the window they claim.
const NOW: u64 = 1_700_000_000;
const WINDOW: u64 = 60;

fn signing() -> SigningKey {
    SigningKey::generate().unwrap()
}

fn record(key: &SigningKey, counts: Counts) -> PresenceRecord {
    let presence = Presence {
        instance: key.instance(),
        tier: Tier::Presence,
        counts,
        issued_at: NOW,
        expires_at: NOW + WINDOW,
        sequence: 1,
    };
    PresenceRecord::sign(presence, key).unwrap()
}

fn counts(working: u32, blocked: u32, done: u32, sessions: u32) -> Counts {
    Counts {
        working,
        blocked,
        done,
        sessions,
        ..Counts::default()
    }
}

/// A directory holding `records`, published as the app would publish them.
fn published(root: &Path, records: &[(SigningKey, PresenceRecord)]) {
    let directory = RecordDirectory::in_directory(root);
    for (_, record) in records {
        directory.publish(record).unwrap();
    }
}

/// What a person sees when this instance shares and reads `root`, at the
/// moment the fixtures were issued rather than the clock's.
fn answer(root: &Path) -> Output {
    super::answer(root, NOW).unwrap()
}

#[test]
fn two_instances_are_listed_by_counts_and_nothing_else() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("share");
    let one = signing();
    let two = signing();
    let left = record(&one, counts(2, 0, 1, 2));
    let right = record(&two, counts(1, 1, 0, 1));
    published(&root, &[(one, left), (two, right)]);

    let output = answer(&root);
    let first = format!(
        "{}  sessions 2 · agents 3 · working 2, done 1",
        short(left.presence().instance)
    );
    let second = format!(
        "{}  sessions 1 · agents 2 · working 1, blocked 1",
        short(right.presence().instance)
    );
    // A poll lists instances in the key's own order.
    let (first, second) = if left.presence().instance < right.presence().instance {
        (first, second)
    } else {
        (second, first)
    };
    assert_eq!(
        output.text,
        format!(
            "This Spaceport shares counts only. Nothing here can be changed.\n\
             {first}\n{second}\n2 peers · read-only\ndirectory {}",
            root.display()
        )
    );
    assert_eq!(output.status, 0);
}

#[test]
fn the_json_answer_is_the_counts_and_the_key_it_was_signed_with() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("share");
    let one = signing();
    let held = record(&one, counts(2, 0, 1, 2));
    published(&root, &[(one, held)]);

    assert_eq!(
        answer(&root).json,
        json!({
            "sharing": true,
            "read_only": true,
            "directory": root.display().to_string(),
            "peers": [{
                "instance": held.presence().instance.to_string(),
                "sessions": 2,
                "agents": { "working": 2, "blocked": 0, "done": 1, "idle": 0, "unknown": 0 },
            }],
            "refused": 0,
            "expired": 0,
            "skipped": 0,
        })
    );
}

#[test]
fn a_record_whose_signature_fails_is_counted_and_never_listed() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("share");
    let one = signing();
    let forged = record(&one, counts(1, 0, 0, 1));
    published(&root, &[(one, forged)]);
    let path = root.join(format!("{}.presence", forged.presence().instance));
    let mut bytes = std::fs::read(&path).unwrap();
    let last = bytes.len().saturating_sub(1);
    bytes[last] ^= 0xFF;
    std::fs::write(&path, bytes).unwrap();

    let output = answer(&root);
    assert_eq!(
        output.text,
        format!(
            "This Spaceport shares counts only. Nothing here can be changed.\n\
             No peers yet.\n0 peers · read-only\n1 file was not a readable record\n\
             directory {}",
            root.display()
        )
    );
    assert_eq!(output.status, exit::NOTHING);
    assert_eq!(output.json["refused"], 1);
    assert_eq!(output.json["peers"], json!([]));
}

#[test]
fn nothing_left_in_the_directory_is_an_answer_with_nothing_to_report() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("share");

    let output = answer(&root);
    assert_eq!(output.status, exit::NOTHING);
    assert!(
        output
            .text
            .starts_with("This Spaceport shares counts only.")
    );
    assert!(output.text.contains("No peers yet."));
}

#[test]
fn sharing_off_reads_nothing_and_says_how_to_turn_it_on() {
    let output = off().unwrap();
    assert_eq!(output.status, exit::NOTHING);
    assert!(output.text.contains("Sharing is off"));
    assert!(
        output
            .text
            .contains("spaceport config set share_enabled true")
    );
    assert_eq!(output.json["sharing"], false);
    assert_eq!(output.json["read_only"], true);
    assert_eq!(output.json["peers"], json!([]));
}

#[test]
fn a_record_whose_window_has_passed_is_not_a_peer() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("share");
    let one = signing();
    let lapsed = record(&one, counts(2, 0, 1, 2));
    published(&root, &[(one, lapsed)]);

    // One second past the window the claim stands no more: silence at expiry
    // is revocation, so the row leaves and the answer says how many left.
    let output = super::answer(&root, NOW + WINDOW).unwrap();
    assert_eq!(
        output.text,
        format!(
            "This Spaceport shares counts only. Nothing here can be changed.\n\
             No peers yet.\n0 peers · read-only\n1 record had expired and was left out\n\
             directory {}",
            root.display()
        )
    );
    assert_eq!(output.status, exit::NOTHING);
    assert_eq!(output.json["expired"], 1);
    assert_eq!(output.json["peers"], json!([]));
}
