//! `rex`: the app's Rex observation and its fleet, as they change.
use super::{Args, CliError, ControlCommand, MAX_WAIT, REX_WATCH_WAIT, RexOp, preset, unknown};
use crate::rex_filter::StateFilter;

pub(super) const REX_USAGE: &str = "spaceport rex list\n    Read the app's last Rex observation without starting or joining Rex.\n    Check the state before using the roster. Exits 8 when Rex is disabled.\nspaceport rex agents [QUERY] [--state STATE] [--target TARGET]\n    Every connected device's agents, each device's most urgent first, with the\n    device's connection state and last observation. QUERY matches a host,\n    session, block, agent, report, app, owner, kind, reason or state. --state\n    keeps one state: blocked, error, working, done, idle, unknown or no-report.\n    --target keeps one saved device. Exits 8 when Rex is disabled.\nspaceport rex watch [--after INSTANCE:REVISION] [--wait SECONDS]\n    Those rows as they change: one line per changed row, starting with the\n    cursor to resume after it. The first wake prints every row. --json writes\n    one JSON object per line instead, and --jsonl is the same. --after asks\n    for changes since a cursor a line carried; a cursor this watch run cannot\n    continue starts the stream with a resnapshot line instead of pretending\n    the rows continue. A saved device the app does not hold that connects by\n    itself is opened and kept by the watch, and a lost connection is retried\n    on the runtime's curve; a device whose identity changed stops on review\n    and its line carries the failure. --wait is how long one request waits\n    for a change (up to 600 seconds, 300 by default). Exits 8 when Rex is\n    disabled.\nspaceport rex attention [QUERY] [--target TARGET] [--unread] [--history] [--snoozed]\n    The agents that finished, failed or need a decision, including events from\n    before this app run. A gap line names a stretch of a verified device's\n    activity the app could not read; a gap is never an event and cannot be\n    settled. QUERY matches a device, session, block, report, kind, title,\n    reason or state. --target names one saved device, gaps included. --unread\n    lists only what nobody acknowledged, --snoozed adds what a snooze still\n    holds back, and --history lists every event kept, snoozed ones included.\n    Nothing here is authority over the agent: acknowledging or snoozing only\n    changes what this inbox shows. Exits 8 when Rex is off.\nspaceport rex acknowledge ID\n    Settle one event as read. ID is one `rex attention` printed. Exits 5 when\n    nothing keeps that ID.\nspaceport rex snooze ID SECONDS\n    Hold one event out of the inbox for SECONDS, which the app caps at 30 days.\n    Zero asks for it back at once. Exits 5 when nothing keeps that ID.\nspaceport rex focus SESSION_ID BLOCK_ID [--target TARGET]\n    Select an existing pane locally in the Rex workspace preview. TARGET names\n    the device that owns both IDs, for hosts that share them.\nspaceport rex move-tab SESSION_ID WINDOW_ID TO_SESSION_ID [--target TARGET]\n    Ask the app to move one Rex tab to another workspace on the same device.\n    SESSION_ID is the workspace the tab is in now, WINDOW_ID is the tab's own\n    Rex window ID from that workspace, and TO_SESSION_ID is the workspace asked\n    to take it; both workspaces are on one device. The tab keeps its block IDs,\n    the workspace it leaves stays listed even when it is left empty, and a\n    running program keeps the workspace ID it started with. The move is written\n    once on a fresh verified connection; a lost reply is read back from a fresh\n    roster and never sent again. TARGET names the device that owns both\n    workspaces when two hosts share their IDs. Prints the in-flight receipt\n    naming the operation, effect, target and subject; `rex receipt` reports\n    what became of it. Exits 5 when the app holds no such workspace or tab.\nspaceport rex end SESSION_ID [--target TARGET]\n    Ask the app to end one Rex workspace on its device. The request is written\n    once on a fresh verified connection; a lost reply is read back from a fresh\n    roster and never sent again. TARGET names the device that owns SESSION_ID\n    when two hosts share it. Prints the in-flight receipt naming the operation,\n    effect, target and subject; `rex receipt` reports what became of it.\nspaceport rex receipt\n    What became of the last Rex mutation this app asked a device for: created,\n    applied, partial, rejected, refused, undispatched, needs_review, in_flight\n    or none, the operation it answers (its run-local ID, effect and\n    verified-target fingerprint), the workspace it names or the subject it\n    ended, and the step that follows it. A lost reply is never reported as a\n    creation: partial names a workspace that appeared without proof of the\n    request, and needs_review says the request may still be running. Every\n    outcome exits 0, because the receipt is what the app recorded and not a\n    verdict on the caller.\nspaceport rex doctor [--device DEVICE] [--probe]\n    Explain one device, or every saved one, from the state the app holds.\n    DEVICE is a device ID (d1), a saved label, or its saved address.\n    --probe adds one bounded read of each device that is not connected now.\n    A device the app read a workspace's resume records for also prints what\n    Rex expects of each terminal there: expected to resume, will return as a\n    shell, or unknown, with the plain-words reason. Resume is a hint Rex may\n    ignore, and the saved command and paths never reach this output.\n    Exits 1 when any device failed, 0 otherwise, 4 with nothing to explain,\n    5 for an unknown DEVICE, 7 when a probe could not be answered in time,\n    8 when Rex is off. A probe that runs out answers with what it read.\nspaceport rex preset list [--json]\n    The saved project presets: name, saved device and layout.\nspaceport rex preset show NAME [--json]\n    The destination NAME resolves to, every step it asks for, and which steps\n    this client can create now. A stale device, an ambiguous binding, a project\n    directory or agent this machine does not have, or an unsupported step is\n    reported but does not stop the preview.\nspaceport rex preset add NAME --device DEVICE [options]\nspaceport rex preset edit NAME --device DEVICE [options]\n    Save a preset, or replace every field of an existing one by the same name.\n    DEVICE is a saved Rex label or its saved target. Options:\n    --directory DIR     an absolute project directory on the device\n    --agent AGENT       the agent to start, a name or path\n    --arg VALUE         one agent argument, repeated; VALUE may begin with a\n                        dash, as --model does, and is kept separate\n    --env NAME          an environment variable the device reads, repeated;\n                        never a value\n    --layout MODE       single (the default), columns or rows\n    --panes N           panes for a split layout, 2 to 8\nspaceport rex preset remove NAME\n    Delete only NAME; other presets and their order stay as they are.\nspaceport rex preset validate NAME\n    Refuse NAME when it cannot be launched now: a stale or ambiguous device,\n    an invalid field, a project directory this machine does not hold as a\n    directory, an agent it cannot find on PATH or at the path given, or a step\n    Rex revision 31 does not create. Exits 1 with every reason.\nspaceport rex preset launch NAME [--json]\n    Launch NAME's one workspace on the saved device its binding resolves to.\n    Naming NAME is the confirmation. A preset the preview says this client\n    cannot create is refused before the app is asked, so nothing larger than\n    the one default shell Rex revision 31 creates is ever launched. The\n    app retries a lost creation once only on servers with verified retry\n    support. Without a receipt, the app checks the roster and leaves any\n    new workspace for review. A launch while another request is out is\n    refused with exit 1. Prints the receipt naming\n    the operation, effect, target and workspace, and an unknown or partial\n    outcome says what to check before asking again. Needs Spaceport running.\nOnly `rex preset launch`, `rex devices propose`, `rex devices connect` and\n`rex devices detach` need Spaceport running, and no command logs a preset.\nspaceport rex devices [list]\n    The saved Rex devices this machine keeps, in the order Spaceport opens\n    them: the label, the address, whether the device is enabled, and whether\n    it connects by itself. No app needed, and no command logs an address.\nspaceport rex devices show DEVICE\n    One saved device: its label, the address that identifies it, the account\n    and server it was verified against, whether it is enabled, whether it\n    connects by itself, and whether its next Connect still has to be\n    confirmed in the app.\nspaceport rex devices propose ALIAS --label LABEL --expected-host-id ID --expected-account ACCOUNT\n    Ask the running app to show its Add Device confirmation for ALIAS, an SSH\n    alias this Spaceport does not save yet. The app verifies ALIAS over both\n    SSH channels and refuses one that does not answer as server ID ID under\n    account ACCOUNT, so the first trust decision stays in the app: the person\n    sees the verified destination in Add Device and accepts it there or\n    cancels without retyping it. Prints the outcome: pending_confirmation,\n    already_verified, unavailable, conflict, cancelled or enrolled. A target\n    already saved under the same identity is already_verified and leaves the\n    catalog as it was, so a disabled or disconnected device stays so. Every\n    outcome exits 0, because the outcome is what the app recorded and not a\n    verdict on the caller. Needs Spaceport running.\nspaceport rex devices connect DEVICE --expected-host-id ID --expected-account ACCOUNT\n    Ask the running app to open one saved SSH device, and report what it\n    requested and what it then observed. DEVICE is a saved label or its saved\n    address, and must resolve to one saved device that answers as server ID ID\n    under account ACCOUNT, or nothing is dialled. Automated return needs the\n    device's prior opt-in (`automatic on`); a disabled device, a pending Connect\n    confirmation and a person's own disconnect in this app run are all left as\n    they are. A live connection is left alone, so no second stream, focus change\n    or replayed key follows, and nothing is saved, enabled or stopped on the\n    remote. Prints the outcome: connected, already_connected, connecting,\n    pending_confirmation, disabled, needs_opt_in, manual_disconnect,\n    changed_identity, unknown, ambiguous or unavailable, with the state observed\n    afterwards and the diagnosis that stopped it. Every outcome exits 0. Needs\n    Spaceport running.\nspaceport rex devices detach DEVICE --expected-host-id ID --expected-account ACCOUNT\n    Ask the running app to end one saved device's local connection: pending input\n    is cleared, its streams stop and no automatic retry reopens it in this app\n    run. Its remote terminal keeps running, and the saved record, its automatic\n    preference and the enable flag are left as they were. DEVICE,\n    --expected-host-id and --expected-account must name the saved device that is\n    connected, or nothing is ended. Prints detached, already_detached or the\n    outcome that stopped it. Every outcome exits 0. Needs Spaceport running.\nspaceport rex devices rename DEVICE NAME\n    Rename a saved device. Only the label changes: the address and the identity\n    it was verified against stay as they are, so nothing is verified again.\n    A name another saved device answers to is refused.\nspaceport rex devices forget DEVICE\n    Forget a saved device: its record, its automatic connection and the layout\n    a restart would open leave this Spaceport. Its Rex server and the shells\n    running there keep going. A refusal leaves the saved catalog as it was.\nspaceport rex devices automatic DEVICE on|off\n    Whether Spaceport connects this device by itself after a restart. A device\n    whose readdress still waits for a confirmed Connect cannot be switched on:\n    that answer is the app's to give.\nspaceport rex devices disable DEVICE\n    Keep a saved device without opening it: it stays in the list, a launch, a\n    retry and a restart leave it closed until it is enabled again, its\n    automatic connection is paused rather than turned off, and the layout a\n    restart would open leaves with it. Disabling a device the app holds ends\n    its connection there; its Rex server and the shells running there keep\n    going. A running Spaceport otherwise applies this when it next starts.\nspaceport rex devices enable DEVICE\n    Let Spaceport open a disabled saved device again: its record and automatic\n    connection are as they were, and a running Spaceport applies it when it\n    next starts.\nspaceport rex devices move DEVICE up|down\n    Move a saved device one place in the order Spaceport opens them.\n    DEVICE is a saved label or its saved address; one that answers to two saved\n    devices is refused. No device command but `propose`, `connect` and `detach`\n    needs Spaceport running, and a running Spaceport reads the saved catalog\n    when it starts: a device forgotten or disabled here stays connected in a\n    window that already had it until it is disconnected there or Spaceport\n    restarts.\nspaceport rex devices readdress DEVICE ADDRESS\n    Change a saved device's address. ADDRESS is opened once and must answer as\n    the same Rex server under the same account, so another server is refused\n    and the saved record is left as it was. The label, place and the layout a\n    restart would open follow the device; its automatic connection does not,\n    because a moved address is a new trust decision: the move turns it off and\n    the next Connect in the app asks before it dials, which `show` reports. No\n    command answers that question. The server's shells keep running and a\n    running Spaceport applies the address when it next starts rather than\n    changing a live connection now.";
pub(super) fn rex(args: &mut Args) -> Result<ControlCommand, CliError> {
    let Some(verb) = args.verb() else {
        return Err(CliError::InvalidValue(
            "list|agents|watch|attention|acknowledge|snooze|focus|receipt|move-tab|end|doctor|preset|devices",
        ));
    };
    Ok(match verb.to_str() {
        Some("list") => ControlCommand::Rex(RexOp::List {}),
        Some("agents") => {
            // Filters are read before the positional query, so neither is
            // mistaken for it.
            let target = args.text_option("--target")?;
            let state = args
                .text_option("--state")?
                .map(|word| StateFilter::parse(&word).ok_or(CliError::InvalidValue("--state")))
                .transpose()?;
            ControlCommand::RexAgents {
                query: args.optional_text()?,
                state,
                target,
            }
        }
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
        Some("attention") => {
            // The flags are read first: a target is never the query.
            let target = args.text_option("--target")?;
            let unread = args.flag("--unread");
            let history = args.flag("--history");
            let snoozed = args.flag("--snoozed");
            ControlCommand::Rex(RexOp::Attention {
                query: args.optional_text()?,
                target,
                unread,
                history,
                snoozed,
            })
        }
        Some("acknowledge") => ControlCommand::Rex(RexOp::Acknowledge {
            id: args.required_text("ID")?,
        }),
        Some("snooze") => ControlCommand::Rex(RexOp::Snooze {
            id: args.required_text("ID")?,
            seconds: args
                .required_text("SECONDS")?
                .parse()
                .map_err(|_| CliError::InvalidValue("SECONDS"))?,
        }),
        Some("focus") => {
            let target = args.text_option("--target")?;
            ControlCommand::Rex(RexOp::Focus {
                session_id: args.required_text("SESSION_ID")?,
                block_id: args.required_text("BLOCK_ID")?,
                target,
            })
        }
        Some("end") => {
            let target = args.text_option("--target")?;
            ControlCommand::Rex(RexOp::End {
                session_id: args.required_text("SESSION_ID")?,
                target,
            })
        }
        Some("move-tab") => {
            let target = args.text_option("--target")?;
            let session_id = args.required_text("SESSION_ID")?;
            let window_id = args.required_text("WINDOW_ID")?;
            let to_session_id = args.required_text("TO_SESSION_ID")?;
            ControlCommand::Rex(RexOp::MoveTab {
                session_id,
                window_id,
                to_session_id,
                target,
            })
        }
        Some("receipt") => ControlCommand::Rex(RexOp::Receipt {}),
        Some("doctor") => {
            let device = args.text_option("--device")?;
            let probe = args.flag("--probe");
            ControlCommand::Rex(RexOp::Doctor { device, probe })
        }
        Some("preset") => ControlCommand::RexPreset(preset::preset(args)?),
        Some("devices") => ControlCommand::RexDevices(super::rex_devices::devices(args)?),
        _ => return Err(unknown("rex", verb)),
    })
}
