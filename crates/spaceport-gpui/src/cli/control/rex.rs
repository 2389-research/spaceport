//! `rex`: the app's Rex observation and its fleet, as they change, plus
//! recorded replay fixtures, which this process reads from a file without an
//! app.
use super::{
    Args, CliError, ControlCommand, MAX_WAIT, REX_WATCH_WAIT, RexOp, preset, unknown,
};
use spaceport_rex_client::replay::Fault;
use std::path::PathBuf;

/// What a caller asked of a recorded exchange, before the file is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RexReplayCommand {
    /// What the capture holds, without replaying it.
    Inspect { path: PathBuf },
    /// Redact the identities the capture carries, printing it or writing it out.
    Sanitize { path: PathBuf, out: Option<PathBuf> },
    /// Replay the capture through the real control client.
    Replay { path: PathBuf, plan: ReplayPlan },
}

/// How a replay breaks the exchange it plays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayPlan {
    /// Play the capture as recorded.
    Clean,
    /// Break the exchange with one fault at one named checkpoint.
    At { checkpoint: String, fault: Fault },
    /// Draw the fault and its checkpoint from this seed.
    Seeded(u64),
}

pub(super) const REX_USAGE: &str = "spaceport rex list\n    Read the app's last Rex observation without starting or joining Rex.\n    Check the state before using the roster. Exits 8 when Rex is disabled.\nspaceport rex agents [QUERY]\n    Every connected device's agents, each device's most urgent first, with the\n    device's connection state and last observation. QUERY matches a host,\n    session, block, agent, kind or state. Exits 8 when Rex is disabled.\nspaceport rex watch [--after INSTANCE:REVISION] [--wait SECONDS]\n    Those rows as they change: one line per changed row, starting with the\n    cursor to resume after it. The first wake prints every row. --json writes\n    one JSON object per line instead, and --jsonl is the same. --after asks\n    for changes since a cursor a line carried; a cursor this app run cannot\n    continue starts the stream with a resnapshot line instead of pretending\n    the rows continue. --wait is how long one request waits for a change\n    (up to 600 seconds, 300 by default). Exits 8 when Rex is disabled.\nspaceport rex focus SESSION_ID BLOCK_ID [--target TARGET]\n    Select an existing pane locally in the Rex workspace preview. TARGET names\n    the device that owns both IDs, for hosts that share them.\nspaceport rex doctor [--device DEVICE] [--probe]\n    Explain one device, or every saved one, from the state the app holds.\n    DEVICE is a device ID (d1), a saved label, or its saved address.\n    --probe adds one bounded read of each device that is not connected now.\n    Exits 1 when any device failed, 0 otherwise, 4 with nothing to explain,\n    5 for an unknown DEVICE, 7 when a probe could not be answered in time,\n    8 when Rex is off. A probe that runs out answers with what it read.\nspaceport rex preset list [--json]\n    The saved project presets: name, saved device and layout.\nspaceport rex preset show NAME [--json]\n    The destination NAME resolves to, every step it asks for, and which steps\n    this client can create now. A stale device, an ambiguous binding or an\n    unsupported step is reported but does not stop the preview.\nspaceport rex preset add NAME --device DEVICE [options]\nspaceport rex preset edit NAME --device DEVICE [options]\n    Save a preset, or replace every field of an existing one by the same name.\n    DEVICE is a saved Rex label or its saved target. Options:\n    --directory DIR     an absolute project directory on the device\n    --agent AGENT       the agent to start, a name or path\n    --arg VALUE         one agent argument, repeated; VALUE may begin with a\n                        dash, as --model does, and is kept separate\n    --env NAME          an environment variable the device reads, repeated;\n                        never a value\n    --layout MODE       single (the default), columns or rows\n    --panes N           panes for a split layout, 2 to 8\nspaceport rex preset remove NAME\n    Delete only NAME; other presets and their order stay as they are.\nspaceport rex preset validate NAME\n    Refuse NAME when it cannot be launched now: a stale or ambiguous device,\n    an invalid field, or a step Rex revision 31 does not create. Exits 1 with\n    every reason.\nNo preset command needs Spaceport running, and no command logs a preset.\nspaceport rex inspect FILE\n    What a recorded control fixture holds: its protocol, API revision,\n    transport, target, frames, requests and checkpoints. No app needed.\nspaceport rex sanitize FILE [--out FILE]\n    Redact the identities a capture carries and print it, or write it to --out.\n    Refuses a capture holding a credential, a token or key material. No app\n    needed.\nspaceport rex replay FILE [--at CHECKPOINT --fault NAME | --seed SEED]\n    Replay the capture through the real control client over an in-memory\n    stream. NAME is one of half_open, late_receipt, loss_after_write,\n    loss_before_write, reorder, restart or truncate (the first 8 bytes of that\n    frame); --seed draws both the fault and its checkpoint instead.\n    Exits 0 when the client published the roster the capture recorded, 1 when\n    it did not, and 2 for a fixture or checkpoint it cannot read. No app needed.";

pub(super) fn rex(args: &mut Args) -> Result<ControlCommand, CliError> {
    let Some(verb) = args.verb() else {
        return Err(CliError::InvalidValue(
            "list|agents|watch|focus|doctor|inspect|sanitize|replay|preset",
        ));
    };
    Ok(match verb.to_str() {
        Some("list") => ControlCommand::Rex(RexOp::List {}),
        Some("agents") => ControlCommand::RexAgents(args.optional_text()?),
        Some("watch") => ControlCommand::RexWatch {
            after: args
                .text_option("--after")?
                .map(|cursor| {
                    cursor
                        .parse()
                        .map_err(|()| CliError::InvalidValue("--after"))
                })
                .transpose()?,
            wait: args
                .number("--wait", 1..=MAX_WAIT)?
                .unwrap_or(REX_WATCH_WAIT),
            jsonl: args.flag("--jsonl"),
        },
        Some("focus") => {
            let target = args.text_option("--target")?;
            ControlCommand::Rex(RexOp::Focus {
                session_id: args.required_text("SESSION_ID")?,
                block_id: args.required_text("BLOCK_ID")?,
                target,
            })
        }
        Some("doctor") => {
            let device = args.text_option("--device")?;
            let probe = args.flag("--probe");
            ControlCommand::Rex(RexOp::Doctor { device, probe })
        }
        Some("preset") => ControlCommand::RexPreset(preset::preset(args)?),
        Some("inspect") => ControlCommand::RexReplay(RexReplayCommand::Inspect {
            path: args.required("FILE")?.into(),
        }),
        Some("sanitize") => ControlCommand::RexReplay(RexReplayCommand::Sanitize {
            path: args.required("FILE")?.into(),
            out: args.option("--out")?.map(PathBuf::from),
        }),
        Some("replay") => {
            // The plan's flags are read first: a checkpoint is never the file.
            let plan = plan(args)?;
            ControlCommand::RexReplay(RexReplayCommand::Replay {
                path: args.required("FILE")?.into(),
                plan,
            })
        }
        _ => return Err(unknown("rex", verb)),
    })
}

/// A replay's plan: as recorded, one named fault, or one drawn from a seed.
fn plan(args: &mut Args) -> Result<ReplayPlan, CliError> {
    let at = args.text_option("--at")?;
    let fault = match args.text_option("--fault")? {
        Some(word) => Some(Fault::named(&word).ok_or(CliError::InvalidValue("--fault NAME"))?),
        None => None,
    };
    let seed = args.number("--seed", 0..=u64::MAX)?;
    match (at, fault, seed) {
        (None, None, None) => Ok(ReplayPlan::Clean),
        (Some(checkpoint), Some(fault), None) => Ok(ReplayPlan::At { checkpoint, fault }),
        (None, None, Some(seed)) => Ok(ReplayPlan::Seeded(seed)),
        // A checkpoint and a fault name each other, and a seed draws both:
        // half a plan would replay something the caller did not ask for.
        _ => Err(CliError::InvalidValue(
            "--at CHECKPOINT with --fault NAME, or --seed SEED",
        )),
    }
}
