//! `share`: the rows the surface prints, the counts a peer may show, the
//! answers for a refused record, no peer, and the switch off, and the explicit
//! peer tickets read and changed in `share_peers`.
#![allow(clippy::unwrap_used)]
use super::super::exit;
use super::*;
use crate::cli::control::PeerCommand;
use spaceport_constellation::{EndpointAddr, EndpointId};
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

/// One explicit endpoint address on loopback, with a fresh valid endpoint id.
fn endpoint(port: u16) -> EndpointAddr {
    let key = SigningKey::generate().unwrap();
    let id = EndpointId::from_bytes(key.instance().as_bytes()).unwrap();
    EndpointAddr::new(id).with_ip_addr(([127, 0, 0, 1], port).into())
}

fn ticket(addr: &EndpointAddr) -> String {
    spaceport_constellation::ticket_text(addr)
}

/// The config paths a test owns in a temporary directory.
fn config_files() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let config = temp.path().join("config.toml");
    let daemon = temp.path().join("absent.toml");
    (temp, config, daemon)
}

/// `share_peers` as the local overrides file now reads.
fn saved_peers(config: &Path) -> Vec<String> {
    let local = config.with_extension("local.toml");
    let text = std::fs::read_to_string(local).unwrap();
    crate::config::Config::parse(&text).unwrap().share_peers
}

fn refused(result: crate::Result<Output>) -> crate::Error {
    match result {
        Ok(_) => panic!("the command was accepted"),
        Err(error) => error,
    }
}

#[test]
fn peer_add_stores_a_validated_ticket_canonically_and_refuses_a_duplicate_id() {
    let (_temp, config, daemon) = config_files();
    let addr = endpoint(4100);
    let canonical = ticket(&addr);
    let typed = format!("  {canonical}\n");
    let added = peer::peer_at(PeerCommand::Add(typed), &config, &daemon).unwrap();
    assert_eq!(added.status, 0);
    assert!(added.text.contains("Added peer"));
    assert_eq!(saved_peers(&config), vec![canonical.clone()]);

    // A different address for the same endpoint id is still the same peer.
    let other_address =
        ticket(&EndpointAddr::new(addr.id).with_ip_addr(([127, 0, 0, 1], 4101).into()));
    let error = refused(peer::peer_at(
        PeerCommand::Add(other_address),
        &config,
        &daemon,
    ));
    assert!(
        matches!(
            &error,
            crate::Error::Control(crate::control::Error::Rejected {
                code: ErrorCode::InvalidRequest,
                message,
            }) if message.contains("already configured")
        ),
        "{error:?}"
    );
    assert_eq!(saved_peers(&config), vec![canonical]);
}

#[test]
fn peer_add_refuses_malformed_and_addressless_tickets_before_writing() {
    let (_temp, config, daemon) = config_files();
    let id = EndpointId::from_bytes(&[0; 32]).unwrap();
    let addressless = spaceport_constellation::ticket_text(&EndpointAddr::new(id));
    for text in ["not a ticket".to_owned(), addressless] {
        let expected = spaceport_constellation::parse_ticket(&text)
            .unwrap_err()
            .to_string();
        let error = refused(peer::peer_at(PeerCommand::Add(text), &config, &daemon));
        assert_eq!(error.to_string(), expected);
        assert!(!config.with_extension("local.toml").exists());
    }
}

#[test]
fn peer_list_answers_with_short_ids_addresses_and_json() {
    let (_temp, config, daemon) = config_files();
    let empty = peer::peer_at(PeerCommand::List, &config, &daemon).unwrap();
    assert_eq!(empty.status, exit::NOTHING);
    assert_eq!(empty.json, json!({ "peers": [] }));

    let one = endpoint(4100);
    let two = endpoint(4200);
    let first = ticket(&one);
    let second = ticket(&two);
    peer::peer_at(PeerCommand::Add(first.clone()), &config, &daemon).unwrap();
    peer::peer_at(PeerCommand::Add(second.clone()), &config, &daemon).unwrap();

    let listed = peer::peer_at(PeerCommand::List, &config, &daemon).unwrap();
    assert_eq!(listed.status, 0);
    let one_id = one.id.to_string();
    let two_id = two.id.to_string();
    assert!(
        listed
            .text
            .contains(&format!("{}…  ip:127.0.0.1:4100", &one_id[..8]))
    );
    assert!(
        listed
            .text
            .contains(&format!("{}…  ip:127.0.0.1:4200", &two_id[..8]))
    );
    assert_eq!(
        listed.json,
        json!({ "peers": [
            { "ticket": first, "id": one_id },
            { "ticket": second, "id": two_id },
        ] })
    );
}

#[test]
fn peer_remove_matches_a_parsed_id_or_the_exact_text_and_exits_4_when_absent() {
    let (_temp, config, daemon) = config_files();
    let one = endpoint(4100);
    let two = endpoint(4200);
    let first = ticket(&one);
    let second = ticket(&two);
    peer::peer_at(PeerCommand::Add(first.clone()), &config, &daemon).unwrap();
    peer::peer_at(PeerCommand::Add(second.clone()), &config, &daemon).unwrap();

    // A ticket naming the same endpoint id with another address still removes it.
    let same_id = ticket(&EndpointAddr::new(one.id).with_ip_addr(([127, 0, 0, 2], 4999).into()));
    let removed = peer::peer_at(PeerCommand::Remove(same_id), &config, &daemon).unwrap();
    assert_eq!(removed.status, 0);
    assert_eq!(saved_peers(&config), vec![second.clone()]);

    let absent = peer::peer_at(PeerCommand::Remove(first), &config, &daemon).unwrap();
    assert_eq!(absent.status, exit::NOTHING);
    assert!(absent.text.starts_with("No peer "));
    assert_eq!(saved_peers(&config), [second]);
}

#[test]
fn peer_remove_matches_an_unparsed_ticket_by_its_exact_text() {
    let (_temp, config, daemon) = config_files();
    let local = config.with_extension("local.toml");
    std::fs::write(&local, "share_peers = ['junk']\n").unwrap();

    let removed = peer::peer_at(PeerCommand::Remove("junk".into()), &config, &daemon).unwrap();
    assert_eq!(removed.status, 0);
    assert!(saved_peers(&config).is_empty());
}

#[test]
fn agent_count_total_does_not_overflow_on_max_peer_counts() {
    let extreme = Counts {
        working: u32::MAX,
        blocked: 1,
        ..Counts::default()
    };
    let rendered = agents(extreme);
    assert_eq!(
        rendered,
        format!(
            "agents {} · working {}, blocked 1",
            u64::from(u32::MAX) + 1,
            u32::MAX
        )
    );
}
