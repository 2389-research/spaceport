// ABOUTME: Coalesces stream credit onto the connection worker without backpressure loss.
// ABOUTME: Keeps credit off closed or reused channels and never fails a stream read.
//! Consumed stream bytes are recorded on the route and flushed by the worker as
//! `Kind::Credit`, mirroring `release.rs`. Because the worker writes credit
//! directly to the socket, a full outbound queue can never drop a read chunk or
//! fail a reader with `Error::Busy`, and multiple reads before the worker runs
//! coalesce into one frame.

use super::{Shared, Worker, locked};
use crate::{
    Result,
    frame::{self, Kind},
    stream::Route,
};
use std::{
    io::Write,
    sync::{Arc, Weak, atomic::Ordering},
};

impl Shared {
    /// Accumulates `bytes` of consumed credit for `route`. Returns `true` when
    /// this call queued the route for the worker and a wake is owed.
    pub(crate) fn credit(&self, channel: u32, route: &Arc<Route>, bytes: u32) -> bool {
        if bytes == 0 || self.lost.load(Ordering::Acquire) || route.is_released() {
            return false;
        }
        if !route.add_credit(bytes) {
            return false;
        }
        let mut credited = locked(&self.credited);
        if !self.lost.load(Ordering::Acquire)
            && !route.is_released()
            && locked(&self.routes)
                .get(&channel)
                .is_some_and(|current| Arc::ptr_eq(current, route))
        {
            credited.push((channel, Arc::downgrade(route)));
            return true;
        }
        false
    }
}

impl<S: Write> Worker<S> {
    /// Moves newly credited routes into `crediting` for bounded batch writes.
    pub(super) fn take_credits(&mut self) {
        let credited = std::mem::take(&mut *locked(&self.shared.credited));
        if !credited.is_empty() {
            self.crediting.extend(credited);
        }
    }

    /// Writes one coalesced `Kind::Credit` if `channel` still belongs to the
    /// same open route.
    pub(super) fn credit_route(&mut self, channel: u32, route: Weak<Route>) -> Result<bool> {
        let Some(route) = route.upgrade() else {
            return Ok(false);
        };
        let live = !route.is_released()
            && locked(&self.shared.routes)
                .get(&channel)
                .is_some_and(|current| Arc::ptr_eq(current, &route));
        if !live {
            return Ok(false);
        }
        let credit = route.take_credit();
        if credit == 0 {
            return Ok(false);
        }
        self.stream.write_all(&frame::encode(
            channel,
            Kind::Credit,
            &credit.to_le_bytes(),
        )?)?;
        Ok(true)
    }
}
