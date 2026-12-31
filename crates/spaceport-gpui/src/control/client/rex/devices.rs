//! `rex devices`: the saved Rex devices, read and changed from the catalog
//! file itself. No app is needed, so every answer describes what is on disk.
use super::super::{Context, Output, unexpected};
use super::transport;
use crate::{
    cli::control::RexDevicesCommand,
    control::protocol::{
        Request, Response, RexOp,
        rex::{DeviceOutcome, DeviceReport, DeviceRequest, ProposeOutcome, ProposeReport},
    },
    rex::{
        doctor::transport_of,
        hosts::{self, Host, Mutation},
    },
};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

pub(crate) fn run(command: RexDevicesCommand, context: &Context) -> crate::Result<Output> {
    match command {
        RexDevicesCommand::List => list(),
        RexDevicesCommand::Show { device } => show(&device),
        RexDevicesCommand::Rename { device, label } => rename(&device, &label),
        RexDevicesCommand::Forget { device } => forget(&device),
        RexDevicesCommand::Automatic { device, on } => automatic(&device, on),
        RexDevicesCommand::Disable { device } => set_enabled(&device, false),
        RexDevicesCommand::Enable { device } => set_enabled(&device, true),
        RexDevicesCommand::Move { device, up } => move_device(&device, up),
        RexDevicesCommand::Connect {
            device,
            expected_account,
            expected_host_id,
        } => link(
            DeviceRequest::Connect,
            &device,
            &expected_host_id,
            &expected_account,
            context,
        ),
        RexDevicesCommand::Detach {
            device,
            expected_account,
            expected_host_id,
        } => link(
            DeviceRequest::Detach,
            &device,
            &expected_host_id,
            &expected_account,
            context,
        ),
        RexDevicesCommand::Propose {
            alias,
            expected_account,
            expected_host_id,
            label,
        } => propose(
            &alias,
            &label,
            &expected_host_id,
            &expected_account,
            context,
        ),
        RexDevicesCommand::Readdress { device, address } => readdress(&device, &address),
    }
}

/// `rex devices propose`: ask the running app to show its Add Device
/// confirmation for a verified SSH alias, and print what became of it. Every
/// outcome is a successful read, like `rex receipt`, because it is what the
/// app recorded and not a verdict on the caller.
fn propose(
    alias: &str,
    label: &str,
    expected_host_id: &str,
    expected_account: &str,
    context: &Context,
) -> crate::Result<Output> {
    let request = RexOp::ProposeDevice {
        alias: alias.to_owned(),
        label: label.to_owned(),
        expected_host_id: expected_host_id.to_owned(),
        expected_account: expected_account.to_owned(),
    };
    match context.call(Request::Rex, request)? {
        Response::Rex { reply } => proposal_output(reply),
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}

/// The proposal report as a person reads it: the outcome, the destination
/// when the app verified it, and the reason when the outcome names one.
pub(crate) fn proposal_output(json: serde_json::Value) -> crate::Result<Output> {
    let report = ProposeReport::deserialize(&json).map_err(crate::control::Error::Json)?;
    let mut text = format!("Rex device proposal  {}", outcome_word(report.outcome));
    if let Some(label) = &report.label {
        let _ = write!(text, "\n  label  {label}");
    }
    if let Some(target) = &report.target {
        let _ = write!(text, "\n  target  {target}");
    }
    if let Some(account) = &report.account {
        let _ = write!(text, "\n  account  {account}");
    }
    if let Some(host_id) = &report.host_id {
        let _ = write!(text, "\n  host id  {host_id}");
    }
    if let Some(message) = &report.message {
        let _ = write!(text, "\n  {message}");
    }
    Output::data(text, &report)
}

/// `rex devices connect` and `rex devices detach`: ask the running app to open
/// or end one saved device and print what it requested and then observed.
/// Every outcome is a successful read, like `rex receipt`, because it is what
/// the app recorded and not a verdict on the caller.
fn link(
    requested: DeviceRequest,
    device: &str,
    expected_host_id: &str,
    expected_account: &str,
    context: &Context,
) -> crate::Result<Output> {
    let device = device.to_owned();
    let expected_host_id = expected_host_id.to_owned();
    let expected_account = expected_account.to_owned();
    let request = match requested {
        DeviceRequest::Connect => RexOp::ConnectDevice {
            device,
            expected_host_id,
            expected_account,
        },
        DeviceRequest::Detach => RexOp::DetachDevice {
            device,
            expected_host_id,
            expected_account,
        },
    };
    match context.call(Request::Rex, request)? {
        Response::Rex { reply } => link_output(reply),
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}

/// The report as a person reads it: what was asked, what the app did, what it
/// observed about the device, and the diagnosis that stopped it when one did.
pub(crate) fn link_output(json: serde_json::Value) -> crate::Result<Output> {
    let report = DeviceReport::deserialize(&json).map_err(crate::control::Error::Json)?;
    let requested = match report.requested {
        DeviceRequest::Connect => "connect",
        DeviceRequest::Detach => "detach",
    };
    let mut text = format!(
        "Rex device {requested}  {}\n  requested  {requested}",
        device_word(report.outcome)
    );
    if let Some(label) = &report.label {
        let _ = write!(text, "\n  label  {label}");
    }
    if let Some(target) = &report.target {
        let _ = write!(text, "\n  target  {target}");
    }
    if let Some(account) = &report.account {
        let _ = write!(text, "\n  account  {account}");
    }
    if let Some(host_id) = &report.host_id {
        let _ = write!(text, "\n  host id  {host_id}");
    }
    if let Some(state) = report.state {
        let _ = write!(text, "\n  observed  {}", super::state(state));
    }
    if let Some(failure) = report.failure {
        let _ = write!(text, "\n  diagnosis  {}", super::failure_of(failure));
    }
    if let Some(message) = &report.message {
        let _ = write!(text, "\n  {message}");
    }
    Output::data(text, &report)
}

/// The word a connect or detach outcome prints, the same one the JSON carries.
fn device_word(outcome: DeviceOutcome) -> &'static str {
    match outcome {
        DeviceOutcome::AlreadyConnected => "already_connected",
        DeviceOutcome::AlreadyDetached => "already_detached",
        DeviceOutcome::Ambiguous => "ambiguous",
        DeviceOutcome::ChangedIdentity => "changed_identity",
        DeviceOutcome::Connected => "connected",
        DeviceOutcome::Connecting => "connecting",
        DeviceOutcome::Detached => "detached",
        DeviceOutcome::Disabled => "disabled",
        DeviceOutcome::ManualDisconnect => "manual_disconnect",
        DeviceOutcome::NeedsOptIn => "needs_opt_in",
        DeviceOutcome::PendingConfirmation => "pending_confirmation",
        DeviceOutcome::Unavailable => "unavailable",
        DeviceOutcome::Unknown => "unknown",
    }
}

/// The word a proposal outcome prints, the same one the JSON carries.
fn outcome_word(outcome: ProposeOutcome) -> &'static str {
    match outcome {
        ProposeOutcome::AlreadyVerified => "already_verified",
        ProposeOutcome::Cancelled => "cancelled",
        ProposeOutcome::Conflict => "conflict",
        ProposeOutcome::Enrolled => "enrolled",
        ProposeOutcome::PendingConfirmation => "pending_confirmation",
        ProposeOutcome::Unavailable => "unavailable",
    }
}

/// One saved device as a listing names it: the label a person reads and the
/// address that identifies the device, kept apart.
#[derive(Serialize)]
struct Row<'a> {
    automatic: bool,
    enabled: bool,
    label: &'a str,
    target: &'a str,
    transport: Option<&'static str>,
}

impl<'a> Row<'a> {
    fn of(host: &'a Host) -> Self {
        Self {
            automatic: host.automatic,
            enabled: host.enabled,
            label: &host.label,
            target: &host.target,
            transport: transport_of(&host.target).map(transport),
        }
    }
}

/// One saved device in full: the label beside the address and identity the
/// device was verified against, so a name is never mistaken for either.
#[derive(Serialize)]
struct Device<'a> {
    account: &'a str,
    automatic: bool,
    enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    gid: Option<u32>,
    host_id: &'a str,
    label: &'a str,
    target: &'a str,
    transport: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    uid: Option<u32>,
    /// Whether the next Connect has to be answered in the app before anything
    /// is dialled: a moved address is a trust decision no command settles.
    unconfirmed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    user_id: Option<&'a str>,
}

impl<'a> Device<'a> {
    fn of(host: &'a Host) -> Self {
        Self {
            account: host.account(),
            automatic: host.automatic,
            enabled: host.enabled,
            gid: host.gid(),
            host_id: host.host_id(),
            label: &host.label,
            target: &host.target,
            transport: transport_of(&host.target).map(transport),
            uid: host.uid(),
            unconfirmed: host.unconfirmed,
            user_id: host.user_id(),
        }
    }
}

fn list() -> crate::Result<Output> {
    let hosts = hosts::load()?;
    let rows: Vec<Row> = hosts.iter().map(Row::of).collect();
    if rows.is_empty() {
        return Ok(Output::data("No Rex devices are saved", &rows)?.nothing());
    }
    let text = rows
        .iter()
        .map(|row| {
            let mut line = format!("{}  {}", row.label, row.target);
            if !row.enabled {
                line.push_str("  disabled");
            }
            if row.automatic {
                // A disabled device keeps the preference and does not act on
                // it, so the listing never claims it connects by itself now.
                line.push_str(if row.enabled {
                    "  automatic"
                } else {
                    "  automatic on (paused)"
                });
            }
            line
        })
        .collect::<Vec<_>>()
        .join("\n");
    Output::data(text, &rows)
}

fn show(device: &str) -> crate::Result<Output> {
    let host = hosts::resolve(device)?;
    let shown = Device::of(&host);
    Output::data(text(&shown), &shown)
}

fn rename(device: &str, typed: &str) -> crate::Result<Output> {
    let host = hosts::resolve(device)?;
    // The same rules the record validates, run before the write: a name the
    // catalog would refuse costs no change.
    let label = hosts::label(typed, &host.target)?;
    hosts::update(Mutation::Rename {
        label: label.clone(),
        target: host.target.clone(),
    })?;
    Ok(Output::message(format!(
        "Renamed {} to {label}; its identity stays as it was",
        host.target
    )))
}

fn forget(device: &str) -> crate::Result<Output> {
    let host = hosts::resolve(device)?;
    hosts::update(Mutation::Forget {
        target: host.target.clone(),
    })?;
    Ok(Output::message(format!(
        "Forgot {} ({}): its saved record, automatic connection and restore layout left this Spaceport. \
         Its Rex server and the shells running there keep going",
        host.label, host.target
    )))
}

fn automatic(device: &str, on: bool) -> crate::Result<Output> {
    let host = hosts::resolve(device)?;
    hosts::update(Mutation::SetAutomatic {
        on,
        target: host.target.clone(),
    })?;
    Ok(Output::message(match (on, host.enabled) {
        (true, true) => format!("{} connects automatically", host.label),
        (true, false) => format!(
            "{} is set to connect automatically, paused while the device is disabled",
            host.label
        ),
        (false, _) => format!("{} no longer connects automatically", host.label),
    }))
}

/// Keeps a saved device without opening it, or lets Spaceport open it again.
/// The record and the automatic preference stay as they were, so switching it
/// back on restores the device exactly as it was; the layout a restart would
/// have opened for it leaves, because nothing may restore a device nothing
/// opens.
fn set_enabled(device: &str, on: bool) -> crate::Result<Output> {
    let host = hosts::resolve(device)?;
    hosts::update(Mutation::SetEnabled {
        on,
        target: host.target.clone(),
    })?;
    Ok(Output::message(match on {
        true => format!(
            "{} is enabled again: its saved record and automatic connection are as they were, \
             and a running Spaceport applies this when it next starts (the layout a restart \
             would have opened left when it was disabled and does not come back)",
            host.label
        ),
        false => format!(
            "Disabled {} ({}): it stays saved, and a launch, a retry and a restart leave it closed \
             until it is enabled again. Its automatic connection is paused rather than turned off, \
             and the layout a restart would have opened left with it. Its Rex server and the shells \
             running there keep going; switching it off in the app ends a connection that is open \
             there, and a running Spaceport applies this one when it next starts",
            host.label, host.target
        ),
    }))
}

fn move_device(device: &str, up: bool) -> crate::Result<Output> {
    let host = hosts::resolve(device)?;
    let saved = hosts::update(Mutation::Move {
        target: host.target.clone(),
        up,
    })?;
    // The catalog answers with the list it wrote. A move from either end of a
    // list has nothing to trade with, so the place is what is reported: it is
    // the same place the device already had.
    let place = saved
        .iter()
        .position(|saved| saved.target == host.target)
        .map_or(0, |index| index + 1);
    Ok(Output::message(format!(
        "{} is {} of {} in the saved list",
        host.label,
        place,
        saved.len()
    )))
}

/// A changed address: the address is opened once and must answer as the same
/// Rex server under the same account, so another server is refused before
/// anything is written. The running app reads the catalog when it starts, so
/// the answer says the change applies then rather than claiming a live
/// connection moved.
fn readdress(device: &str, typed: &str) -> crate::Result<Output> {
    let host = hosts::resolve(device)?;
    let address = hosts::address(typed)?;
    if address == host.target {
        return Ok(Output::message(format!(
            "{} already answers at {address}",
            host.label
        )));
    }
    let addressed = hosts::readdress(&host.target, &address)?;
    let moved = addressed.target.clone();
    hosts::update(Mutation::Readdress {
        addressed,
        target: host.target.clone(),
    })?;
    Ok(Output::message(format!(
        "{} now answers at {moved}: the same server and account answered the new address, \
         so its identity is unchanged. Its automatic connection is off and its next Connect \
         asks in the app before it dials; the layout a restart would open still follows the \
         device. A running Spaceport applies the address when it next starts, and the shells \
         on the server keep running",
        host.label
    )))
}

/// What a person reads: the name first, then what the device is, so the two
/// are never read as one.
fn text(device: &Device<'_>) -> String {
    let mut lines = vec![
        format!("label  {}", device.label),
        format!("target  {}", device.target),
    ];
    if let Some(transport) = device.transport {
        lines.push(format!("transport  {transport}"));
    }
    lines.push(format!(
        "enabled  {}",
        if device.enabled { "on" } else { "off" }
    ));
    lines.push(format!(
        "automatic  {}",
        match (device.enabled, device.automatic) {
            (false, true) => "on (paused: the device is disabled)",
            (true, true) => "on",
            (_, false) => "off",
        }
    ));
    if device.unconfirmed {
        lines.push(
            "next connect  unconfirmed: the address moved, so the app asks before it dials"
                .to_owned(),
        );
    }
    lines.push(format!("account  {}", device.account));
    lines.push(format!("host id  {}", device.host_id));
    if let (Some(uid), Some(gid)) = (device.uid, device.gid) {
        lines.push(format!("uid, gid  {uid}, {gid}"));
    }
    if let Some(user_id) = device.user_id {
        lines.push(format!("user id  {user_id}"));
    }
    lines.join("\n")
}
