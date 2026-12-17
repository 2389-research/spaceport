// ABOUTME: Host the disposable server's explicit terminal test.
// ABOUTME: Keep attachment and ticket handling outside the observer.
use super::*;
mod attachment;
mod deadline;
mod refresh;
mod session;
mod settle;
#[cfg(target_os = "macos")]
mod terminal;
