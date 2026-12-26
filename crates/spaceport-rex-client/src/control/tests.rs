// ABOUTME: Host the disposable server's explicit terminal test.
// ABOUTME: Keep attachment and ticket handling outside the observer.
use super::*;
mod attachment;
mod deadline;
mod flood;
mod handshake;
mod hold;
mod interrupted;
mod layout;
mod mutation;
mod refresh;
mod roster_budget;
mod session;
mod settle;
mod support;
#[cfg(target_os = "macos")]
mod terminal;
mod transfer;
