//! Writes through one shared socket keep their framing and their order.

use super::*;

/// A frame whose length varies with its index and whose first four bytes name
/// it, so a frame that arrived torn or out of order fails the comparison.
fn frame(index: u32) -> Vec<u8> {
    let body = index % 97;
    let mut frame = Vec::with_capacity(4 + body as usize);
    frame.extend_from_slice(&index.to_be_bytes());
    frame.extend((0..body).map(|i| (index + i) as u8));
    frame
}

fn read_frame(reader: &mut impl Read) -> Vec<u8> {
    let mut length = [0; 4];
    reader.read_exact(&mut length).unwrap();
    let mut frame = vec![0; u32::from_be_bytes(length) as usize];
    reader.read_exact(&mut frame).unwrap();
    frame
}

#[test]
fn frames_written_through_one_socket_arrive_whole_and_in_order() {
    const FRAMES: u32 = 200;
    let address = address();
    let (_listener, server, client) = pair(&address);
    let (mut server_reader, mut server_writer, _server_closer) = server.split().unwrap();
    let (mut reader, mut writer, _closer) = client.split().unwrap();
    reader.set_timeout(Some(WAIT)).unwrap();
    // The peer answers each frame with the bytes it read, so a write that the
    // shared socket let a read disturb would come back changed.
    let echo = thread::spawn(move || {
        for _ in 0..FRAMES {
            let echoed = read_frame(&mut server_reader);
            server_writer
                .write_all(&(echoed.len() as u32).to_be_bytes())
                .unwrap();
            server_writer.write_all(&echoed).unwrap();
            server_writer.flush().unwrap();
        }
    });
    for index in 0..FRAMES {
        let sent = frame(index);
        writer
            .write_all(&(sent.len() as u32).to_be_bytes())
            .unwrap();
        writer.write_all(&sent).unwrap();
        writer.flush().unwrap();
        assert_eq!(read_frame(&mut reader), sent, "frame {index}");
    }
    echo.join().unwrap();
}

#[test]
fn a_frame_larger_than_one_write_arrives_whole() {
    const LONG: usize = 1 << 20;
    let address = address();
    let (_listener, server, client) = pair(&address);
    let (mut server_reader, _server_writer, _server_closer) = server.split().unwrap();
    let (_reader, mut writer, _closer) = client.split().unwrap();
    server_reader.set_timeout(Some(WAIT)).unwrap();
    // A megabyte is more than a socket buffers, so the write completes in
    // parts while the peer reads; every part must land in the one order.
    let sent: Vec<u8> = (0..LONG).map(|i| (i % 251) as u8).collect();
    let received = thread::spawn(move || {
        let mut received = vec![0; LONG];
        server_reader.read_exact(&mut received).unwrap();
        received
    });
    writer.write_all(&sent).unwrap();
    writer.flush().unwrap();
    assert_eq!(received.join().unwrap(), sent);
}
