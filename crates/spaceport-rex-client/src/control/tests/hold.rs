// ABOUTME: Pin an end that can be undone: the field each build takes, one undo, and what its answers mean.
// ABOUTME: Check that the ending connection stays open while held, and that dropping it sends nothing.
use super::layout::{Answer, Served, pin, serve};
use super::*;
use crate::control::hold::request;
use std::os::unix::net::UnixStream;

/// End the fixture session so it can be undone, then act on what is held.
fn held(
    behavior: Answer,
    act: impl FnOnce(Held) -> Result<()>,
) -> Result<(std::result::Result<(), crate::Error>, Served)> {
    let (client, server) = UnixStream::pair()?;
    let handle = std::thread::spawn(move || serve(server, behavior));
    let held = end_undoable(client, &pin(), "session:fixture", || false)?;
    let result = act(held.ok_or(Error::Invalid)?);
    let served = handle.join().map_err(|_| Error::Invalid)??;
    Ok((result, served))
}

fn undos(served: &Served) -> usize {
    let undo = |method: &&String| *method == "client.undo_close";
    served.methods.iter().filter(undo).count()
}

#[test]
fn each_known_build_gets_the_one_field_it_accepts() {
    // Both builds refuse a request that carries the other's field.
    assert_eq!(request("1.0.1"), Some(("undoable", json!(true))));
    assert_eq!(
        request("1.1.0-preview.4"),
        Some(("undoable_for_secs", json!(60)))
    );
    for unknown in ["", "1.0.2", "1.1.0", "2.0.0"] {
        assert_eq!(request(unknown), None, "{unknown}");
    }
}

#[test]
fn an_undo_brings_the_session_back_on_the_connection_that_ended_it() -> Result<()> {
    let (result, served) = held(Answer::Ended, Held::undo)?;
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        served.end,
        json!({"session_id": "session:fixture", "undoable": true})
    );
    assert_eq!(undos(&served), 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn letting_go_sends_no_undo() -> Result<()> {
    let (_, served) = held(Answer::Ended, |held| {
        drop(held);
        Ok(())
    })?;
    assert_eq!(undos(&served), 0, "{:?}", served.methods);
    Ok(())
}

#[test]
fn nothing_left_to_undo_is_an_answer() -> Result<()> {
    let (result, served) = held(Answer::UndoGone, Held::undo)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::UndoExpired))),
        "{result:?}"
    );
    assert_eq!(undos(&served), 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_lost_undo_reply_is_unknown_and_never_resent() -> Result<()> {
    let (result, served) = held(Answer::UndoLost, Held::undo)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::UndoUnknown(_)))),
        "{result:?}"
    );
    assert_eq!(undos(&served), 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn an_undo_that_names_another_session_is_not_confirmed() -> Result<()> {
    let (result, _) = held(Answer::UndoOther, Held::undo)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::UndoUnknown(_)))),
        "{result:?}"
    );
    Ok(())
}

#[test]
fn a_held_end_notices_that_its_connection_closed() -> Result<()> {
    let (client, server) = UnixStream::pair()?;
    let peer = server.try_clone()?;
    let handle = std::thread::spawn(move || serve(server, Answer::Ended));
    let mut held =
        end_undoable(client, &pin(), "session:fixture", || false)?.ok_or(Error::Invalid)?;
    held.tend()?;
    peer.shutdown(std::net::Shutdown::Both)?;
    assert!(held.tend().is_err(), "a closed connection cannot undo");
    let _ = handle.join();
    Ok(())
}
