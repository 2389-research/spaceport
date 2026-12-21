use super::*;
use crate::{Error, caffeine::Error as CaffeineError};

#[test]
fn every_caffeine_variant_shows_its_display() {
    assert_verbatim(
        &[
            CaffeineError::Hold(keepawake::Error::Builder(
                keepawake::BuilderError::ValidationError("no assertion".into()),
            )),
            CaffeineError::NoWorkingAgents,
            CaffeineError::Thread(std::io::Error::other("no threads")),
            CaffeineError::WorkerStopped,
        ]
        .map(Error::Caffeine),
    );
}
