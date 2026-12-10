//! A connection costs one descriptor, however many ends of it are held.

use super::*;
use std::os::fd::{AsFd as _, AsRawFd as _};

#[test]
fn the_ends_of_a_connection_share_one_descriptor() {
    let address = address();
    let (_listener, server, client) = pair(&address);
    let (reader, writer, closer) = client.split().unwrap();
    let clone = closer.try_clone().unwrap();
    let descriptor = reader.as_fd().as_raw_fd();
    // An end duplicated per holder made one chat socket five descriptors.
    assert_eq!(writer.as_fd().as_raw_fd(), descriptor);
    assert_eq!(closer.as_fd().as_raw_fd(), descriptor);
    assert_eq!(clone.as_fd().as_raw_fd(), descriptor);
    let (peer_reader, peer_writer, peer_closer) = server.split().unwrap();
    let peer = peer_reader.as_fd().as_raw_fd();
    assert_eq!(peer_writer.as_fd().as_raw_fd(), peer);
    assert_eq!(peer_closer.as_fd().as_raw_fd(), peer);
    assert_ne!(peer, descriptor);
}
