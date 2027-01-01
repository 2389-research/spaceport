// ABOUTME: Lets the native terminal wait for image positions as Herdr reports them.
// ABOUTME: Wakes with the surface that moved the text, ahead of the slower view poll.
use super::{MobileError, MobileSession, geometry, lock};
use crate::projection::{MobileImage, MobileImageScene};
use std::{sync::PoisonError, time::Duration};

/// How long one wait may hold its background thread.
const WAIT: Duration = Duration::from_millis(150);

#[uniffi::export]
impl MobileSession {
    /// Reports a grid that covers the attached pane, with that pane's cell size.
    /// Herdr trims images to this grid and scales their crop by these cells.
    /// Unlike `resize`, this does not claim the tab's size from another client. Herdr
    /// still treats the sender as the most recently active client, so call it rarely.
    pub fn fit_attached_pane(
        &self,
        boot_id: String,
        cols: u16,
        rows: u16,
        cell_width: u32,
        cell_height: u32,
    ) -> Result<(), MobileError> {
        let options = geometry(cols, rows, cell_width, cell_height)?;
        let mut state = self.active(&boot_id)?;
        if state.options != options {
            self.handle.resize(&boot_id, options)?;
            state.options = options;
            state.version += 1;
        }
        Ok(())
    }

    /// Blocking: run on a background thread. Returns the pane's images once the
    /// session moves past `after`, or `None` when nothing current arrived in time.
    pub fn wait_terminal_images(&self, pane: String, after: u64) -> Option<MobileImageScene> {
        let (state, _) = self
            .frames
            .wait_timeout_while(lock(&self.projection), WAIT, |state| {
                state.version == after || state.image_scene(&pane).is_none()
            })
            .unwrap_or_else(PoisonError::into_inner);
        state
            .image_scene(&pane)
            .filter(|scene| scene.version != after)
    }

    /// The bytes behind a placement's serial while it is still on screen.
    pub fn terminal_image(&self, serial: u64) -> Option<MobileImage> {
        let copy = lock(&self.projection).image(serial)?;
        Some(copy())
    }
}
