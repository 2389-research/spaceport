//! The About box's own state: one session an open, the stops its keyboard
//! walks, and the order its Escape stack unwinds in. Read here without a
//! window, because none of it needs one.

use super::*;
use crate::about::demos::Demo;
use crate::about::session::{AboutSession, Control, Copy, Field, Route, Scene};

/// The session one ordinary open starts with.
fn open() -> AboutSession {
    AboutSession::open(false, Demo::Starfield, Field::Ok)
}

/// Two opens of the box never share a token, even on the same scene: late work
/// from an earlier open can tell it outlived its document.
#[test]
fn every_open_takes_a_fresh_token() {
    let first = open();
    let second = open();
    assert_ne!(first.token(), second.token());
    assert_ne!(AboutSession::default().token(), first.token());
    // The token is the session's own; nothing else it holds is shared.
    assert_eq!(first.scene, second.scene);
}

/// Only the controls that need no renderer are offered: a play button over a
/// still and a music toggle that cannot play would each claim an effect they do
/// not have.
#[test]
fn the_stage_offers_only_the_controls_that_need_no_renderer() {
    let offered: Vec<_> = Control::ALL
        .into_iter()
        .filter(|control| control.enabled())
        .collect();
    assert_eq!(offered, [Control::Options, Control::Expand]);
}

/// Tab walks the stops a still can honour, in document order, and wraps; with
/// the stage expanded the document is out of reach, so only what stays on
/// screen keeps a stop.
#[test]
fn tab_walks_the_stops_the_document_offers() {
    let mut session = open();
    let mut walked = Vec::new();
    for _ in 0..Field::ALL.len() {
        session.focused = session.step(false);
        walked.push(session.focused);
    }
    // From OK, a full turn of Tab visits every stop in document order.
    assert_eq!(walked, Field::ALL);
    // Backwards is the same ring the other way: from the stop Tab left it on,
    // a full turn of Shift-Tab arrives at the same place.
    let at = session.focused;
    for _ in 0..Field::ALL.len() {
        session.focused = session.step(true);
    }
    assert_eq!(session.focused, at);

    session.focused = Field::Expand;
    session.toggle_expanded();
    let mut expanded = Vec::new();
    for _ in 0..3 {
        session.focused = session.step(false);
        expanded.push(session.focused);
    }
    assert_eq!(expanded, [Field::Ok, Field::Options, Field::Expand]);
}

/// Escape unwinds the page's own surfaces in the reference's order, and only
/// then belongs to the box: the options first, then the expansion, then the
/// close.
#[test]
fn escape_unwinds_the_options_then_the_expansion() {
    let mut session = open();
    session.toggle_options();
    assert!(session.escape(), "the options are the first surface");
    assert!(!session.options);
    assert!(!session.escape(), "nothing else was open");

    session.toggle_expanded();
    assert!(session.expanded);
    assert!(session.escape());
    assert!(!session.expanded);
    assert!(!session.escape(), "the box itself is the chrome's to close");
}

/// A refused copy marks the version rather than pretending it was written.
#[test]
fn a_refused_copy_marks_the_version() {
    let mut session = open();
    assert_eq!(session.copy, Copy::Idle);
    assert_eq!(session.copy("1.0.0", |_| true), Copy::Copied);
    assert_eq!(session.copy, Copy::Copied);
    assert_eq!(session.copy("1.0.0", |_| false), Copy::Failed);
    assert_eq!(session.copy, Copy::Failed);
    // The version handed over is the version shown.
    let mut written = None;
    session.copy("9.9.9", |version| {
        written = Some(version.to_owned());
        true
    });
    assert_eq!(written.as_deref(), Some("9.9.9"));
}

/// The picker names the still as a still, with its slot, its scene and how many
/// there are: the one fact the transport can honestly state.
#[test]
fn the_picker_names_the_still() {
    let session = open();
    let label = session.still_label();
    assert!(label.contains("01"), "{label}");
    assert!(label.contains(Scene::OuterTrack.name()), "{label}");
    assert!(label.contains("still"), "{label}");
}

/// The development switch picks the animated overlay and nothing else does: the
/// ordinary open is the 1.0 route.
#[test]
fn the_development_switch_picks_the_legacy_route() {
    assert_eq!(
        AboutSession::open(true, Demo::Plasma, Field::Ok).route,
        Route::Legacy
    );
    assert_eq!(open().route, Route::Document);
}
