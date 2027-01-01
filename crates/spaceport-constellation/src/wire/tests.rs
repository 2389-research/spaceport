//! One bounded answer's bytes read into whole signed records, and every chunk
//! or tail that is not one.
use super::*;
use spaceport_control_protocol::presence::{Counts, Presence, SigningKey, Tier};

const NOW: u64 = 1_700_000_000;

fn failed(what: &str, error: impl std::fmt::Display) -> ! {
    panic!("{what}: {error}")
}

fn signing() -> SigningKey {
    SigningKey::generate().unwrap_or_else(|error| failed("this machine made no key", error))
}

fn record_bytes(key: &SigningKey, sequence: u64) -> Vec<u8> {
    let presence = Presence {
        instance: key.instance(),
        tier: Tier::Presence,
        counts: Counts::default(),
        issued_at: NOW,
        expires_at: NOW + 90,
        sequence,
    };
    PresenceRecord::sign(presence, key)
        .unwrap_or_else(|error| failed("a record signed", error))
        .to_bytes()
        .to_vec()
}

#[test]
fn an_empty_answer_holds_no_record_and_no_unreadable() {
    let answer = read_answer(&[]);
    assert!(answer.records.is_empty());
    assert_eq!(answer.unreadable, 0);
}

#[test]
fn a_whole_record_is_read_and_trailing_bytes_are_one_unreadable() {
    let key = signing();
    let mut bytes = record_bytes(&key, 1);
    bytes.extend_from_slice(b"tail");

    let answer = read_answer(&bytes);
    assert_eq!(answer.records.len(), 1);
    assert_eq!(answer.records[0].presence().instance, key.instance());
    assert_eq!(answer.unreadable, 1);
}

#[test]
fn a_chunk_that_is_not_a_record_is_unreadable_and_its_neighbour_still_reads() {
    let key = signing();
    let mut bytes = vec![0; MAX_BYTES];
    bytes.extend_from_slice(&record_bytes(&key, 1));

    let answer = read_answer(&bytes);
    assert_eq!(answer.records.len(), 1);
    assert_eq!(answer.unreadable, 1);
}

#[test]
fn a_chunk_whose_signature_does_not_match_is_unreadable() {
    let key = signing();
    let mut bytes = record_bytes(&key, 1);
    // The first count byte is inside the signed body, so the signature no
    // longer covers these bytes.
    bytes[34] ^= 0xff;

    let answer = read_answer(&bytes);
    assert!(answer.records.is_empty());
    assert_eq!(answer.unreadable, 1);
}

#[test]
fn a_chunk_with_an_invalid_or_max_lifetime_is_unreadable() {
    let valid = signing();
    let stretched = signing();
    let empty = signing();
    let stretched_record = PresenceRecord::sign(
        Presence {
            instance: stretched.instance(),
            tier: Tier::Presence,
            counts: Counts::default(),
            issued_at: NOW,
            expires_at: u64::MAX,
            sequence: 1,
        },
        &stretched,
    )
    .unwrap_or_else(|error| failed("a record signed", error));
    let empty_record = PresenceRecord::sign(
        Presence {
            instance: empty.instance(),
            tier: Tier::Presence,
            counts: Counts::default(),
            issued_at: NOW,
            expires_at: NOW,
            sequence: 1,
        },
        &empty,
    )
    .unwrap_or_else(|error| failed("a record signed", error));

    let mut bytes = stretched_record.to_bytes().to_vec();
    bytes.extend_from_slice(&empty_record.to_bytes());
    bytes.extend_from_slice(&record_bytes(&valid, 1));

    let answer = read_answer(&bytes);
    assert_eq!(answer.records.len(), 1);
    assert_eq!(answer.records[0].presence().instance, valid.instance());
    assert_eq!(answer.unreadable, 2);
}
