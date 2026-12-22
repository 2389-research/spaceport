// ABOUTME: Check a readdressed record keeps the marker its manual Connect landing reads.
// ABOUTME: Prove a move marks the device, and answering its question leaves it marked.
use super::*;

#[test]
fn a_readdressed_record_stays_moved_after_its_question_is_answered() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    assert!(!host("lab", "Lab").moved());
    let moved = update_in(
        dir,
        Mutation::Readdress {
            addressed: host("bench", "Lab"),
            target: "lab".into(),
        },
    )?;
    assert!(moved[0].moved());
    assert!(moved[0].unconfirmed);
    assert!(!moved[0].automatic);
    let answered = update_in(
        dir,
        Mutation::ConfirmConnect {
            decision: moved[0].decision.clone(),
            target: "bench".into(),
        },
    )?;
    // The answer clears the question, not the marker the landing reads, and
    // it does not turn unattended dialing back on.
    assert!(!answered[0].unconfirmed);
    assert!(answered[0].moved());
    assert!(!answered[0].automatic);
    Ok(())
}
