#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::{
    io::{self, Cursor},
    time::Duration,
};

use crossbeam_channel::bounded;
use serde_json::Value;

use super::*;

mod writer;

#[test]
fn lines_are_classified_by_their_shape() {
    assert!(matches!(
        classify(br#"{"jsonrpc":"2.0","id":3,"method":"session/request_permission","params":{}}"#),
        Some(Inbound::Request { id: wire::RequestId::Number(3), method, .. })
            if method == "session/request_permission"
    ));
    assert!(matches!(
        classify(br#"{"jsonrpc":"2.0","method":"session/update","params":{"a":1}}"#),
        Some(Inbound::Notification { method, params }) if method == "session/update" && params["a"] == 1
    ));
    assert!(matches!(
        classify(br#"{"jsonrpc":"2.0","id":"x","result":{"ok":true}}"#),
        Some(Inbound::Response { id: wire::RequestId::Str(id), result: Ok(_) }) if id == "x"
    ));
    assert!(matches!(
        classify(br#"{"jsonrpc":"2.0","id":4,"error":{"code":-32000,"message":"auth"}}"#),
        Some(Inbound::Response { result: Err(error), .. }) if error.code == wire::Error::auth_required().code
    ));
    assert!(classify(b"npm warn deprecated").is_none());
    assert!(classify(b"[1,2]").is_none());
    assert!(classify(br#"{"result":1}"#).is_none());
}

#[test]
fn the_reader_delivers_messages_then_closes() {
    let input = b"noise\n{\"jsonrpc\":\"2.0\",\"method\":\"m\"}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":null}".to_vec();
    let (sender, receiver) = bounded(8);
    spawn_reader(Cursor::new(input), move |inbound| {
        sender.send(inbound).is_ok()
    })
    .unwrap();
    let received: Vec<_> = receiver.iter().take(3).collect();
    assert!(matches!(received[0], Inbound::Notification { .. }));
    assert!(matches!(received[1], Inbound::Response { .. }));
    assert!(matches!(received[2], Inbound::Closed(None)));
}

#[test]
fn a_line_of_any_length_is_read_and_one_that_is_not_json_skipped() {
    let picture = "A".repeat(3 * BUFFERED_LINE);
    let mut input =
        format!(r#"{{"jsonrpc":"2.0","method":"session/update","params":{{"data":"{picture}"}}}}"#)
            .into_bytes();
    input.push(b'\n');
    input.extend(vec![b'x'; BUFFERED_LINE * 2]);
    input.extend(b"\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":null}\n");
    // A last line past the buffer with no newline before the output ends.
    input.extend(format!(r#"{{"jsonrpc":"2.0","method":"last","params":"{picture}"}}"#).as_bytes());
    let (sender, receiver) = bounded(8);
    spawn_reader(Cursor::new(input), move |inbound| {
        sender.send(inbound).is_ok()
    })
    .unwrap();
    let next = || receiver.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(matches!(next(),
        Inbound::Notification { method, params } if method == "session/update" && params["data"] == picture.as_str()));
    assert!(matches!(
        next(),
        Inbound::Response {
            id: wire::RequestId::Number(1),
            ..
        }
    ));
    assert!(matches!(next(), Inbound::Notification { method, .. } if method == "last"));
    assert!(matches!(next(), Inbound::Closed(None)));
}

#[test]
fn a_line_left_half_read_is_skipped_to_its_end() {
    let mut input = vec![b'y'; BUFFERED_LINE + 10];
    input.extend(b"\nnext\n");
    let (sender, receiver) = bounded(8);
    spawn_lines(Cursor::new(input), "test-reader", move |read| {
        let seen = match read {
            Lines::Long(line) => {
                let mut start = [0; 4];
                line.read_exact(&mut start).unwrap();
                format!("long {}", String::from_utf8_lossy(&start))
            }
            Lines::Line(line) => String::from_utf8_lossy(line).into_owned(),
            Lines::End(error) => format!("end {}", error.is_none()),
        };
        sender.send(seen).is_ok()
    })
    .unwrap();
    let seen: Vec<String> = receiver.iter().take(3).collect();
    assert_eq!(seen, ["long yyyy", "next\n", "end true"]);
}

#[test]
fn messages_are_single_json_rpc_lines() {
    let (sender, receiver) = bounded(8);
    let outbox = Outbox(sender);
    outbox
        .request(7, "session/new", &serde_json::json!({"cwd": "/"}))
        .unwrap();
    outbox
        .notify("session/cancel", &serde_json::json!({}))
        .unwrap();
    outbox
        .respond(
            &wire::RequestId::Number(2),
            Err(wire::Error::method_not_found()),
        )
        .unwrap();
    let lines: Vec<Vec<u8>> = receiver.try_iter().collect();
    for line in &lines {
        assert_eq!(line.last(), Some(&b'\n'));
        assert_eq!(line.iter().filter(|byte| **byte == b'\n').count(), 1);
    }
    let request = serde_json::from_slice::<Value>(&lines[0]).unwrap();
    assert_eq!(request["jsonrpc"], "2.0");
    assert_eq!(request["id"], 7);
    let error = serde_json::from_slice::<Value>(&lines[2]).unwrap();
    assert_eq!(error["error"]["code"], -32601);
}

#[test]
fn a_full_outbox_reports_a_stalled_agent() {
    let (sender, _receiver) = bounded(1);
    let outbox = Outbox(sender);
    outbox.notify("a", &()).unwrap();
    assert!(matches!(outbox.notify("b", &()), Err(Error::AgentStalled)));
}

#[test]
fn a_line_split_by_read_timeouts_is_read_once_its_rest_arrives() {
    /// Output that arrives a piece at a time, pausing as a reader bounded by
    /// a timeout does between reads.
    struct Paced {
        pieces: std::vec::IntoIter<Option<&'static [u8]>>,
        held: &'static [u8],
    }

    impl Read for Paced {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            loop {
                if !self.held.is_empty() {
                    let take = self.held.len().min(out.len());
                    out[..take].copy_from_slice(&self.held[..take]);
                    self.held = &self.held[take..];
                    return Ok(take);
                }
                match self.pieces.next() {
                    Some(Some(piece)) => self.held = piece,
                    Some(None) => return Err(io::ErrorKind::WouldBlock.into()),
                    None => return Ok(0),
                }
            }
        }
    }

    let message = br#"{"jsonrpc":"2.0","method":"session/update","params":{"n":1}}"#;
    let (head, tail) = message.split_at(20);
    let pieces = vec![
        Some(head),
        None,
        Some(tail),
        None,
        None,
        Some(b"\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":null}\n"),
    ];
    let output = Paced {
        pieces: pieces.into_iter(),
        held: &[],
    };
    let (sender, receiver) = bounded(8);
    spawn_reader(output, move |inbound| sender.send(inbound).is_ok()).unwrap();
    let next = || receiver.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(matches!(next(), Inbound::Notification { method, params }
        if method == "session/update" && params["n"] == 1));
    assert!(matches!(
        next(),
        Inbound::Response {
            id: wire::RequestId::Number(1),
            ..
        }
    ));
    assert!(matches!(next(), Inbound::Closed(None)));
}

#[cfg(unix)]
#[test]
fn a_real_child_round_trips_through_reader_and_writer() {
    let mut child = spaceport_client::new_command("cat")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let (outbox, _writer) = spawn_writer(child.stdin.take().unwrap(), |error| {
        panic!("the child's input failed: {error}")
    })
    .unwrap();
    let (sender, receiver) = bounded(8);
    spawn_reader(child.stdout.take().unwrap(), move |inbound| {
        sender.send(inbound).is_ok()
    })
    .unwrap();
    outbox
        .request(1, "echo", &serde_json::json!({"x": 1}))
        .unwrap();
    let echoed = receiver.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(matches!(echoed, Inbound::Request { method, .. } if method == "echo"));
    drop(outbox);
    let closed = receiver.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(matches!(closed, Inbound::Closed(None)));
    child.wait().unwrap();
}

/// Streams a synthetic oversized JSON line without allocating the whole line
/// in memory, followed by a valid trailing JSON-RPC message.
struct OversizedStream {
    prefix: &'static [u8],
    fill_remaining: usize,
    suffix: &'static [u8],
}

impl Read for OversizedStream {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if !self.prefix.is_empty() {
            let take = self.prefix.len().min(out.len());
            out[..take].copy_from_slice(&self.prefix[..take]);
            self.prefix = &self.prefix[take..];
            return Ok(take);
        }
        if self.fill_remaining > 0 {
            let take = self.fill_remaining.min(out.len());
            out[..take].fill(b'A');
            self.fill_remaining -= take;
            return Ok(take);
        }
        if !self.suffix.is_empty() {
            let take = self.suffix.len().min(out.len());
            out[..take].copy_from_slice(&self.suffix[..take]);
            self.suffix = &self.suffix[take..];
            return Ok(take);
        }
        Ok(0)
    }
}

#[test]
fn an_oversized_long_line_is_skipped_and_later_lines_still_parse() {
    let stream = OversizedStream {
        prefix: br#"{"jsonrpc":"2.0","method":"huge","params":""#,
        fill_remaining: MAX_LONG_LINE + 1024,
        suffix: b"\"}\n{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":null}\n",
    };
    let (sender, receiver) = bounded(8);
    spawn_reader(stream, move |inbound| sender.send(inbound).is_ok()).unwrap();
    let next = || receiver.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(matches!(
        next(),
        Inbound::Response {
            id: wire::RequestId::Number(2),
            result: Ok(Value::Null),
        }
    ));
    assert!(matches!(next(), Inbound::Closed(None)));
}
