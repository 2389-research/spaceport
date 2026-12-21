// ABOUTME: Checks real version-refusal diagnostics keep product and version data.
// ABOUTME: Preserves the daemon-versus-app update choice in the Display text.
use crate::{Error, protocol::endpoint::ENDPOINT_PROTOCOL_GENERATION};

#[test]
fn newer_runtime_errors_preserve_spaceport_and_reported_version() {
    let newer = ENDPOINT_PROTOCOL_GENERATION + 1;
    for error in [
        Error::BridgeIncompatible {
            generation: Some(newer),
            version: Some("9.8.7".into()),
        },
        Error::BridgeIncompatible {
            generation: Some(newer),
            version: None,
        },
        Error::EndpointGeneration {
            generation: newer,
            server_version: "9.8.7".into(),
        },
    ] {
        let shown = error.to_string();
        assert!(shown.contains("Spaceport"), "{shown}");
        assert!(!shown.contains("Sheprd"), "{shown}");
        let version = match &error {
            Error::BridgeIncompatible { version, .. } => version.as_deref(),
            Error::EndpointGeneration { server_version, .. } => Some(server_version.as_str()),
            _ => unreachable!("only version-refusal fixtures"),
        };
        if let Some(version) = version {
            assert!(shown.contains(version), "{shown}");
        }
    }
}

#[test]
fn older_or_equal_runtime_keeps_the_herdr_update_command() {
    for generation in [0, ENDPOINT_PROTOCOL_GENERATION] {
        for error in [
            Error::BridgeIncompatible {
                generation: Some(generation),
                version: None,
            },
            Error::EndpointGeneration {
                generation,
                server_version: "0.8.2".into(),
            },
        ] {
            let shown = error.to_string();
            assert!(
                shown.contains("run `herdr update` and reconnect"),
                "{shown}"
            );
            assert!(!shown.contains("update Spaceport"), "{shown}");
        }
    }
}
