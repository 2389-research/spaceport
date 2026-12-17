// ABOUTME: Compare passive Rex control observations, Lua samples and filtered status traces.
// ABOUTME: Emit structured status with each block's most urgent observation.
use std::io::{self, Read, Write};
use std::process::ExitCode;

use spaceport_rex_client::{MAX_ROSTER_BYTES, Roster, RosterApi, trace_status, watch};

fn read_input() -> io::Result<Vec<u8>> {
    let mut input = Vec::new();
    io::stdin()
        .take(MAX_ROSTER_BYTES as u64 + 1)
        .read_to_end(&mut input)?;
    Ok(input)
}

fn report() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mut out = io::stdout().lock();
    let mut line = |value: serde_json::Value| -> io::Result<()> {
        serde_json::to_writer(&mut out, &value).map_err(io::Error::other)?;
        out.write_all(b"\n")?;
        out.flush()
    };
    match args.as_slice() {
        #[cfg(unix)]
        [mode, path] if mode == "--native" || mode == "--follow" => {
            let pin = read_input()?;
            let socket = std::os::unix::net::UnixStream::connect(path)?;
            let timeout = Some(std::time::Duration::from_secs(3));
            socket.set_read_timeout(timeout)?;
            socket.set_write_timeout(timeout)?;
            spaceport_rex_client::control::observe(socket, &pin, |observed| {
                // A refreshing scan repeats no roster. The last summary stands.
                let spaceport_rex_client::control::Observed::Settled(roster) = observed else {
                    return Ok(true);
                };
                line(summary(roster)?)?;
                Ok(mode == "--follow")
            })?;
        }
        [] => {
            let roster = Roster::decode(&read_input()?)?;
            serde_json::to_writer_pretty(out, &summary(&roster)?)?;
        }
        [mode] if mode == "--check-api" => {
            serde_json::to_writer_pretty(out, &RosterApi::decode(&read_input()?)?)?;
        }
        [mode] if mode == "--watch" => {
            watch(io::stdin().lock(), |roster| Ok(line(summary(roster)?)?))?
        }
        [mode, session, block] if mode == "--trace-status" => {
            trace_status(
                io::stdin().lock(),
                session
                    .to_str()
                    .ok_or(spaceport_rex_client::Error::Identity)?,
                block
                    .to_str()
                    .ok_or(spaceport_rex_client::Error::Identity)?,
                |status| {
                    Ok(line(
                        serde_json::json!({"attention": status.attention(), "records": status.records}),
                    )?)
                },
            )?;
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage: roster [--check-api | --watch | --native SOCKET | --follow SOCKET | --trace-status SESSION BLOCK]",
            )
            .into());
        }
    }
    Ok(())
}

fn summary(roster: &Roster) -> serde_json::Result<serde_json::Value> {
    let mut output = serde_json::to_value(roster)?;
    for (i, session) in roster.sessions.iter().enumerate() {
        for (j, block) in session.blocks.iter().enumerate() {
            output["sessions"][i]["blocks"][j]["attention"] =
                serde_json::to_value(block.attention())?;
        }
    }
    Ok(output)
}

fn main() -> ExitCode {
    match report() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Rex roster unavailable: {error}");
            ExitCode::FAILURE
        }
    }
}
