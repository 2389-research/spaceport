use crate::{
    Error, SshFailure, clipboard, protocol::endpoint::ENDPOINT_PROTOCOL_GENERATION,
    scrollback::EndpointErrorCode, sessions, ssh, terminal_attach, wsl,
};
use spaceport_i18n::assertions::assert_no_wire_words;
use std::{io, path::PathBuf, process::ExitStatus};

fn io() -> io::Error {
    io::Error::other("disk on fire")
}

fn json() -> serde_json::Error {
    serde_json::from_str::<u8>("x").unwrap_err()
}

/// A process that exited with status 1, in the system's words.
fn status() -> ExitStatus {
    #[cfg(unix)]
    let status = std::os::unix::process::ExitStatusExt::from_raw(256);
    #[cfg(windows)]
    let status = std::os::windows::process::ExitStatusExt::from_raw(1);
    status
}

fn boxed(error: Error) -> Box<Error> {
    Box::new(error)
}

/// No error's `Display` text says a wire word to the person reading it.
///
/// `wsl::Error::Closed` names the WSL bridge in a sentence `error_kinds` pins
/// as the system's own; the check covers every other client variant.
#[test]
fn every_client_variant_has_no_wire_words() {
    let errors = every_client_error();
    let checked: Vec<_> = errors
        .iter()
        .filter(|error| !matches!(error, Error::Wsl(wsl::Error::Closed)))
        .collect();
    assert_no_wire_words(&checked);
}

/// Every variant of the client's error, for the checks above.
#[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 142 lines")]
fn every_client_error() -> Vec<Error> {
    let newer = ENDPOINT_PROTOCOL_GENERATION + 1;
    vec![
        Error::BridgeIncompatible {
            generation: Some(newer),
            version: Some("0.9.4".into()),
        },
        Error::BridgeIncompatible {
            generation: None,
            version: Some("0.9.4".into()),
        },
        Error::BridgeIncompatible {
            generation: Some(newer),
            version: None,
        },
        Error::BridgeIncompatible {
            generation: Some(0),
            version: None,
        },
        Error::Cancelled,
        Error::CatalogLimit,
        Error::CatalogNotFile,
        Error::CatalogSchema(json()),
        Error::CatalogVersionOrCount,
        Error::Clipboard(clipboard::Error::Busy),
        Error::Clipboard(clipboard::Error::Cancelled),
        Error::Clipboard(clipboard::Error::InputTarget),
        Error::Clipboard(clipboard::Error::PreparationTimeout),
        Error::Clipboard(clipboard::Error::WriteTimeout),
        Error::ClosedBeforeWelcome,
        Error::CommandBoot,
        Error::Disconnected,
        Error::EmptySurface,
        Error::EncodedSurfaceBeforeBaseline,
        // The daemon refused without a word of its own.
        Error::Endpoint {
            code: EndpointErrorCode::Other("endpoint_error".into()),
            message: String::new(),
        },
        Error::EndpointGeneration {
            generation: newer,
            server_version: "0.12.0".into(),
        },
        Error::EndpointGeneration {
            generation: 0,
            server_version: "0.8.0".into(),
        },
        Error::EventReceiverDropped,
        Error::ExpectedWelcome,
        Error::ForwardControl(io()),
        Error::ForwardExit(status()),
        Error::ForwardLocalPort(io()),
        Error::ForwardRefused(status()),
        Error::ForwardSpawn(io()),
        Error::ForwardTimeout,
        Error::FrameLength,
        Error::FramePrefix,
        Error::Full,
        Error::GeometryLimit,
        Error::HandshakeTimeout,
        Error::HealthTimeout,
        Error::IncompatibleCodecs,
        Error::InputWriteTimeout,
        Error::InvalidSession,
        Error::Io(io()),
        Error::Json(json()),
        Error::LegacyDaemon,
        Error::MissingBootId,
        Error::MissingHealthCheck {
            server_version: "0.9.1".into(),
        },
        Error::MissingSurfaceInterest {
            server_version: "0.9.1".into(),
        },
        Error::NoLocalSocket,
        Error::PartialFrameTimeout,
        Error::PatchBeforeBaseline,
        Error::ProfileId,
        Error::ProfileLabel,
        Error::RemoteCommand(status()),
        Error::RemoteOutput,
        Error::RequestTimeout,
        Error::ResponseBoot,
        Error::ResponseId,
        Error::ResponseLimit,
        Error::ResponseMissingResult,
        Error::ResponseSchema(json()),
        Error::ResponseType,
        Error::ScriptCancelled,
        Error::ScriptConnect(io()),
        Error::ScriptExit {
            status: status(),
            stderr: "permission denied".into(),
        },
        Error::ScriptInput(io()),
        Error::ScriptIo(io()),
        Error::ScriptOutput(io()),
        Error::ScriptOutputLimit,
        Error::ScriptSpawn(io()),
        Error::ScriptTimeout,
        Error::ScriptUnsupported,
        Error::ScriptWorker,
        Error::SelectionLimit,
        Error::SelectionNotFile,
        Error::SelectionSchema(json()),
        Error::SelectionUnavailable,
        Error::SelectionVersion,
        Error::SessionNotUtf8,
        Error::Sessions(sessions::Error::DeleteDefault),
        Error::Sessions(sessions::Error::DeleteFailed(status())),
        Error::Sessions(sessions::Error::DeleteTimeout),
        Error::Sessions(sessions::Error::Limit),
        Error::Sessions(sessions::Error::NotRunning),
        Error::SnapshotIdentity,
        Error::SocketClosed,
        Error::Ssh(ssh::Error::Cancelled),
        Error::Ssh(ssh::Error::Closed),
        Error::Ssh(ssh::Error::InvalidTarget),
        Error::Ssh(ssh::Error::OutputLimit),
        Error::Ssh(ssh::Error::Timeout),
        Error::Ssh(ssh::Error::Refused(SshFailure::Auth)),
        Error::Ssh(ssh::Error::Refused(SshFailure::HerdrMissing)),
        Error::Ssh(ssh::Error::Refused(SshFailure::HostKey)),
        Error::Ssh(ssh::Error::Refused(SshFailure::LocalNetworkDenied)),
        Error::Ssh(ssh::Error::Refused(SshFailure::NoRoute)),
        Error::Ssh(ssh::Error::Refused(SshFailure::Other)),
        Error::Ssh(ssh::Error::Refused(SshFailure::Unreachable)),
        Error::TerminalAttach(terminal_attach::Error::Busy),
        Error::TerminalAttach(terminal_attach::Error::Ended),
        Error::TerminalAttach(terminal_attach::Error::Io(io())),
        Error::TerminalAttach(terminal_attach::Error::Protocol(
            crate::protocol::Error::FrameLimit,
        )),
        Error::TerminalAttach(terminal_attach::Error::Refused(None)),
        Error::TerminalAttach(terminal_attach::Error::Refused(Some(
            "another client holds the terminal".into(),
        ))),
        Error::TerminalAttach(terminal_attach::Error::Rejected {
            version: 2,
            reason: "unsupported".into(),
        }),
        Error::TerminalAttach(terminal_attach::Error::Scroll),
        Error::TerminalAttach(terminal_attach::Error::Size),
        Error::TerminalAttach(terminal_attach::Error::Unexpected),
        Error::Storage {
            operation: crate::StorageOperation::Write,
            path: PathBuf::from("/tmp/catalog.json"),
            source: boxed(Error::StoragePath),
        },
        Error::StorageDestinationNotFile,
        Error::StoragePath,
        Error::SurfaceBeforeSnapshot,
        Error::SurfaceEncodingNotNegotiated,
        Error::SurfaceIdentity,
        Error::UnsolicitedResponse,
        Error::UnsupportedMethod,
        Error::UnsupportedSurfaceInterest,
        Error::UploadCancelled,
        Error::UploadCleanup {
            source: boxed(Error::UploadTimeout),
            cleanup: boxed(Error::UploadCancelled),
        },
        Error::UploadCleanupPath,
        Error::UploadExit { status: status() },
        Error::UploadIo(io()),
        Error::UploadName,
        Error::UploadNotFile,
        Error::UploadPathLimit,
        Error::UploadResponse,
        Error::UploadSizeOverflow,
        Error::UploadSourceChanged,
        Error::UploadTimeout,
        Error::UploadUnsupported,
        Error::WelcomeKind,
        Error::WelcomeRejected {
            code: "busy".into(),
            message: "too many clients".into(),
        },
        Error::Wsl(wsl::Error::Catalog),
        Error::Wsl(wsl::Error::CatalogSchema(json())),
        Error::Wsl(wsl::Error::Closed),
        Error::Wsl(wsl::Error::Command(status())),
        Error::Wsl(wsl::Error::HostExists),
        Error::Wsl(wsl::Error::HostMissing),
        Error::Wsl(wsl::Error::InvalidDistro),
        Error::Wsl(wsl::Error::PathInvalid(PathBuf::from(r"C:\notes.md"))),
        Error::Wsl(wsl::Error::PathLimit),
        Error::Wsl(wsl::Error::PathResponse),
        Error::Wsl(wsl::Error::PathUnmapped(PathBuf::from(r"C:\notes.md"))),
        Error::Wsl(wsl::Error::Timeout),
        Error::Wsl(wsl::Error::Unsupported),
    ]
}
