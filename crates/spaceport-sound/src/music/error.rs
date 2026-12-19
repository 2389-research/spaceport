//! Why the About box's music device did not open or did not stay.

use crate::music::Fault;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Could not open audio output: {0}")]
    Device(#[from] rodio::DeviceSinkError),
    #[error("Audio output failed: {0}")]
    Stream(#[from] rodio::cpal::StreamError),
}

impl Error {
    /// What failed, without the message: a log line says which part of the
    /// stream broke, and the device's own wording stays out of it.
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Self::Device(_) => "device",
            Self::Stream(_) => "stream",
        }
    }

    /// The fault the box reads of this failure.
    pub(crate) fn fault(&self) -> Fault {
        match self {
            Self::Device(_) => Fault::Open,
            Self::Stream(_) => Fault::Lost,
        }
    }
}
