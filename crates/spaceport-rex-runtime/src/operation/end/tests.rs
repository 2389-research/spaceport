// ABOUTME: Check what decides a held workspace: an order, the time, or a lost connection.
// ABOUTME: Check that an undo a person asked for is sent even as the time runs out.
use super::*;
use std::{cell::Cell, sync::mpsc};

#[test]
fn an_undo_asked_for_as_the_time_runs_out_is_still_sent() {
    let (send, orders) = mpsc::channel();
    assert!(send.send(Order::Undo).is_ok());
    assert_eq!(follow(&orders, || true, || true), Next::Undo);
}

#[test]
fn ending_now_and_letting_go_both_end_it() {
    let (send, orders) = mpsc::channel();
    assert!(send.send(Order::End).is_ok());
    let ended = Next::Finish(Undone::Ended);
    assert_eq!(follow(&orders, || true, || false), ended);
    drop(send);
    assert_eq!(follow(&orders, || true, || false), ended);
}

#[test]
fn the_connection_is_tended_until_the_time_runs_out() {
    let (_send, orders) = mpsc::channel();
    let tended = Cell::new(0);
    let next = follow(
        &orders,
        || {
            tended.set(tended.get() + 1);
            true
        },
        || tended.get() == 3,
    );
    assert_eq!(next, Next::Finish(Undone::Expired));
    assert_eq!(tended.get(), 3);
}

#[test]
fn a_lost_connection_ends_the_offer() {
    let (_send, orders) = mpsc::channel();
    let next = follow(&orders, || false, || false);
    assert_eq!(next, Next::Finish(Undone::Lost));
}
