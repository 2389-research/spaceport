// ABOUTME: Names the connection and client action a diagnostic record belongs to.
// ABOUTME: Keeps each thread's attempt apart from the app's selection so reconnects stay distinct.
//! The terms a record captured now would name: the connection it came from and
//! the client request being handled. The app's log stamps them on every record
//! it captures, so two attempts at the same daemon cannot be confused after a
//! reconnect, and a record can be joined to the request that caused it.
//!
//! A connection is named where it is made. The socket worker enters its own
//! attempt's terms for as long as it runs, and the window the attempt belongs
//! to publishes the connection it has selected for records captured anywhere
//! else. A thread's own terms win over the app's; either is only as current as
//! the code that set it, so a record states what was true when it was
//! captured, not what became true later.
//!
//! Two terms, settled (SP-021):
//!
//! - An **epoch is one connection**. It is taken for each attempt a worker
//!   starts, so two connections to the same daemon — before and after a
//!   reconnect — never share one. The daemon's own boot id rides along as the
//!   backend-side join: a new boot is a restarted daemon, the same boot with a
//!   new epoch is the same daemon reached again.
//! - An **operation is one command dispatch**. It is the id the wire gives one
//!   API command (the single in-flight request the connection waits on), taken
//!   for that dispatch and dropped when it ends. A user action that issues
//!   several commands therefore names several operations, one each; nothing
//!   groups them.

use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    sync::{
        PoisonError, RwLock,
        atomic::{AtomicU64, Ordering},
    },
};

/// One connection attempt, as the log names it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Connection {
    /// The endpoint the attempt belongs to, when the app has named one. The
    /// socket worker starts an attempt before any window has named it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
    /// The connection epoch: one number for each attempt this process starts,
    /// so two connections to the same daemon — before and after a reconnect —
    /// never share one, and a record names exactly one attempt.
    pub epoch: u64,
    /// The daemon boot the attempt reached, once its handshake carried one.
    /// This is the daemon's own identifier, so a restart is visible even where
    /// the client's epoch is not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boot: Option<String>,
}

impl Connection {
    /// An attempt's terms, before its handshake names a daemon boot.
    pub(crate) fn attempt(epoch: u64) -> Self {
        Self {
            endpoint: None,
            epoch,
            boot: None,
        }
    }
}

/// What a record captured now names beyond its own fields. Every term is
/// absent on its own: a record captured before a connection exists, or between
/// client actions, carries only what was known then.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct Correlation {
    /// The connection the record came from, when one was known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connection: Option<Connection>,
    /// The API request being handled, when the record was captured during one:
    /// one operation is one command dispatch, not a user action that issues
    /// several, and never a command the wire gives no id to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
}

impl Correlation {
    /// Whether a record captured now would name nothing, and so should omit it.
    pub fn is_empty(&self) -> bool {
        self.connection.is_none() && self.operation.is_none()
    }
}

/// Numbers the attempts this process starts, from one: no two attempts, from
/// any endpoint or window, share an epoch.
static ATTEMPTS: AtomicU64 = AtomicU64::new(1);
/// The connection the app has selected, for records captured on threads that
/// name no connection of their own.
static SELECTED: RwLock<Option<Connection>> = RwLock::new(None);

thread_local! {
    /// What this thread's records name; see [`enter`] and [`operation`].
    static CURRENT: RefCell<Correlation> = const {
        RefCell::new(Correlation {
            connection: None,
            operation: None,
        })
    };
}

/// The epoch a new connection attempt takes.
pub(crate) fn next_epoch() -> u64 {
    ATTEMPTS.fetch_add(1, Ordering::Relaxed)
}

/// Publishes the connection the app has selected, for records captured by
/// threads that name none of their own. `None` clears it, as when the app has
/// no connection selected.
pub fn publish(connection: Option<Connection>) {
    let mut selected = SELECTED.write().unwrap_or_else(PoisonError::into_inner);
    if *selected != connection {
        *selected = connection;
    }
}

/// What a record captured on this thread now names. The thread's own
/// connection wins over the app's selection, and its operation is its own.
pub fn current() -> Correlation {
    let local = CURRENT.with(|current| current.borrow().clone());
    Correlation {
        connection: local.connection.or_else(selected),
        operation: local.operation,
    }
}

fn selected() -> Option<Connection> {
    SELECTED
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Makes `connection` what this thread's records name until the guard drops.
pub fn enter(connection: Connection) -> ConnectionScope {
    let previous = CURRENT.with(|current| current.borrow_mut().connection.replace(connection));
    ConnectionScope { previous }
}

/// An [`enter`] scope that puts back what the thread named before.
pub struct ConnectionScope {
    previous: Option<Connection>,
}

impl Drop for ConnectionScope {
    fn drop(&mut self) {
        CURRENT.with(|current| {
            current.borrow_mut().connection = self.previous.take();
        });
    }
}

/// Makes `operation` the client action this thread's records name until the
/// guard drops: one command dispatch, and nothing that comes after it.
pub fn operation(operation: impl Into<String>) -> OperationScope {
    let previous = CURRENT.with(|current| current.borrow_mut().operation.replace(operation.into()));
    OperationScope { previous }
}

/// An [`operation`] scope that puts back what the thread named before.
pub struct OperationScope {
    previous: Option<String>,
}

impl Drop for OperationScope {
    fn drop(&mut self) {
        CURRENT.with(|current| {
            current.borrow_mut().operation = self.previous.take();
        });
    }
}

/// Names the daemon boot id of this thread's connection from now on. A thread
/// that entered no connection has nothing to name.
pub(crate) fn set_boot(boot: &str) {
    CURRENT.with(|current| {
        if let Some(connection) = current.borrow_mut().connection.as_mut() {
            connection.boot = Some(boot.to_owned());
        }
    });
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
