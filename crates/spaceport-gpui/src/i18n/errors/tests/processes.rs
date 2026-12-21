use super::*;
use crate::{Error, processes::Error as ProcessesError};

#[test]
fn every_processes_variant_shows_its_display() {
    assert_verbatim(
        &[
            ProcessesError::Answer(serde_json::from_str::<u8>("x").unwrap_err()),
            ProcessesError::Busy,
            ProcessesError::Executable,
            ProcessesError::NoRoot,
            ProcessesError::Query {
                daemon: crate::processes::Daemon::Session("work".into()),
                pane: "w1:p3".into(),
                source: spaceport_client::Error::ResponseType,
            },
            ProcessesError::RootExited,
            ProcessesError::Stopped,
            ProcessesError::Worker(std::io::Error::other("disk on fire")),
        ]
        .map(Error::Processes),
    );
}
