// ABOUTME: Check a proposed SSH alias verifies only as the expected server and account.
// ABOUTME: Prove a mismatch or an invalid alias or label saves nothing and dials nothing.
use super::*;

#[test]
fn a_proposed_alias_must_be_an_ssh_target_before_anything_dials() {
    for refused in [
        "",
        "   ",
        "-V",
        "https://studio.example.ts.net",
        "unix:///run/user/1000/rex/server.sock",
        "local://",
    ] {
        assert!(
            matches!(
                proposed(refused, "Lab", "machine", "alex", Weak::new()),
                Err(Error::Invalid)
            ),
            "{refused:?} was proposed"
        );
    }
    // A template SSH alias reaches the same check without a remote address.
    assert_eq!(address("alex@lab").unwrap_or_default(), "alex@lab");
}

#[test]
fn a_proposed_pin_matches_only_the_expected_host_id_and_account() {
    let pin = serde_json::to_vec(&probe()).unwrap();
    let host = proposed_pin("lab", "Lab", "machine", "alex", &pin)
        .unwrap_or_else(|error| panic!("expected identity refused: {error}"));
    assert_eq!(host.target, "lab");
    assert_eq!(host.label, "Lab");
    assert_eq!(host.account(), "alex");
    assert_eq!(host.host_id(), "machine");
    // A proposal is a confirmation, never a saved device or an automatic one.
    assert!(!host.automatic);
    assert!(host.enabled);
    assert!(!host.unconfirmed);
    for (host_id, account) in [("other", "alex"), ("machine", "pat"), ("other", "pat")] {
        assert!(
            matches!(
                proposed_pin("lab", "Lab", host_id, account, &pin),
                Err(Error::Identity)
            ),
            "{host_id}/{account} was taken as the expected identity"
        );
    }
}

#[test]
fn a_proposed_label_other_server_and_malformed_pin_are_refused() {
    let pin = serde_json::to_vec(&probe()).unwrap();
    assert!(matches!(
        proposed_pin("lab", "Lab\u{202e}", "machine", "alex", &pin),
        Err(Error::Label(_) | Error::Invalid)
    ));
    assert!(matches!(
        proposed_pin("lab", "Lab", "machine", "alex", b"{}"),
        Err(Error::Probe(_))
    ));
    // The pin names another listener than an SSH target answers at.
    let mut elsewhere = probe();
    elsewhere["endpoint"] = json!("unix:///other/server.sock");
    assert!(matches!(
        proposed_pin(
            "lab",
            "Lab",
            "machine",
            "alex",
            &serde_json::to_vec(&elsewhere).unwrap()
        ),
        Err(Error::Identity)
    ));
}

#[test]
fn a_proposal_saves_nothing_to_the_catalog() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path().join("state");
    let pin = serde_json::to_vec(&probe())?;
    let host = proposed_pin("lab", "Lab", "machine", "alex", &pin)?;
    assert!(load_from(&dir)?.is_empty());
    // Only a save adds it, and that is the Add Device path the person answers.
    save_in(&dir, &host)?;
    assert_eq!(load_from(&dir)?, [host]);
    Ok(())
}

#[test]
fn a_proposed_alias_dials_nothing_when_its_request_is_already_gone() {
    // A ticket with no owner is a request the caller dropped: the SSH dial
    // refuses it before spawning anything.
    let ended = Arc::new(());
    let ticket = Arc::downgrade(&ended);
    drop(ended);
    assert!(matches!(
        proposed("alex@lab", "Lab", "machine", "alex", ticket),
        Err(Error::Probe(_))
    ));
}
