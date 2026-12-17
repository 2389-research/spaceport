// ABOUTME: Summarize a capture without replaying it.
// ABOUTME: Name the protocol, revision and transport a reader is choosing between.

use super::fixture::{Fixture, Transport};
use serde::Serialize;
use std::fmt;

/// What one capture holds, in the order a reader asks about it.
#[derive(Debug, Serialize)]
pub struct Summary {
    pub api_revision: u32,
    pub checkpoints: Vec<String>,
    pub endpoint: String,
    pub frames: usize,
    pub methods: Vec<String>,
    pub name: String,
    pub protocol: String,
    pub sessions: usize,
    pub transport: Transport,
}

impl Fixture {
    pub fn summary(&self) -> Summary {
        Summary {
            api_revision: self.api_revision,
            checkpoints: self.checkpoints().into_iter().map(str::to_owned).collect(),
            endpoint: self.target.endpoint.clone(),
            frames: self.frames.len(),
            methods: self.methods(),
            name: self.name.clone(),
            protocol: self.protocol.clone(),
            sessions: self.expected.sessions.len(),
            transport: self.transport,
        }
    }
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let joined = |names: &[String]| names.join(", ");
        writeln!(f, "fixture: {}", self.name)?;
        writeln!(
            f,
            "protocol: {} (api {}, {})",
            self.protocol, self.api_revision, self.transport
        )?;
        writeln!(f, "target: {}", self.endpoint)?;
        writeln!(
            f,
            "frames: {} in {} requests",
            self.frames,
            self.methods.len()
        )?;
        writeln!(f, "sessions: {}", self.sessions)?;
        writeln!(f, "requests: {}", joined(&self.methods))?;
        writeln!(f, "checkpoints: {}", joined(&self.checkpoints))
    }
}
