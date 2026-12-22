//! Herdr's `experimental.pane_history` on an SSH host. That host's daemon owns
//! its panes and reads its own `config.toml`, so Spaceport only reads the
//! switch there: each host's file is edited on that host. Blocking: call only
//! from a background worker.

use super::{Error, Experimental};
use serde::Deserialize;
use spaceport_client::{ScriptHost, ScriptLimits, run_script, shell_quote};
use std::{sync::atomic::AtomicBool, time::Duration};

/// The whole file crosses SSH once per read. Real configs are a few KiB.
const LIMIT: u64 = 64 * 1024;
const PRESENT: &str = "herdr-config:present\n";
const UNSAFE_EXIT: i32 = 65;
const LIMITS: ScriptLimits = ScriptLimits {
    output: LIMIT + PRESENT.len() as u64,
    idle: Duration::from_secs(20),
};

/// The remote Herdr backend owns this path; Spaceport's local settings never
/// read it.
const PATH: &str =
    r#"path=${HERDR_CONFIG_PATH:-${XDG_CONFIG_HOME:-$HOME/.config}/herdr/config.toml}"#;

/// One host's switch, as last read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemotePaneHistory {
    pub enabled: bool,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Parsed {
    #[serde(deserialize_with = "spaceport_lenient::or_default")]
    experimental: Experimental,
}

impl RemotePaneHistory {
    #[cfg(any(test, feature = "test-support"))]
    pub fn parse_text(text: Option<String>) -> Result<Self, Error> {
        Self::parse(text)
    }

    fn parse(text: Option<String>) -> Result<Self, Error> {
        let parsed: Parsed =
            toml::from_str(text.as_deref().unwrap_or("")).map_err(Error::RemoteParse)?;
        Ok(Self {
            enabled: parsed.experimental.pane_history,
        })
    }

    pub fn load(host: ScriptHost<'_>, cancelled: &AtomicBool) -> crate::Result<Self> {
        Self::read(host, "", cancelled).map_err(crate::Error::from)
    }

    fn read(
        host: ScriptHost<'_>,
        prefix: &str,
        cancelled: &AtomicBool,
    ) -> crate::Result<Self, Error> {
        let script = format!("{prefix}{}", read_script());
        let output = run(host, &script, cancelled)?;
        let text = match output.strip_prefix(PRESENT.as_bytes()) {
            Some(text) => Some(String::from_utf8(text.to_vec()).map_err(Error::RemoteUtf8)?),
            None if output.is_empty() => None,
            None => return Err(Error::RemoteOutput),
        };
        Self::parse(text)
    }
}

fn run(
    host: ScriptHost<'_>,
    script: &str,
    cancelled: &AtomicBool,
) -> crate::Result<Vec<u8>, Error> {
    // The read script takes nothing on stdin.
    let input: &[u8] = &[];
    let mut output = Vec::new();
    match run_script(host, script, input, &mut output, LIMITS, cancelled) {
        Ok(_) => Ok(output),
        Err(spaceport_client::Error::ScriptOutputLimit) => Err(Error::RemoteTooLarge),
        Err(spaceport_client::Error::ScriptExit { status, .. })
            if status.code() == Some(UNSAFE_EXIT) =>
        {
            Err(Error::RemoteUnsafePath)
        }
        Err(error) => Err(Error::Remote(error)),
    }
}

/// Prints nothing for a missing file, else a marker and the file. Symlinks and
/// non-regular files are refused, as the local editor refuses them.
fn read_script() -> String {
    format!(
        // i18n: data
        r#"{PATH}
if [ -L "$path" ]; then exit {UNSAFE_EXIT}; fi
if [ ! -e "$path" ]; then exit 0; fi
if [ ! -f "$path" ]; then exit {UNSAFE_EXIT}; fi
printf '%s' {present}
exec cat "$path""#,
        present = shell_quote(PRESENT),
    )
}

// The scripts run under the local `/bin/sh`, which `run_script` drives only on
// Linux and macOS.
#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests;
