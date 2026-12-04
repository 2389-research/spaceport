// ABOUTME: Hidden eval probes for the ACP reader's long lines, through the
// ABOUTME: unchanged spawn_reader API. Installed only at grading time.
#![allow(clippy::unwrap_used, clippy::expect_used, unused_qualifications)]

use std::{
    io::{Cursor, Read},
    time::Duration,
};

use crossbeam_channel::bounded;

use super::*;

/// Past the old 16 MiB cap.
const BIG: usize = 20 * 1024 * 1024;

fn read_all(input: impl Read + Send + 'static) -> Vec<Inbound> {
    let (sender, receiver) = bounded(16);
    spawn_reader(input, move |inbound| sender.send(inbound).is_ok()).unwrap();
    let mut out = Vec::new();
    loop {
        let inbound = receiver.recv_timeout(Duration::from_secs(120)).expect("the reader stalled");
        let closed = matches!(inbound, Inbound::Closed(_));
        out.push(inbound);
        if closed {
            return out;
        }
    }
}

fn notification(method: &str, data: &str) -> Vec<u8> {
    format!(r#"{{"jsonrpc":"2.0","method":"{method}","params":{{"data":"{data}"}}}}"#).into_bytes()
}

fn data_len(inbound: &Inbound) -> Option<usize> {
    match inbound {
        Inbound::Notification { params, .. } | Inbound::Request { params, .. } => {
            params["data"].as_str().map(str::len)
        }
        _ => None,
    }
}

/// Hands out at most `chunk` bytes per read, as a pipe does.
struct Trickle {
    bytes: Cursor<Vec<u8>>,
    chunk: usize,
}

impl Read for Trickle {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let len = buf.len().min(self.chunk);
        self.bytes.read(&mut buf[..len])
    }
}

#[test]
fn probe_a_message_past_the_old_cap_is_delivered_whole() {
    let mut input = notification("session/update", &"A".repeat(BIG));
    input.extend(b"\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":null}\n");
    let got = read_all(Cursor::new(input));
    assert_eq!(got.len(), 3, "{got:?}");
    assert!(matches!(&got[0], Inbound::Notification { method, .. } if method == "session/update"));
    assert_eq!(data_len(&got[0]), Some(BIG));
    assert!(matches!(got[1], Inbound::Response { id: wire::RequestId::Number(1), .. }));
    assert!(matches!(got[2], Inbound::Closed(None)));
}

#[test]
fn probe_a_long_line_that_is_not_json_is_skipped() {
    let mut input = vec![b'x'; BIG];
    input.extend(b"\n");
    input.extend(notification("next", "n"));
    input.extend(b"\n");
    let got = read_all(Cursor::new(input));
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(matches!(&got[0], Inbound::Notification { method, .. } if method == "next"));
    assert!(matches!(got[1], Inbound::Closed(None)));
}

#[test]
fn probe_a_long_last_line_without_a_newline_is_delivered() {
    let got = read_all(Cursor::new(notification("last", &"B".repeat(BIG))));
    assert_eq!(got.len(), 2, "{got:?}");
    assert_eq!(data_len(&got[0]), Some(BIG));
    assert!(matches!(got[1], Inbound::Closed(None)));
}

#[test]
fn probe_a_long_request_keeps_its_id() {
    let line = format!(
        r#"{{"jsonrpc":"2.0","id":7,"method":"fs/write_text_file","params":{{"data":"{}"}}}}"#,
        "C".repeat(BIG)
    );
    let got = read_all(Cursor::new(line.into_bytes()));
    assert!(
        matches!(&got[0], Inbound::Request { id: wire::RequestId::Number(7), method, .. } if method == "fs/write_text_file"),
        "{got:?}"
    );
    assert_eq!(data_len(&got[0]), Some(BIG));
}

#[test]
fn probe_long_lines_back_to_back_arrive_in_order() {
    let mut input = Vec::new();
    for (method, fill) in [("one", "D"), ("two", "E")] {
        input.extend(notification(method, &fill.repeat(BIG)));
        input.push(b'\n');
    }
    let got = read_all(Cursor::new(input));
    let methods: Vec<_> = got
        .iter()
        .filter_map(|inbound| match inbound {
            Inbound::Notification { method, .. } => Some(method.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(methods, ["one", "two"]);
    assert!(matches!(got.last(), Some(Inbound::Closed(None))));
}

#[test]
fn probe_a_long_line_read_in_small_pieces_is_whole() {
    let mut input = notification("piecewise", &"F".repeat(BIG));
    input.extend(b"\nnoise\n");
    input.extend(notification("after", "a"));
    input.push(b'\n');
    let got = read_all(Trickle { bytes: Cursor::new(input), chunk: 4093 });
    assert_eq!(got.len(), 3, "{got:?}");
    assert_eq!(data_len(&got[0]), Some(BIG));
    assert!(matches!(&got[1], Inbound::Notification { method, .. } if method == "after"));
}

#[test]
fn probe_short_lines_still_read_as_before() {
    let input = b"noise\n{\"jsonrpc\":\"2.0\",\"method\":\"m\"}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":null}".to_vec();
    let got = read_all(Cursor::new(input));
    assert!(matches!(got[0], Inbound::Notification { .. }));
    assert!(matches!(got[1], Inbound::Response { .. }));
    assert!(matches!(got[2], Inbound::Closed(None)));
}
