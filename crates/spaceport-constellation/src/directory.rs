//! The endpoint behind the presence [`Directory`] trait: this instance's
//! records held in memory, and every poll a fresh exchange with the peers it
//! was given by explicit ticket.
//!
//! A poll opens one QUIC/TLS connection per peer over [`wire::ALPN`], asks
//! with [`wire::REQUEST`], reads the bounded answer and closes. An accepted
//! connection is answered from the records this instance holds and nothing
//! else: this protocol has no other request.

use crate::{
    error::{Error, Result},
    wire,
};
use iroh::{
    Endpoint, EndpointAddr, RelayMode,
    endpoint::{Connection, ReadToEndError, presets},
};
use spaceport_control_protocol::presence::{
    Directory, DirectoryError, InstanceKey, MAX_RECORDS, Poll, PresenceRecord,
};
use std::{
    collections::BTreeMap,
    net::Ipv4Addr,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};
use tokio::{runtime::Runtime, sync::Semaphore, time::timeout};

/// How long one peer has to accept the connection, answer, and let the poll
/// close it. A peer still silent at the deadline fails the poll with
/// [`Error::Timeout`], so a stuck peer never holds the caller forever.
const POLL_TIMEOUT: Duration = Duration::from_secs(5);

/// How long an incoming peer has to finish the QUIC handshake, send
/// [`wire::REQUEST`], receive this endpoint's records, and close. A slow or
/// stalled client is dropped at the deadline so it cannot pin a handler task.
const ANSWER_TIMEOUT: Duration = POLL_TIMEOUT;

/// The most incoming peer connections answered concurrently. Excess connections
/// are refused immediately so a connection flood cannot spawn unbounded tasks.
const MAX_CONCURRENT_PEERS: usize = 16;

/// How long an answering endpoint holds a finished answer open for the
/// poller's close: dropping the connection sooner could cut the answer before
/// QUIC delivers it.
const CLOSE_GRACE: Duration = Duration::from_secs(5);

/// The connection error code for a stream that did not carry [`wire::REQUEST`].
const BAD_REQUEST: u32 = 1;

/// Which local sockets this endpoint binds for direct paths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bind {
    /// Every interface: iroh's default unspecified IPv4 and IPv6 sockets on
    /// random ports, so a peer can reach the addresses its ticket carries.
    #[default]
    Any,
    /// `127.0.0.1` on a random port only: loopback, for the transport
    /// integration tests, and nothing else.
    Loopback,
}

/// What one [`PeerDirectory`] binds and polls.
#[derive(Clone, Debug)]
pub struct Options {
    /// Which local sockets direct paths bind.
    pub bind: Bind,
    /// The peers polled, each by the explicit ticket its owner handed over.
    /// No lookup service is installed: a peer left with only its id cannot be
    /// dialled.
    pub peers: Vec<EndpointAddr>,
    /// How this endpoint reaches relays: [`RelayMode::Disabled`] keeps direct
    /// paths only, and any other mode expects the relay URL to travel in the
    /// ticket, never through discovery.
    pub relay_mode: RelayMode,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            bind: Bind::Any,
            peers: Vec::new(),
            relay_mode: RelayMode::Disabled,
        }
    }
}

/// This instance's constellation endpoint behind the presence [`Directory`]
/// trait: one record per instance published here, and every poll a fresh
/// exchange with the peers the directory was bound with.
///
/// Binding and the trait's calls block: call them off the UI thread and
/// outside any other async runtime. Dropping the directory closes the
/// endpoint on its runtime while it is still alive.
pub struct PeerDirectory {
    endpoint: Endpoint,
    peers: Vec<EndpointAddr>,
    records: Arc<Mutex<BTreeMap<InstanceKey, PresenceRecord>>>,
    runtime: Runtime,
}

impl Drop for PeerDirectory {
    fn drop(&mut self) {
        // Close with the owned runtime still alive: field order would drop
        // `endpoint` before `runtime`, and iroh logs an error for an endpoint
        // dropped without `close`.
        self.runtime.block_on(self.endpoint.close());
    }
}

impl PeerDirectory {
    /// Binds the endpoint on the sockets `options.bind` names and starts
    /// answering peers' record requests on it.
    pub fn bind(options: Options) -> Result<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .map_err(Error::Runtime)?;
        let endpoint = runtime.block_on(bind_endpoint(options.bind, options.relay_mode))?;
        let records = Arc::new(Mutex::new(BTreeMap::new()));
        runtime.spawn(answer_peers(endpoint.clone(), Arc::clone(&records)));
        Ok(Self {
            endpoint,
            peers: options.peers,
            records,
            runtime,
        })
    }

    /// This endpoint's explicit ticket: the address a peer dials to poll it.
    /// A ticket taken before the endpoint has reached a home relay carries
    /// the direct addresses alone.
    pub fn ticket(&self) -> EndpointAddr {
        self.endpoint.addr()
    }
}

/// Binds the endpoint with no address lookup and only the ALPN a poll uses.
async fn bind_endpoint(bind: Bind, relay_mode: RelayMode) -> Result<Endpoint> {
    let builder = Endpoint::builder(presets::Minimal)
        .clear_address_lookup()
        .relay_mode(relay_mode)
        .alpns(vec![wire::ALPN.to_vec()]);
    let builder = match bind {
        Bind::Any => builder,
        Bind::Loopback => builder
            .clear_ip_transports()
            .bind_addr((Ipv4Addr::LOCALHOST, 0))?,
    };
    Ok(builder.bind().await?)
}

/// Accepts connections for as long as the endpoint is open. A connection that
/// fails to accept or hand shake is logged and dropped; it never stops the loop.
///
/// Under D84, tickets are unilateral capability tokens: a host with empty
/// `peers` still binds a ticket so another peer can dial it and read its
/// counts-only presence records. To prevent connection-flood and slowloris
/// exhaustion from any caller holding a ticket, concurrency is capped at
/// [`MAX_CONCURRENT_PEERS`] and each handshake + exchange is bounded by
/// [`ANSWER_TIMEOUT`].
async fn answer_peers(
    endpoint: Endpoint,
    records: Arc<Mutex<BTreeMap<InstanceKey, PresenceRecord>>>,
) {
    answer_peers_with(endpoint, records, MAX_CONCURRENT_PEERS, ANSWER_TIMEOUT).await;
}

/// Accept loop parameterized by concurrency cap and per-peer deadline so tests
/// can exercise both bounds deterministically without waiting five seconds.
async fn answer_peers_with(
    endpoint: Endpoint,
    records: Arc<Mutex<BTreeMap<InstanceKey, PresenceRecord>>>,
    max_concurrent: usize,
    answer_timeout: Duration,
) {
    let permits = Arc::new(Semaphore::new(max_concurrent));
    while let Some(incoming) = endpoint.accept().await {
        let Ok(permit) = Arc::clone(&permits).try_acquire_owned() else {
            incoming.refuse();
            tracing::debug!("refused an incoming constellation connection: listener busy");
            continue;
        };
        let accepting = match incoming.accept() {
            Ok(accepting) => accepting,
            Err(error) => {
                // A datagram that is not a valid handshake is routine on a QUIC
                // socket; the endpoint keeps accepting.
                tracing::debug!(%error, "refused an incoming constellation connection");
                continue;
            }
        };
        let records = Arc::clone(&records);
        tokio::spawn(async move {
            let _permit = permit;
            if timeout(answer_timeout, async {
                match accepting.await {
                    Ok(connection) => answer(connection, records).await,
                    Err(error) => tracing::debug!(%error, "constellation handshake failed"),
                }
            })
            .await
            .is_err()
            {
                tracing::debug!("timed out answering a constellation peer");
            }
        });
    }
}

/// Answers one peer: reads its request, writes this instance's records up to
/// [`MAX_RECORDS`] in instance-key order (records past the limit are left out
/// of the answer rather than failing it, so the poller cannot tell they were
/// truncated), and holds the connection until the peer closes after reading
/// the answer.
async fn answer(
    connection: Connection,
    records: Arc<Mutex<BTreeMap<InstanceKey, PresenceRecord>>>,
) {
    let Ok((mut send, mut recv)) = connection.accept_bi().await else {
        return;
    };
    let Ok(request) = recv.read_to_end(wire::REQUEST.len()).await else {
        connection.close(BAD_REQUEST.into(), b"bad request");
        return;
    };
    if !wire::accepts_request(&request) {
        connection.close(BAD_REQUEST.into(), b"bad request");
        return;
    }
    let held: Vec<PresenceRecord> = lock_records(&records)
        .values()
        .take(MAX_RECORDS)
        .copied()
        .collect();
    for record in held {
        if send.write_all(&record.to_bytes()).await.is_err() {
            return;
        }
    }
    if send.finish().is_err() {
        return;
    }
    let _ = timeout(CLOSE_GRACE, connection.closed()).await;
}

/// One poll's exchange with one peer: connect by its ticket, ask, read the
/// bounded answer, close. The whole exchange has [`POLL_TIMEOUT`].
async fn fetch(endpoint: &Endpoint, peer: &EndpointAddr) -> Result<Vec<u8>> {
    let id = peer.id.to_string();
    let exchange = exchange(endpoint, peer, id.clone());
    match timeout(POLL_TIMEOUT, exchange).await {
        Ok(result) => result,
        Err(_) => Err(Error::Timeout {
            peer: id,
            seconds: POLL_TIMEOUT.as_secs(),
        }),
    }
}

async fn exchange(endpoint: &Endpoint, peer: &EndpointAddr, id: String) -> Result<Vec<u8>> {
    let connection = endpoint
        .connect(peer.clone(), wire::ALPN)
        .await
        .map_err(|source| Error::Connect {
            peer: id.clone(),
            source,
        })?;
    let (mut send, mut recv) = connection.open_bi().await.map_err(|source| Error::Open {
        peer: id.clone(),
        source,
    })?;
    send.write_all(wire::REQUEST)
        .await
        .map_err(|source| Error::Write {
            peer: id.clone(),
            source,
        })?;
    send.finish().map_err(|source| Error::Finish {
        peer: id.clone(),
        source,
    })?;
    let answer =
        recv.read_to_end(wire::MAX_RESPONSE_BYTES)
            .await
            .map_err(|source| match source {
                ReadToEndError::TooLong => Error::TooLong {
                    peer: id.clone(),
                    limit: wire::MAX_RESPONSE_BYTES,
                },
                ReadToEndError::Read(source) => Error::Read {
                    peer: id.clone(),
                    source,
                },
            })?;
    // The answer is read, so the peer may let the connection go.
    connection.close(0u32.into(), b"polled");
    Ok(answer)
}

/// The record store's lock. The store holds only whole records, so a panic
/// that poisoned the lock left the map as valid as it was.
fn lock_records(
    records: &Mutex<BTreeMap<InstanceKey, PresenceRecord>>,
) -> MutexGuard<'_, BTreeMap<InstanceKey, PresenceRecord>> {
    records.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Directory for PeerDirectory {
    fn publish(&self, record: &PresenceRecord) -> std::result::Result<(), DirectoryError> {
        lock_records(&self.records).insert(record.presence().instance, *record);
        Ok(())
    }

    fn withdraw(&self, instance: InstanceKey) -> std::result::Result<(), DirectoryError> {
        lock_records(&self.records).remove(&instance);
        Ok(())
    }

    /// Polls every configured peer in order. A peer that cannot be dialled,
    /// times out, or answers past the bound fails the whole poll with
    /// [`DirectoryError::Peer`], and records already read from earlier peers
    /// are dropped with it: one dead peer hides the rest rather than being
    /// silently counted as unreadable.
    fn poll(&self, now: u64) -> std::result::Result<Poll, DirectoryError> {
        let mut unreadable = 0;
        let mut expired = 0;
        let mut newest: BTreeMap<InstanceKey, PresenceRecord> = BTreeMap::new();
        for peer in &self.peers {
            let answer = self
                .runtime
                .block_on(fetch(&self.endpoint, peer))
                .map_err(|error| DirectoryError::Peer {
                    action: "poll",
                    peer: peer.id.to_string(),
                    source: Box::new(error),
                })?;
            let answer = wire::read_answer(&answer);
            unreadable += answer.unreadable;
            for record in answer.records {
                if !record.issued_within_skew(now) {
                    unreadable += 1;
                    continue;
                }
                if record.presence().expires_at <= now {
                    expired += 1;
                    continue;
                }
                let instance = record.presence().instance;
                match newest.get(&instance) {
                    Some(held) if held.presence().sequence >= record.presence().sequence => {}
                    _ => {
                        newest.insert(instance, record);
                    }
                }
            }
        }
        let skipped = newest.len().saturating_sub(MAX_RECORDS);
        let records = newest.into_values().take(MAX_RECORDS).collect();
        Ok(Poll::new(records, unreadable, expired, skipped))
    }
}

#[cfg(test)]
mod tests;
